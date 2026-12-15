use super::*;
use crate::shortcuts::Action;
use bdrpg::{dungeon::NodeId, spatial::Cell};
use editor_model::Session;
use std::{fs, path::Path};

fn signal(h: &mut Harness<'_, Editor>, menu: bool) {
    if menu {
        h.get_by_label("File").click();
        h.run();
        let l = format!("Save {}", h.state().keymap.hint(Action::Save));
        h.get_by_label(&l).click();
    } else {
        h.key_press_modifiers(
            egui::Modifiers::CTRL | egui::Modifiers::COMMAND,
            egui::Key::S,
        );
    }
    h.run();
}
fn contents(p: &Path) -> Vec<u8> {
    fs::read(p.join("project.json")).unwrap()
}
fn check(h: &Harness<'_, Editor>, dir: &Path) {
    let s = &h.state().session;
    assert!(h.state().dialog.is_none() && s.has_bound_copy() && !s.unsaved());
    assert_eq!(s.directory(), dir);
    let f = Session::open(dir, None).unwrap();
    assert!(f.has_bound_copy() && !f.smooth_paint_default());
    assert_eq!(s.map().dungeon(), f.map().dungeon());
    let wire: serde_json::Value = serde_json::from_slice(&contents(dir)).unwrap();
    assert_eq!(wire["created_copy"], 1);
    assert_eq!(wire["maps"][0]["cardinal_version"], 3);
    assert_eq!(
        wire["maps"][0]["records"]["floors"]
            .as_array()
            .unwrap()
            .len(),
        s.map().dungeon().floors().len()
    );
}
fn actual(e: &mut Editor, x: f32) {
    let s = &mut e.session;
    s.tool = Tool::Floor;
    s.elevation = Elevation::from_tenths(14).unwrap();
    s.begin_stroke((x, 2.5));
    assert!(s.finish_stroke().unwrap());
}
#[test]
fn settled_draft_to_file() {
    for scale in [1., 1.5] {
        for (case, tool, full) in [
            ("full", Tool::Fill, true),
            ("hole", Tool::Fill, false),
            ("floor", Tool::Floor, false),
        ] {
            for split in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let dir = root.path().join("marked");
                let mut editor = crate::shortcuts::tests::editor(root.path());
                let src = editor.session.directory().to_owned();
                let orig = contents(&src);
                editor
                    .canvas
                    .set_view(crate::canvas::View::new(vec2(0.5, 0.5), 40.));
                let s = &mut editor.session;
                let level = Elevation::from_tenths(-117).unwrap();
                s.elevation = level;
                for z in -1..=1 {
                    for x in -1..=1 {
                        if full || (x, z) != (0, 0) {
                            s.begin_stroke((x as f32 + 0.5, z as f32 + 0.5));
                            assert!(s.finish_stroke().unwrap());
                        }
                    }
                }
                s.elevation = Elevation::from_level(0);
                s.tool = tool;
                s.set_smooth_paint_default(true);
                let original = s.map().dungeon().clone();
                let rev = s.revision();
                let mut h = Harness::builder()
                    .with_size(vec2(1220., 720.))
                    .with_pixels_per_point(scale)
                    .build_ui_state(
                        |ui, editor| {
                            crate::shortcuts::route(ui.ctx(), editor);
                            show(ui, editor);
                            crate::dialogs::show(ui.ctx(), editor, None);
                        },
                        editor,
                    );
                h.run();
                signal(&mut h, !split);
                h.get_by_label("Older versions cannot open this copy.");
                h.get_by_role(Role::TextInput)
                    .type_text(dir.to_str().unwrap());
                h.run();
                h.get_by_label("Create copy").click();
                h.run();
                check(&h, &dir);
                let saved = contents(&dir);
                let at = tile_center(&h, 0, 0) - vec2(0., 16.);
                begin_elevation_input(&mut h, "-11.7");
                h.run();
                h.hover_at(at);
                h.run();
                h.step();
                h.run();
                h.get_by_label("Band -12");
                let s = &h.state().session;
                assert!(
                    s.has_bound_copy()
                        && s.smooth_paint_default()
                        && !s.unsaved()
                        && s.can_undo()
                        && !s.can_redo()
                );
                assert_eq!(s.revision(), rev);
                assert_eq!(s.elevation.tenths(), 0);
                assert_eq!(s.map().dungeon(), &original);
                assert_eq!(contents(&dir), saved);
                let (frame, view) = h.state().canvas.drawn.unwrap();
                assert_eq!(view.to_world(frame, at).floor(), egui::Pos2::ZERO);
                if tool == Tool::Fill {
                    let caption = if full {
                        "Tile Space #5 at -11.7 · Fill erases"
                    } else {
                        "Empty at -11.7"
                    };
                    assert!(h.output().shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains(caption))));
                }
                elevation_button(&mut h, at, true);
                if split {
                    h.run();
                }
                elevation_button(&mut h, at, false);
                h.run();
                let s = &mut h.state_mut().session;
                assert_eq!(s.revision(), rev + 1);
                assert!(s.unsaved());
                let d = s.map().dungeon().clone();
                if full {
                    assert!(d.floors().is_empty());
                } else {
                    assert_eq!(d.floors().len(), 9);
                    assert_eq!(d.at(Cell { x: 0, z: 0, level }), Some(NodeId(9)));
                    assert_eq!(d.smooth_uphill_tiles().collect::<Vec<_>>(), [NodeId(9)]);
                    for (id, c) in original.floors().iter() {
                        assert_eq!(&d.floors()[id], c);
                    }
                }
                assert!(s.undo());
                assert_eq!(s.map().dungeon().floors(), original.floors());
                assert!(s.redo());
                assert_eq!(s.map().dungeon(), &d);
                signal(&mut h, split);
                check(&h, &dir);
                assert_ne!(contents(&dir), saved);
                let wire: serde_json::Value = serde_json::from_slice(&contents(&dir)).unwrap();
                let records = &wire["maps"][0]["records"];
                if !full {
                    let row = &records["floors"][8];
                    assert_eq!(
                        row,
                        &serde_json::json!([9,{"x":0,"z":0,"level_tenths":-117}])
                    );
                    assert_eq!(records["spatial"]["smooth_uphill"], serde_json::json!([9]));
                } else {
                    assert_eq!(records["floors"], serde_json::json!([]));
                }
                actual(h.state_mut(), 2.5);
                signal(&mut h, !split);
                check(&h, &dir);
                h.state_mut()
                    .replace_session(Session::open(&dir, None).unwrap());
                h.run();
                assert!(!h.state().session.smooth_paint_default());
                for (x, m) in [(3.5, split), (4.5, !split)] {
                    actual(h.state_mut(), x);
                    signal(&mut h, m);
                    check(&h, &dir);
                }
                Action::SaveAs.run(h.state_mut());
                h.run();
                h.get_by_label("Save a new copy");
                h.get_by_role(Role::TextInput)
                    .type_text(dir.to_str().unwrap());
                h.run();
                let disk = contents(&dir);
                h.get_by_label("Create copy").click();
                h.run();
                h.get_by_label("Save a new copy");
                assert_eq!(contents(&dir), disk);
                h.get_by_label("Cancel").click();
                h.run();
                let mut changed = disk.clone();
                changed.push(b' ');
                fs::write(dir.join("project.json"), &changed).unwrap();
                actual(h.state_mut(), 5.5);
                let rev = h.state().session.revision();
                for menu in [true, false] {
                    signal(&mut h, menu);
                    let s = &h.state().session;
                    assert!(s.unsaved() && s.can_undo());
                    assert_eq!(s.revision(), rev);
                    assert!(
                        h.state().dialog.is_none()
                            && h.state()
                                .message
                                .as_deref()
                                .unwrap()
                                .contains("changed outside")
                    );
                    assert_eq!(contents(&dir), changed);
                    assert_eq!(contents(&src), orig);
                }
                println!("scale={scale} case={case} split={split}: pending clean; click, undo, redo, both Saves before and after reopen, collision and stale refusal verified");
            }
        }
    }
}
