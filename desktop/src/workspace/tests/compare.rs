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
    paint(s, Tool::Wall, (2.95, 0.5), (2.95, 0.5));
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

/// Pointer uses a genuine click, unlike the paint-drag helper above. The
/// default kittest simulation step is 0.25s and draining repaints between
/// the three drag updates can outlast egui's ordinary click duration.
fn pointer_click(h: &mut Harness<'_, Editor>, at: egui::Pos2) {
    h.hover_at(at);
    h.run();
    let map = h.ctx.read_response(egui::Id::new("map_canvas")).unwrap();
    assert!(map.enabled() && map.interact_rect.contains(at));
    assert_eq!(h.ctx.layer_id_at(at), Some(map.layer_id));
    let start = h.ctx.input(|i| i.time) + 0.1;
    h.input_mut().time = Some(start);
    elevation_button(h, at, true);
    h.step();
    assert!(h.state().canvas.non_pencil_primary_active());
    h.input_mut().time = Some(start + 0.050);
    elevation_button(h, at, false);
    h.step();
    h.input_mut().time = None;
    assert!(!h.state().canvas.non_pencil_primary_active());
    h.run();
}

/// The colour of the topmost triangle of the map mesh that covers `at`.
fn map_pixel(h: &Harness<'_, Editor>, at: egui::Pos2) -> Color32 {
    let cross = |o: egui::Pos2, a: egui::Pos2, b: egui::Pos2| {
        (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
    };
    h.output()
        .shapes
        .iter()
        .find_map(|s| {
            let egui::Shape::Mesh(mesh) = &s.shape else {
                return None;
            };
            mesh.indices.chunks(3).rev().find_map(|t| {
                let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[t[i] as usize]);
                let sides = [
                    cross(a.pos, b.pos, at),
                    cross(b.pos, c.pos, at),
                    cross(c.pos, a.pos, at),
                ];
                let inside = sides.iter().all(|&d| d >= 0.) || sides.iter().all(|&d| d <= 0.);
                inside.then_some(a.color)
            })
        })
        .expect("map mesh")
}

/// The screen point of world position (`x`, `z`) in the Map View.
fn world(h: &Harness<'_, Editor>, x: f32, z: f32) -> egui::Pos2 {
    let (rect, view) = h.state().canvas.drawn.unwrap();
    assert!(
        rect.contains(view.to_screen(rect, egui::pos2(x, z))),
        "({x}, {z}) is off screen"
    );
    view.to_screen(rect, egui::pos2(x, z))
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

/// The legend's rows, in the Map View's lower right quarter.
fn legend(h: &Harness<'_, Editor>) -> Vec<String> {
    let corner = h
        .state()
        .canvas
        .drawn
        .map(|(frame, _)| egui::Rect::from_min_max(frame.center(), frame.max));
    h.output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(text)
                if legend_row(text.galley.text())
                    && corner.is_some_and(|c| c.contains(text.pos)) =>
            {
                Some(text.galley.text().to_owned())
            }
            _ => None,
        })
        .collect()
}

fn records(s: &Session, id: MapId) -> String {
    let map = &s.project().maps()[&id];
    serde_json::to_string(&map.dungeon().records()).unwrap()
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
fn script(compare: Option<crate::compare::Settings>) -> (Outcome, Color32, Color32) {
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
    // The east side of (2, 0), a shared edge just joined by the new floor
    // paint. The reference already has a manually placed wall there.
    h.state_mut().session.tool = Tool::Wall;
    let side = tile(&h, 2, 0) + vec2(18., 0.);
    press(&mut h, side, side);
    h.state_mut().session.tool = Tool::Floor;
    h.hover_at(lone);
    h.run();
    let hover = captions(&h);
    // Enter Pointer through its actual mode control and settle the displayed
    // map before clicking. A positive active target prevents a vacuous
    // None-versus-None comparison when the new primary owner refuses input.
    h.get_by_role_and_label(Role::Button, "Pointer").click();
    h.run();
    assert_eq!(h.state().canvas.mode(), MapMode::Pointer);
    let known = bdrpg::spatial::Cell::new(0, 0, 0);
    let id = h.state().session.map().dungeon().at(known).unwrap();
    let active = tile(&h, 0, 0);
    pointer_click(&mut h, active);
    assert_eq!(
        h.state().inspected(),
        Some(crate::inspect::Target::Tile(id))
    );
    let lone = tile(&h, -3, -2);
    assert_eq!(h.state().canvas.comparisons.get(ACTIVE).copied(), compare);
    let cell = bdrpg::spatial::Cell::new(-3, -2, 0);
    let s = &h.state().session;
    assert!(s.map().dungeon().at(cell).is_none());
    assert!(s.project().maps()[&REFERENCE].dungeon().at(cell).is_some());
    let pointer_drawn = map_pixel(&h, lone);
    pointer_click(&mut h, lone);
    assert_eq!(h.state().inspected(), None);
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
            editor.canvas.inspection.picking()
        ),
        hover,
        pick_hover,
    };
    (outcome, drawn, pointer_drawn)
}

#[test]
fn the_reference_takes_no_part_in_painting_erasing_filling_walls_or_picking() {
    let (plain, empty, pointer_empty) = script(None);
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
        let (compared, drawn, pointer_drawn) = script(Some(settings));
        assert_eq!(compared, plain, "{settings:?}");
        if floors && !outline_only {
            assert_ne!(
                drawn, empty,
                "the overlay should fill the reference-only floor"
            );
            assert_ne!(
                pointer_drawn, pointer_empty,
                "the reference-only floor must still be rendered in Pointer"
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

    for (label, text) in [("X", "3"), ("Z", "-2"), ("Height", "0.15")] {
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
    // The legend names the maps and heights; the bar already shows the offset and opacity.
    assert!(
        legend(&h).contains(&"Reference 0 at 0.15 (landing in band 0)".to_owned()),
        "{:?}",
        legend(&h)
    );
    // The Height offset still uses hundredths: the inclusive upper edge
    // stays in band 0, and one more hundredth moves it out.
    for (text, expected) in [
        ("0.50", "Reference 0 at 0.5 (landing in band 0)"),
        ("0.51", "No reference floors landing in band 0"),
    ] {
        h.get_by_label("Height").click();
        h.run();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.get_by_label("Height").type_text(text);
        h.key_press(egui::Key::Enter);
        h.run();
        assert!(
            legend(&h).contains(&expected.to_owned()),
            "{:?}",
            legend(&h)
        );
        unchanged(&h, text);
    }
    assert!(!legend(&h).iter().any(|row| row.starts_with("Offset")));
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
    // Layers edits in place rather than dismissing after each checkbox.
    h.get_by_label("Legend").click();
    h.run();
    assert!(!settings(&h).unwrap().legend);
    assert!(legend(&h).is_empty());
    unchanged(&h, "legend");
    assert!(h.query_by_label("Legend").is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("Legend").is_none());
    h.get_by_label("Layers").click();
    h.run();
    assert!(h.query_by_label("Legend").is_some());
    // A normal click on the separate Show display control dismisses Layers.
    h.get_by_label("Show").click();
    h.run();
    assert!(h.query_by_label("Legend").is_none());
    unchanged(&h, "dismiss Layers outside");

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
    assert!(legend(&h).contains(&"Reference 0 at 0 (landing in band 0)".to_owned()));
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
        (shown.filtered_floor_runs, shown.name)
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
    assert!(legend(&h).contains(&"Reference 0 at 0.4 (landing in band 0)".to_owned()));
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

    // A cell only B1F fills (x 17, east of B2F's hall): drawn now, and bare once the reference
    // is a map whose units differ.
    h.state_mut()
        .canvas
        .set_view(crate::canvas::View::new(vec2(10., 6.5), 40.0));
    h.run();
    let east = (17.5, 4.5);
    let compared = map_pixel(&h, world(&h, east.0, east.1));
    let bare = {
        let root = tempfile::tempdir().unwrap();
        let mut bare = strata_harness(root.path());
        bare.state_mut().session.elevation = Elevation::from_level(strata::B2F_BASE);
        bare.state_mut()
            .canvas
            .set_view(crate::canvas::View::new(vec2(10., 6.5), 40.0));
        bare.run();
        map_pixel(&bare, world(&bare, east.0, east.1))
    };
    assert_ne!(
        compared, bare,
        "B1F should fill the cell east of B2F's east room"
    );

    let e = h.state_mut();
    e.canvas.comparisons.set_reference(ACTIVE, MapId(3));
    h.run();
    assert_eq!(
        map_pixel(&h, world(&h, east.0, east.1)),
        bare,
        "nothing of B1F may draw under the annex's name"
    );
    for control in ["Show", "Opacity", "X", "Z", "Height"] {
        assert!(
            h.get_by_label(control).accesskit_node().is_disabled(),
            "{control} should be greyed when units differ"
        );
    }
    let shown = h.state().canvas.comparisons.shown.clone().unwrap();
    assert_eq!(
        shown.unsupported,
        Some(crate::compare::Unsupported::CellWidth(2000, 3000))
    );
    assert!(legend(&h)
        .contains(&"Not drawn: its cells are 3000 mm wide and this map's are 2000 mm".to_owned()));
    assert!(!h.state().session.unsaved());
}

/// The Map View of the test project, centred on (`x`, `z`), compared as `compare` says.
fn drawn_with(
    root: &Path,
    compare: Option<crate::compare::Settings>,
    color_elevations: bool,
    center: (f32, f32),
) -> Harness<'static, Editor> {
    let mut editor = editor(root);
    editor.canvas.color_elevations = color_elevations;
    if let Some(settings) = compare {
        editor
            .canvas
            .comparisons
            .start(&editor.session, settings)
            .unwrap();
    }
    let mut h = harness_for(editor);
    h.state_mut()
        .canvas
        .set_view(crate::canvas::View::new(vec2(center.0, center.1), 40.0));
    h.run();
    h
}

/// The map pixel at each world point, drawn as `compare` says.
fn pixels(
    compare: Option<crate::compare::Settings>,
    color_elevations: bool,
    center: (f32, f32),
    points: &[(f32, f32)],
) -> Vec<Color32> {
    let root = tempfile::tempdir().unwrap();
    let h = drawn_with(root.path(), compare, color_elevations, center);
    points
        .iter()
        .map(|&(x, z)| map_pixel(&h, world(&h, x, z)))
        .collect()
}

fn compared(opacity: u8) -> crate::compare::Settings {
    let mut settings = crate::compare::Settings::new(REFERENCE);
    settings.opacity = opacity;
    settings
}

#[test]
fn a_fixed_band_stays_within_the_editable_levels() {
    let root = tempfile::tempdir().unwrap();
    let mut settings = crate::compare::Settings::new(REFERENCE);
    settings.band = crate::compare::Band::Fixed(99);
    let mut h = drawn_with(root.path(), Some(settings), false, (0.5, 0.5));
    h.run();
    assert_eq!(
        h.state().canvas.comparisons.get(ACTIVE).unwrap().band,
        crate::compare::Band::Fixed(1)
    );
}

#[test]
fn the_reference_never_tints_the_open_maps_floors() {
    // Inside an active floor the reference also covers: off its hatch line, and on it.
    let active = [(5.3, 0.3), (5.5, 0.5)];
    // A cell only the reference has, with a hatch line: off the line, and on it.
    let lone = [(-2.8, -0.8), (-2.5, -0.5)];
    for color_elevations in [false, true] {
        let plain = pixels(None, color_elevations, (0.5, 0.5), &active);
        assert_eq!(plain[0], plain[1]);
        for opacity in [20, 45, 100] {
            let settings = Some(compared(opacity));
            assert_eq!(
                pixels(settings, color_elevations, (0.5, 0.5), &active),
                plain,
                "{opacity}% with Color by elevation {color_elevations}"
            );
            // Reference floors carry a hatch the open map's floors never have.
            let [fill, hatch] = pixels(settings, color_elevations, (0.5, 0.5), &lone)[..] else {
                unreachable!()
            };
            assert_ne!(fill, hatch, "{opacity}%");
            assert_ne!(fill, plain[0]);
            assert_ne!(hatch, plain[0]);
        }
    }
}

#[test]
fn the_reference_draws_where_its_offset_puts_it() {
    let fill = |settings: crate::compare::Settings, center, at| {
        let drawn = pixels(Some(settings), false, center, &[at])[0];
        let empty = pixels(None, false, center, &[at])[0];
        (drawn, empty)
    };
    let ink = crate::compare::INK.gamma_multiply((0.45f32 * 1.5).min(1.));
    // The manually placed wall at (1.5, 0) and an automatically placed wall on
    // the west edge at (-4, -2.9) move with the floors.
    let edges = |x: i32, z: i32| {
        [
            (1.5 + x as f32, z as f32),
            (-4. + x as f32, -2.9 + z as f32),
        ]
    };
    // The reference covers cells x -4 to 8 and z -3 to 3. Each offset moves its corner cell
    // (-4, -3) and leaves that cell empty.
    for (x, z) in [(2, -3), (-1, 1)] {
        let mut settings = compared(45);
        settings.offset.x = x;
        settings.offset.z = z;
        let corner = ((-4 + x) as f32 + 0.2, (-3 + z) as f32 + 0.2);
        let (drawn, empty) = fill(settings, (0.5, -1.), corner);
        assert_ne!(drawn, empty, "offset {x}, {z}: no fill at the moved corner");
        let (drawn, empty) = fill(settings, (0.5, -1.), (-3.8, -2.8));
        assert_eq!(drawn, empty, "offset {x}, {z}: fill left at the corner");
        // The far corner, (8, 3), moves the same way.
        let far = ((8 + x) as f32 + 0.8, (3 + z) as f32 + 0.8);
        let (drawn, empty) = fill(settings, (4., 0.), far);
        assert_ne!(
            drawn, empty,
            "offset {x}, {z}: no fill at the moved far corner"
        );
        let (drawn, empty) = fill(settings, (4., 0.), (8.8, 3.8));
        assert_eq!(drawn, empty, "offset {x}, {z}: fill left at the far corner");
        let moved = pixels(Some(settings), false, (0.5, -1.), &edges(x, z));
        assert_eq!(
            moved,
            [ink, ink],
            "offset {x}, {z}: wall and edge at the moved place"
        );
        let left = pixels(Some(settings), false, (0.5, -1.), &edges(0, 0));
        assert!(
            left.iter().all(|&c| c != ink),
            "offset {x}, {z}: wall or edge left behind: {left:?}"
        );
    }
    // Far across, with only the moved copy in view.
    let mut settings = compared(45);
    settings.offset.x = 40;
    let (drawn, empty) = fill(settings, (40.5, 0.5), (36.2, -2.8));
    assert_ne!(
        drawn, empty,
        "the moved copy should draw when only it is in view"
    );
    assert_eq!(
        pixels(Some(settings), false, (40.5, 0.5), &edges(40, 0)),
        [ink, ink],
        "the moved copy's wall and edge should draw when only they are in view"
    );
}

#[test]
fn show_and_opacity_set_how_strongly_the_reference_draws() {
    let at = [(-2.8, -1.8)];
    let empty = pixels(None, false, (0.5, 0.5), &at)[0];
    // Shown first, then hidden: nothing of the last frame stays.
    let root = tempfile::tempdir().unwrap();
    let mut h = drawn_with(root.path(), Some(compared(100)), false, (0.5, 0.5));
    assert_ne!(map_pixel(&h, world(&h, at[0].0, at[0].1)), empty);
    h.state_mut()
        .canvas
        .comparisons
        .get_mut(ACTIVE)
        .unwrap()
        .visible = false;
    h.run();
    assert_eq!(map_pixel(&h, world(&h, at[0].0, at[0].1)), empty);
    assert_eq!(pixels(Some(compared(0)), false, (0.5, 0.5), &at)[0], empty);
    let alpha: Vec<u8> = [20, 45, 100]
        .map(|opacity| pixels(Some(compared(opacity)), false, (0.5, 0.5), &at)[0].a())
        .to_vec();
    assert!(
        alpha[0] < alpha[1] && alpha[1] < alpha[2],
        "fill alpha by opacity: {alpha:?}"
    );
}

#[test]
fn the_layers_choose_fill_outline_and_walls() {
    // Inside the reference, on its west floor-outline dash, midway through the
    // next outline gap and on its manually placed internal wall. The west
    // wall was automatically placed and is always solid in the walls layer.
    let points = [(-2.8, -1.8), (-4., -2.9), (-4., -2.65), (1.5, 0.)];
    let empty = pixels(None, false, (0.5, 0.5), &points);
    let alpha = 45f32 / 100.;
    let ink = crate::compare::INK.gamma_multiply((alpha * 1.5).min(1.));
    let drawn = |floors, outline_only, boundaries| {
        let mut settings = compared(45);
        settings.floors = floors;
        settings.outline_only = outline_only;
        settings.boundaries = boundaries;
        pixels(Some(settings), false, (0.5, 0.5), &points)
    };
    let all = drawn(true, false, true);
    assert_ne!(all[0], empty[0], "fill");
    assert_eq!(
        [all[1], all[2], all[3]],
        [ink; 3],
        "both placement routes create solid walls"
    );

    let outline = drawn(true, true, false);
    assert_eq!(outline[0], empty[0], "outline only still fills");
    assert_eq!(outline[1], ink, "outline only should keep the edge dash");
    assert_eq!(
        outline[2], empty[2],
        "floor outline leaves a gap when walls are off"
    );
    assert_ne!(outline[3], ink, "walls layer off still draws the wall");

    let none = drawn(false, false, false);
    assert_eq!(none, empty, "floors and walls off should draw nothing");
    let walls = drawn(false, false, true);
    assert_eq!(walls[0], empty[0], "floors off still fills");
    assert_eq!(
        [walls[1], walls[2], walls[3]],
        [ink; 3],
        "walls on without floors"
    );
}

#[test]
fn the_comparison_bar_keeps_each_control_on_one_line_when_narrow() {
    // Every window width down to the smallest desktop at scale 1.5, where the bar wraps.
    for width in (800..=1400).step_by(10) {
        let root = tempfile::tempdir().unwrap();
        let mut editor = editor(root.path());
        editor
            .canvas
            .comparisons
            .start(&editor.session, crate::compare::Settings::new(REFERENCE))
            .unwrap();
        let mut h = Harness::builder()
            .with_size(vec2(width as f32, 600.))
            .build_ui_state(
                |ui, editor| {
                    crate::shortcuts::route(ui.ctx(), editor);
                    show(ui, editor);
                },
                editor,
            );
        h.run();
        let row = h.get_by_label("Reset").rect().height();
        for label in ["Layers", "Reset", "Show"] {
            let rect = h.get_by_label(label).rect();
            assert!(
                rect.height() <= row + 1. && rect.width() > rect.height(),
                "{label} at {width} wide: {rect:?}"
            );
        }
    }
}

#[test]
fn comparison_number_keys_step_by_one_cell_tick_or_band() {
    let root = tempfile::tempdir().unwrap();
    let mut editor = editor(root.path());
    editor
        .canvas
        .comparisons
        .start(&editor.session, crate::compare::Settings::new(REFERENCE))
        .unwrap();
    let mut h = harness_for(editor);
    let directory = h.state().session.directory().to_path_buf();
    let saved = files(&directory);
    let snapshot = |h: &Harness<'_, Editor>| {
        let s = &h.state().session;
        (
            records(s, ACTIVE),
            records(s, REFERENCE),
            s.revision(),
            s.map_revision(REFERENCE),
            s.can_undo(),
            s.can_redo(),
            s.unsaved(),
        )
    };
    assert!(!h.state().session.unsaved());
    let project_before = snapshot(&h);
    let unchanged = |h: &Harness<'_, Editor>, step: &str| {
        assert_eq!(snapshot(h), project_before, "{step}");
        assert_eq!(files(&directory), saved, "{step}");
    };
    let settings = |h: &Harness<'_, Editor>| h.state().canvas.comparisons.get(ACTIVE).copied();
    let up = |h: &mut Harness<'_, Editor>, label| {
        h.get_by_label(label).focus();
        h.run();
        h.key_press(egui::Key::ArrowUp);
        h.run();
    };
    up(&mut h, "X");
    up(&mut h, "Z");
    up(&mut h, "Height");
    assert_eq!(
        settings(&h).unwrap().offset,
        crate::compare::Offset {
            x: 1,
            z: 1,
            height_tenths: 1,
        }
    );
    unchanged(&h, "offset settings");
    h.get_by_label("Layers").click();
    h.run();
    h.get_by_label("Reference band").click();
    h.run();
    // The selected band value must be directly editable without reopening Layers.
    assert!(h.query_by_label("Band elevation").is_some());
    let crate::compare::Band::Fixed(before) = settings(&h).unwrap().band else {
        panic!("the fixed band should be active");
    };
    unchanged(&h, "select fixed band");
    up(&mut h, "Band elevation");
    assert_eq!(
        settings(&h).unwrap().band,
        crate::compare::Band::Fixed(before + 1)
    );
    unchanged(&h, "step fixed band");

    h.get_by_label("Band elevation").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_by_label("Band elevation").type_text("-1");
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(settings(&h).unwrap().band, crate::compare::Band::Fixed(-1));
    assert!(h.query_by_label("Band elevation").is_some());
    unchanged(&h, "type fixed band");
    // No fractional band IDs: a decimal is invalid, not rounded to 0 or 1.
    h.get_by_label("Band elevation").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.input_mut().events.push(egui::Event::Text("0".into()));
    h.run();
    assert_eq!(settings(&h).unwrap().band, crate::compare::Band::Fixed(-1));
    h.input_mut().events.push(egui::Event::Text(".5".into()));
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(settings(&h).unwrap().band, crate::compare::Band::Fixed(-1));
    unchanged(&h, "reject fractional band");

    // A valid integer remains a draft while its field is focused. Closing
    // Layers with its own toggle or Esc discards it; clicking the map outside
    // the menu accepts it on focus loss, without painting or changing history.
    for (text, dismiss, expected) in [("0", "Layers", -1), ("1", "Esc", -1), ("0", "Map View", 0)] {
        h.get_by_label("Band elevation").click();
        h.run();
        assert!(h.get_by_label("Band elevation").is_focused());
        let owner = h.ctx.memory(|memory| memory.focused()).unwrap();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.get_by_label("Band elevation").type_text(text);
        h.run();
        let field = h.get_by_label("Band elevation");
        assert!(field.is_focused(), "{dismiss}");
        assert_eq!(field.value().as_deref(), Some(text), "{dismiss}");
        assert_eq!(settings(&h).unwrap().band, crate::compare::Band::Fixed(-1));
        unchanged(&h, "valid integer still pending");
        match dismiss {
            "Layers" => h.get_by_label("Layers").click(),
            "Esc" => h.key_press(egui::Key::Escape),
            _ => {
                // The same empty cell used in the outside-click paint guard test.
                let at = world(&h, -2.5, 5.5);
                elevation_button(&mut h, at, true);
                elevation_button(&mut h, at, false);
            }
        }
        h.run();
        assert!(h.query_by_label("Band elevation").is_none(), "{dismiss}");
        assert!(!h.ctx.memory(|memory| memory.has_focus(owner)), "{dismiss}");
        assert_eq!(
            settings(&h).unwrap().band,
            crate::compare::Band::Fixed(expected),
            "{dismiss}"
        );
        assert!(h.state().session.stroke().is_none());
        unchanged(&h, dismiss);
        h.get_by_label("Layers").click();
        h.run();
        assert!(!h.get_by_label("Band elevation").is_focused());
        assert_eq!(
            settings(&h).unwrap().band,
            crate::compare::Band::Fixed(expected),
            "reopen after {dismiss}"
        );
        unchanged(&h, "reopen Layers");
    }
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("Band elevation").is_none());
    unchanged(&h, "dismiss Layers");
    h.state_mut().session.save().unwrap();
    unchanged(&h, "save after comparison edits");
}

#[test]
fn a_cancelled_reference_band_draft_cannot_commit_on_immediate_reopen() {
    use crate::compare::Band;
    for (escape, accesskit_reopen, case) in [
        (false, false, "Layers toggle"),
        (true, false, "Esc then pointer"),
        (true, true, "Esc then accessibility activation"),
    ] {
        let pointer_escape = escape && !accesskit_reopen;
        let root = tempfile::tempdir().unwrap();
        let mut editor = editor(root.path());
        let mut comparison = crate::compare::Settings::new(REFERENCE);
        comparison.band = Band::Fixed(-1);
        editor
            .canvas
            .comparisons
            .start(&editor.session, comparison)
            .unwrap();
        let mut h = harness_for(editor);
        let directory = h.state().session.directory().to_path_buf();
        let saved = files(&directory);
        let snapshot = |h: &Harness<'_, Editor>| {
            let s = &h.state().session;
            (
                records(s, ACTIVE),
                records(s, REFERENCE),
                s.revision(),
                s.map_revision(REFERENCE),
                s.can_undo(),
                s.can_redo(),
                s.unsaved(),
            )
        };
        let before = snapshot(&h);
        let band = |h: &Harness<'_, Editor>| h.state().canvas.comparisons.get(ACTIVE).unwrap().band;
        let focus = |h: &mut Harness<'_, Editor>, accesskit| {
            let node = h.get_by_label("Band elevation");
            if accesskit {
                node.focus();
            } else {
                node.click();
            }
            h.run();
            let field = h.get_by_label("Band elevation");
            assert!(field.is_focused());
            assert_eq!(field.value().as_deref(), Some("-1"), "{case}");
            h.ctx.memory(|memory| memory.focused()).unwrap()
        };
        let pending = |h: &mut Harness<'_, Editor>| {
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
            h.get_by_label("Band elevation").type_text("1");
            h.run();
            let field = h.get_by_label("Band elevation");
            assert!(field.is_focused());
            assert_eq!(field.value().as_deref(), Some("1"));
            assert_eq!(band(h), Band::Fixed(-1));
        };
        let pointer_layers = |h: &mut Harness<'_, Editor>| {
            let layers = h.get_by_label("Layers").rect().center();
            for pressed in [true, false] {
                elevation_button(h, layers, pressed);
            }
        };
        let reopen = |h: &mut Harness<'_, Editor>, old_owner: Option<egui::Id>, stage: &str| {
            let pass = h.ctx.cumulative_pass_nr();
            let (old_node, _) = h.get_by_label("Band elevation").accesskit_node().locate();
            let old_field = h
                .state()
                .number_fields
                .iter()
                .copied()
                .find(|id| id.accesskit_id() == old_node)
                .unwrap();
            if let Some(owner) = old_owner {
                assert_eq!(owner, old_field, "{case}: {stage}");
            }
            if escape {
                for pressed in [true, false] {
                    h.input_mut().events.push(egui::Event::Key {
                        key: egui::Key::Escape,
                        physical_key: Some(egui::Key::Escape),
                        pressed,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
            } else {
                pointer_layers(h);
            }
            h.step();
            assert_eq!(h.ctx.cumulative_pass_nr(), pass + 1, "{case}: {stage}");
            assert!(!egui::Popup::is_any_open(&h.ctx), "{case}: {stage}");
            if let Some(owner) = old_owner {
                assert!(
                    !h.ctx.memory(|memory| memory.has_focus(owner)),
                    "{case}: {stage}"
                );
            }
            assert_eq!(band(h), Band::Fixed(-1), "{case}: {stage}");
            let closed_fields = h.state().number_fields.clone();

            // Reopen in the immediately following pass, not after h.run()
            // has let the focus-loss history expire. Check the committed
            // band before IDs so a stale-draft control fails on behavior.
            if accesskit_reopen {
                h.get_by_label("Layers").click_accesskit();
            } else {
                pointer_layers(h);
            }
            h.step();
            assert_eq!(h.ctx.cumulative_pass_nr(), pass + 2, "{case}: {stage}");
            assert_eq!(band(h), Band::Fixed(-1), "{case}: {stage}");
            let reopened_fields = h.state().number_fields.clone();
            assert!(!reopened_fields.contains(&old_field), "{case}: {stage}");
            assert_eq!(snapshot(h), before);
            assert_eq!(files(&directory), saved);
            assert!(h.state().session.stroke().is_none());

            if pointer_escape {
                // The pinned egui popup draws its content before closing on
                // Esc. A physical Layers click on the very next pass opens,
                // renders and closes again as an outside click, because the
                // old Area response still exists. Even that transient render
                // must not accept the canceled integer.
                assert!(!egui::Popup::is_any_open(&h.ctx), "{case}: {stage}");
                assert!(closed_fields.contains(&old_field), "{case}: {stage}");
                let added: Vec<_> = reopened_fields
                    .iter()
                    .copied()
                    .filter(|id| !closed_fields.contains(id))
                    .collect();
                assert_eq!(added.len(), 1, "{case}: {stage}");
                assert_eq!(
                    reopened_fields.len(),
                    closed_fields.len(),
                    "{case}: {stage}"
                );

                // Let that stock Area response expire in one explicit pass,
                // then open with a fresh click. The first bounded slot may
                // now be reused: its own lost-focus window has passed.
                h.step();
                assert_eq!(h.ctx.cumulative_pass_nr(), pass + 3, "{case}: {stage}");
                assert!(!egui::Popup::is_any_open(&h.ctx), "{case}: {stage}");
                assert!(
                    !h.state().number_fields.contains(&added[0]),
                    "{case}: {stage}"
                );
                pointer_layers(h);
                h.step();
                assert_eq!(h.ctx.cumulative_pass_nr(), pass + 4, "{case}: {stage}");
                assert!(egui::Popup::is_any_open(&h.ctx), "{case}: {stage}");
                assert_eq!(band(h), Band::Fixed(-1), "{case}: {stage}");
                assert_eq!(snapshot(h), before);
                assert_eq!(files(&directory), saved);
                assert!(h.state().session.stroke().is_none());
                let fields = h.state().number_fields.clone();
                assert!(fields.contains(&old_field), "{case}: {stage}");
                fields
            } else {
                assert!(egui::Popup::is_any_open(&h.ctx), "{case}: {stage}");
                reopened_fields
            }
        };
        h.get_by_label("Layers").click();
        h.run();
        let owner = focus(&mut h, false);
        pending(&mut h);

        // Exercise egui's two-pass focus-loss window. Use one UI pass per
        // frame and inject raw batched events: Harness::step would otherwise
        // run a separate frame for each queued click/key event.
        h.ctx
            .options_mut(|options| options.max_passes = 1.try_into().unwrap());
        let fresh_fields = reopen(&mut h, Some(owner), "first cancellation");
        h.run();
        let field = h.get_by_label("Band elevation");
        let (node, _) = field.accesskit_node().locate();
        assert!(fresh_fields.iter().any(|id| id.accesskit_id() == node));
        assert!(!field.is_focused());

        // Reopen once without editing the menu. The first slot may still
        // contain its private, canceled draft, although its focus-loss
        // window has expired. A fresh accessibility focus must restore the
        // committed value even when that exact slot is reused.
        let reused_fields = reopen(&mut h, None, "untouched menu");
        assert!(reused_fields.contains(&owner), "{case}");
        h.run();
        assert_eq!(focus(&mut h, true), owner, "{case}");
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(band(&h), Band::Fixed(-1), "{case}");

        // Repeated cancellation in the same session history and deliberate
        // editing afterwards must work too; no old text can revive.
        assert_eq!(focus(&mut h, false), owner);
        pending(&mut h);
        let reopened_fields = reopen(&mut h, Some(owner), "second cancellation");
        h.run();
        let new_owner = focus(&mut h, false);
        assert_eq!(new_owner == owner, pointer_escape, "{case}");
        // The field was registered in the accepted reopen pass, not only
        // created by settling its layout.
        assert!(reopened_fields.contains(&new_owner), "{case}");
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.get_by_label("Band elevation").type_text("0");
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(band(&h), Band::Fixed(0));
        h.state_mut().session.save().unwrap();
        assert_eq!(snapshot(&h), before);
        assert_eq!(files(&directory), saved);
    }
}

#[test]
fn the_click_that_closes_layers_leaves_the_map_alone() {
    use egui::PointerButton::{Primary, Secondary};
    let root = tempfile::tempdir().unwrap();
    let mut editor = editor(root.path());
    let settings = crate::compare::Settings::new(REFERENCE);
    editor
        .canvas
        .comparisons
        .start(&editor.session, settings)
        .unwrap();
    let mut h = harness_for(editor);
    let button = |pos, button, pressed| egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let state = |h: &Harness<'_, Editor>| {
        let e = h.state();
        let selection = e.canvas.selecting.selection(ACTIVE);
        let palette = e.canvas.palette_open();
        (e.session.revision(), selection, palette)
    };
    // An empty cell for Floor, the hole in the ring for Fill, and a floor to select.
    for (tool, at) in [
        (Tool::Floor, (-2.5, 5.5)),
        (Tool::Fill, (6.5, 1.5)),
        (Tool::Select, (5.5, 0.5)),
    ] {
        h.state_mut().session.tool = tool;
        h.run();
        let at = world(&h, at.0, at.1);
        // In one update, and with the release in a later one.
        for (with, split) in [(Primary, false), (Primary, true), (Secondary, false)] {
            let click = [
                egui::Event::PointerMoved(at),
                button(at, with, true),
                button(at, with, false),
            ];
            let before = state(&h);
            h.get_by_label("Layers").click();
            h.run();
            assert!(h.query_by_label("Legend").is_some());
            if split {
                h.input_mut().events.extend(click[..2].to_vec());
                h.run();
                h.input_mut().events.extend(click[2..].to_vec());
            } else {
                h.input_mut().events.extend(click.to_vec());
            }
            h.run();
            assert!(h.query_by_label("Legend").is_none());
            assert_eq!(state(&h), before, "{tool:?} {with:?} split: {split}");
            assert!(h.state().session.stroke().is_none());
        }
        let before = state(&h);
        press(&mut h, at, at);
        assert_ne!(state(&h), before, "{tool:?}: the next click works");
    }
}

#[test]
fn a_drag_on_the_map_waits_until_layers_is_closed() {
    let root = tempfile::tempdir().unwrap();
    let mut editor = editor(root.path());
    let settings = crate::compare::Settings::new(REFERENCE);
    editor
        .canvas
        .comparisons
        .start(&editor.session, settings)
        .unwrap();
    let mut h = harness_for(editor);
    let (from, to) = (world(&h, -2.5, 5.5), world(&h, 1.5, 5.5));
    let revision = h.state().session.revision();
    h.get_by_label("Layers").click();
    h.run();
    press(&mut h, from, to);
    assert_eq!(h.state().session.revision(), revision);
    assert!(h.query_by_label("Legend").is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    press(&mut h, from, to);
    assert_ne!(h.state().session.revision(), revision);
}
