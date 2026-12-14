// Append to desktop/src/workspace/tabs.rs in a disposable source copy only.
// cargo test --manifest-path desktop/Cargo.toml --release --locked --offline -- workspace::tabs::whole49 --nocapture --test-threads=1
#[cfg(test)]
mod whole49 {
    use super::*;
    use crate::{inspect::Target, Keymap};
    use bdrpg::{
        dungeon::{Dungeon, NodeId},
        project::Project,
        spatial::Cell,
    };
    use editor_model::Session;
    use egui::{accesskit::Role, pos2, vec2, Key, Modifiers, PointerButton, Pos2};
    use egui_kittest::{kittest::Queryable, Harness};
    type App = Harness<'static, Editor>;

    fn build(editor: Editor, width: f32, scale: f32) -> App {
        let mut h = Harness::builder()
            .with_size(vec2(width, if width == 1280. { 720. } else { 768. }) / scale)
            .with_pixels_per_point(scale)
            .with_step_dt(1. / 60.)
            .with_max_steps(64)
            .build_ui_state(
                |ui, e| {
                    crate::shortcuts::route(ui.ctx(), e);
                    crate::workspace::show(ui, e);
                },
                editor,
            );
        h.run();
        h
    }
    fn simple(root: &tempfile::TempDir, width: f32, scale: f32) -> App {
        let mut e = crate::shortcuts::tests::editor(root.path());
        e.session.add_map("Near").unwrap();
        e.session.add_map("Far").unwrap();
        e.session.save().unwrap();
        build(e, width, scale)
    }
    fn button(h: &mut App, label: &str) {
        h.get_by_role_and_label(Role::Button, label).click();
        h.run();
    }
    fn open(h: &mut App, label: &str) {
        h.get_by_role_and_label(Role::Button, label).focus();
        h.run();
        h.key_press(Key::Enter);
        h.run();
    }
    fn click(h: &mut App, pos: Pos2) {
        h.hover_at(pos);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                pressed,
                modifiers: Modifiers::NONE,
                button: PointerButton::Primary,
            });
        }
        h.run_steps(3);
    }
    fn paint(h: &mut App, x: i32, z: i32, level: i16, zoom: f32) {
        let center = vec2(x as f32 + 0.5, z as f32 + 0.5);
        let e = h.state_mut();
        e.canvas.set_view(View::new(center, zoom));
        e.session.elevation = Elevation(level);
        h.run();
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let point = view.to_screen(frame, center.to_pos2());
        click(h, point);
        assert_eq!(
            h.state().session.map().dungeon().at(Cell::new(x, z, level)),
            Some(NodeId(1))
        );
    }
    fn check(h: &App, n: u64, x: i32, z: i32, level: i16, zoom: f32) {
        let e = h.state();
        let (_, v) = e.canvas.drawn.unwrap();
        assert_eq!(e.session.map_id(), MapId(n));
        assert_eq!(e.session.elevation, Elevation(level));
        assert_eq!(
            (v.center, v.zoom),
            (vec2(x as f32 + 0.5, z as f32 + 0.5), zoom)
        );
        assert_eq!(e.session.compiled().floors().len(), 1);
        assert_eq!(
            e.session.map().dungeon().at(Cell::new(x, z, level)),
            Some(NodeId(1))
        );
        assert_eq!(
            e.tabs
                .open
                .iter()
                .filter(|t| t.saved.is_none())
                .map(|t| t.id)
                .collect::<Vec<_>>(),
            [MapId(n)]
        );
    }
    #[test]
    fn whole49_close_edit_save_and_reopen() {
        for width in [1280., 1366.] {
            for scale in [1., 1.5] {
                let root = tempfile::tempdir().unwrap();
                let mut h = simple(&root, width, scale);
                paint(&mut h, -4, 2, -12, 33.);
                open(&mut h, "2  Near");
                paint(&mut h, 12, -3, 12, 45.);
                for _ in 0..5 {
                    button(&mut h, "1 · Map 1");
                    check(&h, 1, -4, 2, -12, 33.);
                    button(&mut h, "2 · Near");
                    check(&h, 2, 12, -3, 12, 45.);
                }
                button(&mut h, "×");
                assert_eq!(h.state().tabs.open.len(), 1);
                assert_eq!(h.state().session.map_id(), MapId(2));
                assert!(h.state().session.unsaved());
                h.key_press_modifiers(Modifiers::COMMAND, Key::S);
                h.run();
                let path = root.path().join("project");
                let loaded = Project::open(&path).unwrap();
                for n in [1u64, 2, 3] {
                    let k = MapId(n);
                    assert_eq!(
                        loaded.maps()[&k].dungeon(),
                        h.state().session.project().maps()[&k].dungeon()
                    );
                }
                assert!(!h.state().session.unsaved());
                open(&mut h, "1  Map 1");
                assert_eq!(h.state().session.map_id(), MapId(1));
                // Release keyboard focus before the shortcut, a positive control for the Enter probe.
                h.key_press(Key::Escape);
                h.run();
                h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
                h.run();
                assert_eq!(h.state().session.compiled().floors().len(), 0);
                assert_eq!(
                    h.state().session.map().dungeon().next_node_id(),
                    Some(NodeId(2))
                );
                button(&mut h, "2 · Near");
                check(&h, 2, 12, -3, 12, 45.);
                button(&mut h, "1 · Map 1");
                h.key_press_modifiers(Modifiers::COMMAND, Key::Y);
                h.run();
                assert_eq!(h.state().session.compiled().floors().len(), 1);
                assert!(!h.state().session.unsaved());
                let reloaded = Session::open(&path, None).unwrap();
                h.state_mut().replace_session(reloaded);
                h.run();
                assert_eq!(h.state().tabs.open.len(), 1);
                assert_eq!(h.state().session.map_id(), MapId(1));
                assert!(!h.state().session.can_undo());
                println!("round_trip={width} scale={scale} repeated_id=1 undo_closed=true");
            }
        }
    }
    #[test]
    fn whole49_remove_active_and_inspected() {
        let root = tempfile::tempdir().unwrap();
        let mut h = simple(&root, 1366., 1.5);
        paint(&mut h, 4, -4, 6, 30.);
        button(&mut h, "3  Far");
        open(&mut h, "2  Near");
        assert_eq!(h.state().tabs.open.len(), 2);
        assert!(h.state_mut().session.delete_map(MapId(3)));
        h.run();
        assert!(h.state_mut().session.delete_map(MapId(2)));
        h.run();
        check(&h, 1, 4, -4, 6, 30.);
        assert_eq!(h.state().selected, MapId(1));
        assert_eq!(h.state().tabs.open.len(), 1);
        assert_eq!(h.state_mut().session.add_map("Near").unwrap(), MapId(4));
        h.run();
        h.get_by_role_and_label(Role::Button, "4  Near")
            .click_secondary();
        h.run();
        button(&mut h, "Open");
        assert_eq!(h.state().session.map_id(), MapId(4));
        assert!(!h.state().session.can_undo());
        button(&mut h, "1 · Map 1");
        check(&h, 1, 4, -4, 6, 30.);
    }
    #[test]
    fn whole49_adjacent_rows_are_not_a_double_click() {
        let mut unintended = 0;
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = simple(&root, 1366., scale);
            let a = h.get_by_role_and_label(Role::Button, "2  Near").rect();
            let b = h.get_by_role_and_label(Role::Button, "3  Far").rect();
            let first = pos2(a.center().x, a.bottom() - 0.5);
            let second = pos2(a.center().x, b.top() + 0.5);
            assert!(
                a.contains(first)
                    && !a.contains(second)
                    && !b.contains(first)
                    && b.contains(second)
            );
            click(&mut h, first);
            assert_eq!(h.state().session.map_id(), MapId(1));
            assert_eq!(h.state().selected, MapId(2));
            click(&mut h, second);
            println!("adjacent scale={scale} first={first:?} second={second:?} active={:?} inspected={:?}",h.state().session.map_id(),h.state().selected);
            assert_eq!(h.state().selected, MapId(3));
            unintended += usize::from(h.state().session.map_id() != MapId(1));
        }
        assert_eq!(
            unintended, 0,
            "two single clicks on distinct rows must not open a map"
        );
    }
    #[test]
    fn whole49_related_diagnostic_keeps_direction() {
        let mut changed = 0;
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut p = Project::default();
            p.add_map("Abbey".into(), crate::diagnoses::fixture())
                .unwrap();
            p.add_map("Empty".into(), Dungeon::default()).unwrap();
            p.save(root.path()).unwrap();
            let e = Editor::new(
                Session::open(root.path(), None).unwrap(),
                Keymap::for_capture(),
                None,
                None,
            );
            let mut h = build(e, 1366., scale);
            open(&mut h, "2  Empty");
            button(&mut h, "1 · Abbey");
            let forward = "Blocked #21 to #22";
            h.get_by_role_and_label(Role::Button, forward)
                .click_secondary();
            h.run();
            button(&mut h, "Inspect Tile Space #22");
            let target = Some(Target::Tile(NodeId(22)));
            assert_eq!(
                h.state().canvas.inspection.current(&h.state().session),
                target
            );
            assert_eq!(
                h.state().canvas.diagnostics.selected().unwrap().label,
                forward
            );
            button(&mut h, "2 · Empty");
            assert!(h
                .state()
                .canvas
                .inspection
                .current(&h.state().session)
                .is_none());
            button(&mut h, "1 · Abbey");
            assert_eq!(
                h.state().canvas.inspection.current(&h.state().session),
                target
            );
            let after = h
                .state()
                .canvas
                .diagnostics
                .selected()
                .map(|r| r.label.as_str());
            println!("related scale={scale} before={forward:?} after={after:?} target={target:?}");
            changed += usize::from(after != Some(forward));
            assert!(!h.state().session.unsaved());
        }
        assert_eq!(
            changed, 0,
            "same target may be related to distinct directed diagnostics"
        );
    }
    #[test]
    fn whole49_overflow_scroll_and_palette() {
        for width in [1280., 1366.] {
            for scale in [1., 1.5] {
                let root = tempfile::tempdir().unwrap();
                let mut e = crate::shortcuts::tests::editor(root.path());
                let title = "Equal long tab name repeated for every map";
                for _ in 2..=8 {
                    e.session.add_map(title).unwrap();
                }
                e.session.save().unwrap();
                let mut h = build(e, width, scale);
                for n in 2..=8 {
                    h.state_mut().open_from_list(MapId(n));
                    h.run();
                    let tab = h
                        .get_by_role_and_label(Role::Button, &format!("{n} · {title}"))
                        .rect();
                    let frame = h.state().canvas.drawn.unwrap().0;
                    assert!(
                        frame.left() <= tab.left()
                            && tab.right() <= frame.right()
                            && tab.bottom() < frame.top()
                    );
                }
                let tab = h
                    .get_by_role_and_label(Role::Button, &format!("8 · {title}"))
                    .rect();
                h.hover_at(tab.center());
                h.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0., 2500.),
                    phase: egui::TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                });
                h.run_steps(60);
                let first = h.get_by_role_and_label(Role::Button, "1 · Map 1").rect();
                assert!(h
                    .state()
                    .canvas
                    .drawn
                    .unwrap()
                    .0
                    .x_range()
                    .contains(first.center().x));
                click(&mut h, first.center());
                h.run();
                assert_eq!(h.state().session.map_id(), MapId(1));
                let second = h
                    .get_by_role_and_label(Role::Button, &format!("2 · {title}"))
                    .rect()
                    .center();
                h.key_press(Key::P);
                h.run();
                assert!(h.state().canvas.palette_open());
                click(&mut h, second);
                h.run();
                assert!(!h.state().canvas.palette_open());
                assert_eq!(h.state().session.map_id(), MapId(1));
                click(&mut h, second);
                h.run();
                assert_eq!(h.state().session.map_id(), MapId(2));
                assert!(!h.state().session.unsaved());
                println!(
                    "overflow width={width} scale={scale} palette_outside_click_dismissed=true"
                );
            }
        }
    }
}
