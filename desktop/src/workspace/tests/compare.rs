//! The comparison overlay is read-only: it draws another map and takes no part in editing.
use super::*;
use bdrpg::project::MapId;
use std::collections::BTreeMap;
use std::path::Path;

const ACTIVE: MapId = MapId(1);
const REFERENCE: MapId = MapId(2);

fn paint(s: &mut Session, tool: Tool, from: (f32, f32), to: (f32, f32)) {
    s.tool = tool;
    s.begin_stroke(from);
    s.extend_stroke(to);
    assert!(s.finish_stroke().unwrap());
}

/// Map 1 holds a ring of floors around (6, 1). Map 2, "Upper floor", covers x -4 to 8 and z -3
/// to 3 at level 0 with walls along z 0 and a floor in the ring's hole. Saved, map 1 open.
fn editor(root: &Path) -> Editor {
    let mut editor = crate::shortcuts::tests::editor(root);
    let s = &mut editor.session;
    assert_eq!(s.map_id(), ACTIVE);
    for z in 0..3 {
        paint(s, Tool::Floor, (5.5, z as f32 + 0.5), (7.5, z as f32 + 0.5));
    }
    paint(s, Tool::Erase, (6.5, 1.5), (6.5, 1.5));
    assert_eq!(s.add_map("Upper floor").unwrap(), REFERENCE);
    assert!(s.open_map(REFERENCE));
    s.elevation = Elevation::from_level(0);
    for z in -3..=3 {
        paint(
            s,
            Tool::Floor,
            (-3.5, z as f32 + 0.5),
            (8.5, z as f32 + 0.5),
        );
    }
    paint(s, Tool::Wall, (0.5, 0.05), (3.5, 0.05));
    paint(s, Tool::Door, (6.95, 1.5), (6.95, 1.5));
    assert!(s.open_map(ACTIVE));
    s.elevation = Elevation::from_level(0);
    s.tool = Tool::Floor;
    s.save().unwrap();
    assert!(!s.unsaved() && s.revision() > 0);
    editor
}

fn harness_for(editor: Editor) -> Harness<'static, Editor> {
    let mut editor = editor;
    editor
        .canvas
        .set_view(crate::canvas::View::new(vec2(0.5, 0.5), 40.0));
    let mut h = Harness::builder()
        .with_size(vec2(1366., 768.))
        .build_ui_state(
            |ui, editor| {
                crate::shortcuts::route(ui.ctx(), editor);
                show(ui, editor);
            },
            editor,
        );
    h.run();
    h
}

fn press(h: &mut Harness<'_, Editor>, at: egui::Pos2, to: egui::Pos2) {
    elevation_button(h, at, true);
    h.run();
    h.input_mut().events.push(egui::Event::PointerMoved(to));
    h.run();
    elevation_button(h, to, false);
    h.run();
}

/// The colour on top of the map mesh at `at`.
fn map_pixel(h: &Harness<'_, Editor>, at: egui::Pos2) -> Color32 {
    h.output()
        .shapes
        .iter()
        .find_map(|s| {
            let egui::Shape::Mesh(mesh) = &s.shape else {
                return None;
            };
            mesh.vertices.as_chunks::<4>().0.iter().rev().find_map(|q| {
                egui::Rect::from_two_pos(q[0].pos, q[3].pos)
                    .contains(at)
                    .then_some(q[0].color)
            })
        })
        .expect("map mesh")
}

/// Text drawn over the Map View, without the comparison legend.
fn captions(h: &Harness<'_, Editor>) -> Vec<String> {
    let (frame, _) = h.state().canvas.drawn.unwrap();
    let mut texts: Vec<String> = h
        .output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(text) if frame.contains(text.pos) => {
                Some(text.galley.text().to_owned())
            }
            _ => None,
        })
        .filter(|t| !legend_row(t))
        .collect();
    texts.sort();
    texts
}

fn legend_row(text: &str) -> bool {
    [
        "Active · ",
        "Reference",
        "Offset ",
        "Hidden",
        "Not drawn",
        "No reference",
    ]
    .iter()
    .any(|p| text.starts_with(p))
}

fn legend(h: &Harness<'_, Editor>) -> Vec<String> {
    h.output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(text) if legend_row(text.galley.text()) => {
                Some(text.galley.text().to_owned())
            }
            _ => None,
        })
        .collect()
}

fn records(s: &Session, id: MapId) -> String {
    let map = &s.project().maps()[&id];
    serde_json::to_string(&bdrpg::project::canonical_records(map.dungeon())).unwrap()
}

fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.insert(path.display().to_string(), std::fs::read(&path).unwrap());
            }
        }
    }
    out
}

#[derive(Debug, PartialEq)]
struct Outcome {
    active: String,
    reference: String,
    revisions: (u64, u64),
    can_undo: bool,
    inspected: String,
    hover: Vec<String>,
    pick_hover: Vec<String>,
}

/// Paint, erase, fill, place a wall and pick on cells where the reference has floors, walls
/// and a door, the same way with and without a comparison.
fn script(compare: Option<crate::compare::Settings>) -> (Outcome, Color32) {
    let root = tempfile::tempdir().unwrap();
    let mut editor = editor(root.path());
    if let Some(settings) = compare {
        editor
            .canvas
            .comparisons
            .start(&editor.session, settings)
            .unwrap();
    }
    let mut h = harness_for(editor);
    let tile = |h: &Harness<'_, Editor>, x, z| tile_center(h, x, z);
    // A cell only the reference has a floor on.
    let lone = tile(&h, -3, -2);
    let drawn = map_pixel(&h, lone);
    let (a, b) = (tile(&h, 0, 0), tile(&h, 3, 0));
    press(&mut h, a, b);
    h.state_mut().session.tool = Tool::Erase;
    let a = tile(&h, 1, 0);
    press(&mut h, a, a);
    h.state_mut().session.tool = Tool::Fill;
    let a = tile(&h, 6, 1);
    press(&mut h, a, a);
    // The north side of (2, 0), where the reference already has a wall.
    h.state_mut().session.tool = Tool::Wall;
    let side = tile(&h, 2, 0) - vec2(0., 18.);
    press(&mut h, side, side);
    h.state_mut().session.tool = Tool::Floor;
    h.hover_at(lone);
    h.run();
    let hover = captions(&h);
    h.state_mut().canvas.inspection.picking = true;
    press(&mut h, lone, lone);
    let a = tile(&h, 6, 1);
    h.hover_at(a);
    h.run();
    let pick_hover = captions(&h);
    let editor = h.state();
    let s = &editor.session;
    let outcome = Outcome {
        active: records(s, ACTIVE),
        reference: records(s, REFERENCE),
        revisions: (s.map_revision(ACTIVE), s.map_revision(REFERENCE)),
        can_undo: s.can_undo(),
        inspected: format!(
            "{:?} {}",
            editor.canvas.inspection.current(s),
            editor.canvas.inspection.picking
        ),
        hover,
        pick_hover,
    };
    (outcome, drawn)
}

#[test]
fn the_reference_takes_no_part_in_painting_erasing_filling_walls_or_picking() {
    let (plain, empty) = script(None);
    // The script did edit the active map: floors, an erase, a fill and a wall.
    let start = {
        let root = tempfile::tempdir().unwrap();
        let editor = editor(root.path());
        (
            records(&editor.session, ACTIVE),
            editor.session.map_revision(ACTIVE),
        )
    };
    assert_ne!(plain.active, start.0);
    assert!(plain.revisions.0 > start.1, "{plain:?}");
    let mut settings = crate::compare::Settings::new(REFERENCE);
    for (opacity, outline_only, floors, boundaries) in [
        (45, false, true, true),
        (100, false, true, true),
        (100, true, true, true),
        (100, false, false, true),
        (100, false, true, false),
    ] {
        settings.opacity = opacity;
        settings.outline_only = outline_only;
        settings.floors = floors;
        settings.boundaries = boundaries;
        let (compared, drawn) = script(Some(settings));
        assert_eq!(compared, plain, "{settings:?}");
        if floors && !outline_only {
            assert_ne!(
                drawn, empty,
                "the overlay should fill the reference-only floor"
            );
        }
    }
}

#[test]
fn comparison_settings_never_touch_revisions_history_or_saved_files() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness_for(editor(root.path()));
    let directory = h.state().session.directory().to_path_buf();
    let saved = files(&directory);
    let before = {
        let s = &h.state().session;
        (
            s.revision(),
            s.map_revision(REFERENCE),
            s.can_undo(),
            s.can_redo(),
        )
    };
    let unchanged = |h: &Harness<'_, Editor>, step: &str| {
        let s = &h.state().session;
        assert_eq!(
            (
                s.revision(),
                s.map_revision(REFERENCE),
                s.can_undo(),
                s.can_redo()
            ),
            before,
            "{step}"
        );
        assert!(!s.unsaved(), "{step}");
        assert_eq!(files(&directory), saved, "{step}");
    };
    h.get_by_label("View").click();
    h.run();
    h.get_by_label("Compare with map ⏵").hover();
    h.run();
    h.get_by_label("2 · Upper floor").click();
    h.run();
    let settings = |h: &Harness<'_, Editor>| h.state().canvas.comparisons.get(ACTIVE).copied();
    assert_eq!(settings(&h), Some(crate::compare::Settings::new(REFERENCE)));
    unchanged(&h, "choose");
    assert!(legend(&h).contains(&"Reference · 2 Upper floor".to_owned()));

    h.get_by_label("Show").click();
    h.run();
    assert!(!settings(&h).unwrap().visible);
    assert!(legend(&h).contains(&"Hidden".to_owned()));
    unchanged(&h, "hide");
    h.get_by_label("Show").click();
    h.run();

    h.get_by_label("Opacity").focus();
    h.run();
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert_eq!(settings(&h).unwrap().opacity, 50);
    unchanged(&h, "opacity");

    for (label, text) in [("X", "3"), ("Z", "-2"), ("Height", "1.5")] {
        h.get_by_label(label).click();
        h.run();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.get_by_label(label).type_text(text);
        h.key_press(egui::Key::Enter);
        h.run();
        unchanged(&h, label);
    }
    assert_eq!(
        settings(&h).unwrap().offset,
        crate::compare::Offset {
            x: 3,
            z: -2,
            height_tenths: 15
        }
    );
    assert!(legend(&h).contains(&"Offset +3, -2 · height +1.5 · 50%".to_owned()));
    // The brush keeps its own elevation.
    assert_eq!(h.state().session.elevation, Elevation::from_level(0));
    h.get_by_label("Reset").click();
    h.run();
    assert_eq!(
        settings(&h).unwrap().offset,
        crate::compare::Offset::default()
    );
    unchanged(&h, "reset");

    h.get_by_label("Layers").click();
    h.run();
    h.get_by_label("Outline only").click();
    h.run();
    assert!(settings(&h).unwrap().outline_only);
    unchanged(&h, "outline");

    h.get_by_label("View").click();
    h.run();
    h.get_by_label("Stop comparing").click();
    h.run();
    assert_eq!(settings(&h), None);
    assert!(legend(&h).is_empty());
    unchanged(&h, "stop");
    // Saving afterwards writes what was already there.
    h.state_mut().session.save().unwrap();
    assert_eq!(files(&directory), saved);
}

#[test]
fn each_map_keeps_its_own_comparison_across_tab_switches() {
    let root = tempfile::tempdir().unwrap();
    let mut editor = editor(root.path());
    let third = editor.session.add_map("Annex").unwrap();
    let mut h = harness_for(editor);
    let mut first = crate::compare::Settings::new(REFERENCE);
    first.offset.x = 2;
    first.opacity = 70;
    let e = h.state_mut();
    e.canvas.comparisons.start(&e.session, first).unwrap();
    h.run();
    h.state_mut().open_from_list(REFERENCE);
    h.run();
    assert_eq!(h.state().session.map_id(), REFERENCE);
    assert!(legend(&h).is_empty());
    let e = h.state_mut();
    e.canvas
        .comparisons
        .start(&e.session, crate::compare::Settings::new(third))
        .unwrap();
    h.run();
    assert!(legend(&h).contains(&"Reference · 3 Annex".to_owned()));
    h.state_mut().open_from_list(ACTIVE);
    h.run();
    assert_eq!(h.state().canvas.comparisons.get(ACTIVE), Some(&first));
    assert!(legend(&h).contains(&"Offset +2, 0 · height 0 · 70%".to_owned()));
    assert_eq!(
        h.state()
            .canvas
            .comparisons
            .get(REFERENCE)
            .map(|s| s.reference),
        Some(third)
    );
}

#[test]
fn unsaved_edits_undo_and_renames_on_the_reference_show_at_once() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness_for(editor(root.path()));
    let e = h.state_mut();
    e.canvas
        .comparisons
        .start(&e.session, crate::compare::Settings::new(REFERENCE))
        .unwrap();
    h.run();
    let shown = |h: &Harness<'_, Editor>| {
        let shown = h.state().canvas.comparisons.shown.clone().unwrap();
        (shown.floors, shown.name)
    };
    let (rows, _) = shown(&h);
    // A lone floor on the reference, unsaved, adds a row run.
    h.state_mut().open_from_list(REFERENCE);
    h.run();
    let s = &mut h.state_mut().session;
    s.elevation = Elevation::from_level(0);
    paint(s, Tool::Floor, (-1.5, 6.5), (-1.5, 6.5));
    h.state_mut().open_from_list(ACTIVE);
    h.run();
    assert!(h.state().session.unsaved());
    assert_eq!(shown(&h).0, rows + 1);
    // Undo on the reference while the active map stays open.
    h.state_mut().open_from_list(REFERENCE);
    h.run();
    assert!(h.state_mut().session.undo());
    h.state_mut().open_from_list(ACTIVE);
    h.run();
    assert_eq!(shown(&h).0, rows);
    assert!(h.state_mut().session.rename_map(REFERENCE, "Gallery"));
    h.run();
    assert_eq!(shown(&h).1, "Gallery");
    assert!(legend(&h).contains(&"Reference · 2 Gallery".to_owned()));
}

#[test]
fn closing_the_reference_tab_keeps_the_comparison_and_deleting_the_map_ends_it() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness_for(editor(root.path()));
    h.state_mut().open_from_list(REFERENCE);
    h.run();
    h.state_mut().open_from_list(ACTIVE);
    h.run();
    let e = h.state_mut();
    e.canvas
        .comparisons
        .start(&e.session, crate::compare::Settings::new(REFERENCE))
        .unwrap();
    h.run();
    // The tab strip comes before the reference bar, whose × stops comparing.
    let closes: Vec<_> = h.query_all_by_role_and_label(Role::Button, "×").collect();
    assert_eq!(closes.len(), 2);
    closes[0].click();
    h.run();
    assert!(h.state().canvas.comparisons.get(ACTIVE).is_some());
    assert!(legend(&h).contains(&"Reference · 2 Upper floor".to_owned()));
    assert!(h.state_mut().session.delete_map(REFERENCE));
    h.run();
    assert_eq!(h.state().canvas.comparisons.get(ACTIVE), None);
    assert!(legend(&h).is_empty(), "{:?}", legend(&h));
    assert_eq!(
        h.state().message.as_deref(),
        Some("Stopped comparing with map 2, which was deleted")
    );
    assert_eq!(records(&h.state().session, ACTIVE), {
        let root = tempfile::tempdir().unwrap();
        records(&editor(root.path()).session, ACTIVE)
    });
}

#[test]
fn opening_another_project_clears_every_comparison() {
    let root = tempfile::tempdir().unwrap();
    let mut editor = editor(root.path());
    editor
        .canvas
        .comparisons
        .start(&editor.session, crate::compare::Settings::new(REFERENCE))
        .unwrap();
    let other = tempfile::tempdir().unwrap();
    let mut next = crate::shortcuts::tests::editor(other.path()).session;
    next.add_map("Second").unwrap();
    editor.replace_session(next);
    assert_eq!(editor.canvas.comparisons.get(ACTIVE), None);
    assert_eq!(editor.canvas.comparisons.shown, None);
}

#[path = "../../../../fixtures/strata.rs"]
#[allow(dead_code)]
mod strata;

/// The Strata demo: B2F Cistern, B1F Gallery and Survey Annex on 3 m cells.
fn strata_harness(root: &Path) -> Harness<'static, Editor> {
    let mut project = bdrpg::project::Project::default();
    project
        .add_map("B2F Cistern".into(), strata::b2f())
        .unwrap();
    project
        .add_map("B1F Gallery".into(), strata::b1f())
        .unwrap();
    project
        .add_map("Survey Annex".into(), strata::annex())
        .unwrap();
    let directory = root.join("strata");
    std::fs::create_dir(&directory).unwrap();
    project.save(&directory).unwrap();
    let session = Session::open(&directory, Some(ACTIVE)).unwrap();
    let mut editor = crate::shortcuts::tests::editor(root);
    editor.replace_session(session);
    harness_for(editor)
}

#[test]
fn strata_lines_up_on_the_landing_and_refuses_the_annex_units() {
    let root = tempfile::tempdir().unwrap();
    let mut h = strata_harness(root.path());
    let mut settings = crate::compare::Settings::new(REFERENCE);
    settings.offset.height_tenths = i32::from(strata::B2F_LANDING) * 10;
    let e = h.state_mut();
    e.session.elevation = Elevation::from_level(strata::B2F_LANDING);
    e.canvas.comparisons.start(&e.session, settings).unwrap();
    h.run();
    let shown = h.state().canvas.comparisons.shown.clone().unwrap();
    assert_eq!(shown.heights, [0]);
    assert_eq!(shown.unsupported, None);
    assert!(legend(&h).contains(&"Reference 0 at 4 (landing in band 4)".to_owned()));
    // Viewing B2F's own floor, nothing of B1F lands there until a band is fixed.
    h.state_mut().session.elevation = Elevation::from_level(strata::B2F_BASE);
    h.run();
    assert!(h
        .state()
        .canvas
        .comparisons
        .shown
        .as_ref()
        .unwrap()
        .heights
        .is_empty());
    h.state_mut()
        .canvas
        .comparisons
        .get_mut(ACTIVE)
        .unwrap()
        .band = crate::compare::Band::Fixed(0);
    h.run();
    assert_eq!(
        h.state().canvas.comparisons.shown.as_ref().unwrap().heights,
        [0]
    );

    let e = h.state_mut();
    e.canvas.comparisons.set_reference(ACTIVE, MapId(3));
    h.run();
    let shown = h.state().canvas.comparisons.shown.clone().unwrap();
    assert_eq!(
        shown.unsupported,
        Some(crate::compare::Unsupported::CellWidth(2000, 3000))
    );
    assert!(legend(&h)
        .contains(&"Not drawn: its cells are 3000 mm wide and this map's are 2000 mm".to_owned()));
    assert!(!h.state().session.unsaved());
}
