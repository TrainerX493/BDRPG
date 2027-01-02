use super::*;
use crate::diagnoses::fixture;
use crate::Keymap;
use bdrpg::dungeon::{BoundaryId, Edit, NodeId, TransitionId};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation, Side};
use egui::accesskit::{Role, Toggled};
use egui::{Pos2, Vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use egui_kittest::Harness;

pub(super) type App = Harness<'static, Editor>;

pub(super) fn app(root: &tempfile::TempDir, map: Dungeon, size: Vec2, scale: f32) -> App {
    let mut project = Project::default();
    project.add_map("Abbey".into(), map).unwrap();
    project.add_map("Empty".into(), Dungeon::default()).unwrap();
    project.save(root.path()).unwrap();
    let session = Session::open(root.path(), None).unwrap();
    let mut h = Harness::builder()
        .with_size(size / scale)
        .with_pixels_per_point(scale)
        .build_ui_state(
            |ui, editor| {
                crate::shortcuts::route(ui.ctx(), editor);
                super::super::show(ui, editor);
            },
            Editor::new(session, Keymap::for_capture(), None, None),
        );
    h.run();
    h
}

fn click(h: &mut App, pos: Pos2) {
    h.hover_at(pos);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run();
}

fn point(h: &App, x: f32, z: f32) -> Pos2 {
    let (frame, view) = h.state().canvas.drawn.unwrap();
    view.to_screen(frame, pos2(x, z))
}

fn assert_selected(h: &App, label: &str, target: Option<Target>) {
    let editor = h.state();
    assert!(editor.inventory.is_some() && editor.canvas.inspection.picking());
    assert_eq!(editor.canvas.inspection.current(&editor.session), target);
    assert_eq!(editor.canvas.diagnostics.selected().unwrap().label, label);
    let row = h.get_by_role_and_label(Role::Button, label);
    assert_eq!(row.accesskit_node().toggled(), Some(Toggled::True));
    assert!(row.rect().top() > h.get_by_role(Role::ComboBox).rect().bottom());
    let revision = h.get(By::new().role(Role::Label).value("Revision 0"));
    assert!(row.rect().bottom() < revision.rect().top());
}

#[test]
fn rows_reveal_the_inspector_and_shared_markers_cycle_without_stealing_brush_strokes() {
    let root = tempfile::tempdir().unwrap();
    for size in [vec2(1280., 720.), vec2(1366., 768.)] {
        for scale in [1., 1.5] {
            let mut h = app(&root, fixture(), size, scale);
            h.get_by_label("Start blocked by Tile Space #44");
            let blocked = "Blocked #21 to #22";
            h.get_by_label(blocked).click();
            h.run();
            assert_selected(&h, blocked, Some(Target::Tile(NodeId(21))));
            let reason = h.get_by_label("Blocked by Door #57 · (1, 1) to (1, 2), elev. 0");
            let panel = h.get_by_label("Diagnostics").rect();
            assert!(reason.rect().bottom() <= panel.top());
            let details = By::new()
                .role(Role::Label)
                .value("Cell (0, 1)\nElevation 0 · 0 m");
            assert!(h.query(details).is_some());
            assert!(h
                .state()
                .canvas
                .diagnostics
                .selected()
                .unwrap()
                .detail
                .contains("Door #57"));
            h.get_by_role_and_label(Role::Button, blocked)
                .click_secondary();
            h.run();
            h.get_by_label("Inspect Door #57").click();
            h.run();
            let edge = Cell::new(0, 1, 0).edge(Side::East);
            assert_selected(&h, blocked, Some(Target::Boundary(edge, BoundaryId(57))));
            let badge = point(&h, 3.73, 1.27);
            for (id, label) in [
                (61, "Blocked portal #61"),
                (62, "Blocked portal #62"),
                (61, "Blocked portal #61"),
            ] {
                click(&mut h, badge);
                assert_selected(&h, label, Some(Target::Link(TransitionId(id))));
            }
            let tile = point(&h, -2.5, 1.5);
            click(&mut h, tile);
            assert_selected(&h, "No room to stand · #11", Some(Target::Tile(NodeId(11))));
            assert!(!h.state().session.unsaved());
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
            h.run();
            click(&mut h, badge);
            assert_eq!(h.state().session.revision(), 1);
            assert!(h.state().session.map().dungeon().transitions().is_empty());
            assert!(h
                .state()
                .canvas
                .diagnostics
                .rows
                .iter()
                .all(|r| !r.label.contains("portal")));
            assert!(h.state_mut().session.undo());
            h.run();
            assert_eq!(h.state().canvas.diagnostics.rows.len(), 6);
        }
    }
}

fn toggle(h: &mut App, label: &str) {
    h.get_by_label("Overlays").click();
    h.run();
    h.get_by_role_and_label(Role::CheckBox, label).click();
    h.run();
    if h.query_by_role_and_label(Role::CheckBox, "Markers")
        .is_some()
    {
        h.key_press(egui::Key::Escape);
        h.run();
    }
}

fn drawn(h: &App) -> (usize, bool, bool) {
    let mut markers = 0;
    let mut generated = false;
    let mut authored = false;
    for shape in &h.output().shapes {
        match &shape.shape {
            egui::Shape::Circle(c) if c.fill == overlays::AMBER || c.fill == overlays::AUTHORED => {
                markers += 1
            }
            egui::Shape::LineSegment { stroke, .. } => {
                generated |= stroke.color == overlays::GENERATED;
                authored |= stroke.color == overlays::AUTHORED;
            }
            _ => {}
        }
    }
    (markers, generated, authored)
}

#[test]
fn map_tabs_replace_the_graph_even_with_both_sidebars_closed() {
    let root = tempfile::tempdir().unwrap();
    let mut h = app(&root, fixture(), vec2(1366., 768.), 1.5);
    toggle(&mut h, "Links");
    let blocked = "Blocked #21 to #22";
    let target = Some(Target::Tile(NodeId(21)));
    h.get_by_label(blocked).click();
    h.run();
    assert_selected(&h, blocked, target);
    assert_eq!(drawn(&h), (4, true, true));

    let editor = h.state_mut();
    editor.left_open = false;
    editor.right_open = false;
    editor.open_from_list(MapId(2));
    h.run();
    let editor = h.state();
    assert!(editor.session.compiled().links().is_empty());
    assert_eq!(drawn(&h), (0, false, false));
    let problems = &editor.canvas.diagnostics;
    assert!(problems.show_links && problems.selected().is_none());
    assert_eq!(problems.rows.len(), 1);
    assert_eq!(problems.rows[0].label, "Missing start");

    h.get_by_label("1 · Abbey").click();
    h.run();
    assert_eq!(drawn(&h), (4, true, true));
    h.state_mut().right_open = true;
    h.run();
    assert_selected(&h, blocked, target);
    assert!(!h.state().session.unsaved());
}

#[test]
fn map_tabs_keep_the_directed_problem_when_inspecting_its_destination() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = app(&root, fixture(), vec2(1366., 768.), scale);
        h.get_by_label("2  Empty").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        h.get_by_label("1 · Abbey").click();
        h.run();
        let forward = "Blocked #21 to #22";
        let target = Some(Target::Tile(NodeId(22)));
        h.get_by_label(forward).click_secondary();
        h.run();
        h.get_by_label("Inspect Tile Space #22").click();
        h.run();
        assert_selected(&h, forward, target);

        // This transient first row disappears on switching maps.
        h.state_mut().session.set_start(NodeId(999)).unwrap_err();
        h.run();
        h.get_by_label("2 · Empty").click();
        h.run();
        h.get_by_label("Missing start").click();
        h.run();
        assert_selected(&h, "Missing start", None);
        h.get_by_label("1 · Abbey").click();
        h.run();
        assert_selected(&h, forward, target);
        h.get_by_label("Map List").click();
        h.run();
        assert!(h.state().canvas.diagnostics.selected().is_none());
        h.get_by_label("Outliner").click();
        h.run();
        assert_selected(&h, forward, target);

        h.get_by_label("2 · Empty").click();
        h.run();
        assert_selected(&h, "Missing start", None);
        h.get_by_role(Role::ComboBox).click();
        h.run();
        h.get_by_label("Start").click();
        h.run();
        h.get_by_label("1 · Abbey").click();
        h.run();
        assert!(h.state().canvas.diagnostics.selected().is_none());
        h.get_by_role(Role::ComboBox).click();
        h.run();
        h.get_by_label("All kinds").click();
        h.run();
        assert_selected(&h, forward, target);
        assert!(!h.state().session.unsaved());

        let session = &mut h.state_mut().session;
        session.tool = editor_model::Tool::Clear;
        session.begin_stroke((0.99, 1.5));
        assert!(session.finish_stroke().unwrap());
        h.run();
        let editor = h.state();
        assert_eq!(editor.canvas.inspection.current(&editor.session), target);
        assert!(editor.canvas.diagnostics.selected().is_none());
        assert!(editor
            .canvas
            .diagnostics
            .rows
            .iter()
            .all(|r| !matches!(r.link, Some(LinkId::Neighbor(..)))));
    }
}

#[test]
fn map_tabs_restore_the_explicit_diagnostic_when_widening_a_filter() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = app(&root, fixture(), vec2(1366., 768.), scale);
        h.state_mut().open_from_list(MapId(2));
        h.run();
        h.get_by_label("1 · Abbey").click();
        h.run();
        let start = "Start blocked · #11";
        let floor = "No room to stand · #11";
        let target = Some(Target::Tile(NodeId(11)));
        h.get_by_role_and_label(Role::Button, start)
            .click_secondary();
        h.run();
        h.get_by_label("Inspect Tile Space #11").click();
        h.run();
        assert_selected(&h, start, target);
        for (filter, expected) in [("No room to stand", floor), ("All kinds", start)] {
            h.get_by_role(Role::ComboBox).click();
            h.run();
            h.get_by_label(filter).click();
            h.run();
            assert_selected(&h, expected, target);
        }
        h.get_by_label("2 · Empty").click();
        h.run();
        h.get_by_label("1 · Abbey").click();
        h.run();
        assert_selected(&h, start, target);
        assert!(!h.state().session.unsaved());
    }
}

#[test]
fn filters_and_independent_overlay_switches_change_the_drawing_not_the_map() {
    let root = tempfile::tempdir().unwrap();
    let mut h = app(&root, fixture(), vec2(1366., 768.), 1.5);
    assert_eq!(drawn(&h), (4, false, false));
    h.get_by_label("Start blocked · #11").click();
    h.run();
    h.get_by_role(Role::ComboBox).click();
    h.run();
    h.get_by_label("Blocked link").click();
    h.run();
    assert_eq!(h.state().canvas.diagnostics.visible.len(), 4);
    assert!(h.state().canvas.diagnostics.selected().is_none());
    assert_eq!(drawn(&h), (3, false, false));
    toggle(&mut h, "Links");
    assert_eq!(drawn(&h), (3, true, true));
    toggle(&mut h, "Blocked link");
    assert_eq!(drawn(&h), (0, true, true));
    let (frame, view) = h.state().canvas.drawn.unwrap();
    assert_eq!(
        h.state()
            .canvas
            .diagnostics
            .marker_at(frame, view, point(&h, 0.73, 1.27)),
        None
    );
    toggle(&mut h, "Blocked link");
    assert_eq!(drawn(&h), (3, true, true));
    toggle(&mut h, "Markers");
    assert_eq!(drawn(&h), (0, true, true));
    h.get_by_label("Blocked #22 to #21").click_secondary();
    h.run();
    h.get_by_label("Frame problem").click();
    h.run();
    assert_eq!(h.state().canvas.drawn.unwrap().1.center, vec2(1., 1.5));
    h.state_mut().session.elevation = Elevation::from_level(8);
    h.run();
    assert_eq!(drawn(&h), (0, false, false));
    assert!(!h.state().session.unsaved());
    assert_eq!(h.state().session.map().dungeon(), &fixture());
}

#[test]
fn a_rejection_refreshes_without_a_revision_and_a_missing_start_inspects_the_open_map() {
    let root = tempfile::tempdir().unwrap();
    let tile = NodeId(u64::MAX);
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(tile, Cell::new(0, 0, 0)),
            Edit::SetStart(Some(tile)),
        ])
        .unwrap();
    let mut h = app(&root, map, vec2(1280., 720.), 1.5);
    assert!(h.state().canvas.diagnostics.rows.is_empty());
    let at = point(&h, -1.5, 3.5);
    click(&mut h, at);
    assert_eq!(h.state().session.revision(), 0);
    h.get_by_label("Edit rejected").click();
    h.run();
    assert_selected(&h, "Edit rejected", None);
    assert!(h
        .state()
        .canvas
        .diagnostics
        .selected()
        .unwrap()
        .context
        .contains("Cell (-2, 3)"));
    h.get_by_label("Map List").click();
    h.run();
    assert!(h.state_mut().session.open_map(MapId(2)));
    h.run();
    h.get_by_role_and_label(Role::Button, "Inspect").click();
    h.run();
    let corner = h.state().canvas.drawn.unwrap().0.right_top() + vec2(-62., 18.);
    click(&mut h, corner);
    assert_selected(&h, "Missing start", None);
    let advice = &h.state().canvas.diagnostics.selected().unwrap().detail;
    assert!(advice.contains("Map #2"));
    assert!(h.query(By::new().role(Role::Label).value(advice)).is_some());
    assert!(h.state_mut().session.open_map(MapId(1)));
    h.run();
    assert!(h.state().canvas.diagnostics.rows.is_empty());
    assert!(h.state().canvas.diagnostics.selected().is_none());
    assert!(!h.state().session.unsaved());
}

#[test]
fn filtering_keeps_the_diagnosis_and_a_map_switch_never_reuses_its_row_number() {
    let root = tempfile::tempdir().unwrap();
    let mut h = app(&root, fixture(), vec2(1366., 768.), 1.5);
    let filter = |h: &mut App, label: &str| {
        h.get_by_role(Role::ComboBox).click();
        h.run();
        h.get_by_label(label).click();
        h.run();
    };

    let forward = "Blocked #21 to #22";
    h.get_by_label(forward).click_secondary();
    h.run();
    h.get_by_label("Inspect Tile Space #22").click();
    h.run();
    assert_selected(&h, forward, Some(Target::Tile(NodeId(22))));
    filter(&mut h, "Blocked link");
    assert_selected(&h, forward, Some(Target::Tile(NodeId(22))));

    filter(&mut h, "All kinds");
    assert!(h.state_mut().session.open_map(MapId(2)));
    h.run();
    h.get_by_label("Missing start").click();
    h.run();
    filter(&mut h, "Start");
    assert_selected(&h, "Missing start", None);

    assert!(h.state_mut().session.open_map(MapId(1)));
    h.run();
    assert!(h.state().canvas.diagnostics.selected().is_none());
}

/// Clear east, three mixed north destinations, a narrow blocked doorway
/// elsewhere, a wall (no ordinary link) and an authored portal.
pub(super) fn verdict_fixture() -> Dungeon {
    use bdrpg::dungeon::{Boundary, BoundaryKind, Transition, TransitionKind};
    use bdrpg::metrics::Dimensions;

    Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                body_height_mm: 500,
                eye_mm: 400,
                door_width_mm: 499,
                ..Dimensions::default()
            }),
            Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(2), Cell::new(0, -1, 4)),
            Edit::Paint(NodeId(100), Cell::new(0, -1, -4)),
            Edit::Paint(NodeId(101), Cell::new(0, -1, -3)),
            Edit::Paint(NodeId(50), Cell::new(1, 0, 0)),
            Edit::Paint(NodeId(200), Cell::new(3, 2, 0)),
            Edit::Paint(NodeId(201), Cell::new(4, 2, 0)),
            Edit::SetBoundary(
                NodeId(200),
                Side::East,
                Boundary {
                    id: BoundaryId(57),
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::Paint(NodeId(202), Cell::new(6, 2, 0)),
            Edit::Paint(NodeId(203), Cell::new(7, 2, 0)),
            Edit::SetBoundary(
                NodeId(202),
                Side::East,
                Boundary {
                    id: BoundaryId(58),
                    kind: BoundaryKind::Wall,
                },
            ),
            Edit::AddTransition(Transition {
                id: TransitionId(61),
                from: NodeId(50),
                to: NodeId(201),
                kind: TransitionKind::Portal,
            }),
            Edit::SetStart(Some(NodeId(1))),
        ])
        .unwrap()
}

fn link_strokes(h: &App) -> Vec<([Pos2; 2], egui::Stroke)> {
    h.output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::LineSegment { points, stroke }
                if [overlays::GENERATED, overlays::AMBER, overlays::AUTHORED]
                    .contains(&stroke.color) =>
            {
                Some((*points, *stroke))
            }
            _ => None,
        })
        .collect()
}

fn along(h: &App, [a, b]: [(f32, f32); 2]) -> Vec<egui::Stroke> {
    let a = point(h, a.0, a.1);
    let b = point(h, b.0, b.1);
    let d = b - a;
    let on = |p: Pos2| {
        let delta = p - a;
        let t = delta.dot(d) / d.length_sq();
        (-0.001..=1.001).contains(&t) && (delta - d * t).length() < 0.05
    };
    link_strokes(h)
        .into_iter()
        .filter_map(|(ends, stroke)| {
            (stroke.color != overlays::AUTHORED && ends.into_iter().all(on)).then_some(stroke)
        })
        .collect()
}

fn stack_badge(h: &App) -> bool {
    h.output().shapes.iter().any(|shape| {
        matches!(
            &shape.shape,
            egui::Shape::Text(text) if text.galley.job.text == "×3"
        )
    })
}

#[test]
fn physical_verdicts_switch_patterns_without_changing_ports_or_map() {
    let root = tempfile::tempdir().unwrap();
    let map = verdict_fixture();
    for size in [vec2(1280., 720.), vec2(1366., 768.)] {
        for scale in [1., 1.5] {
            let mut h = app(&root, map.clone(), size, scale);
            h.state_mut().canvas.set_view(View::new(vec2(3.5, 1.), 32.));
            h.run();
            let mixed = [(0.5, -0.5), (0.5, 0.5)];
            let clear = [(0.5, 0.5), (1.5, 0.5)];
            let blocked = [(3.5, 2.5), (4.5, 2.5)];
            let wall = [(6.5, 2.5), (7.5, 2.5)];
            assert!(!h.state().canvas.diagnostics.show_physical_verdicts);
            toggle(&mut h, "Markers");
            toggle(&mut h, "Links");
            let before = link_strokes(&h);
            let portal = |h: &App| {
                link_strokes(h)
                    .into_iter()
                    .filter(|(_, stroke)| stroke.color == overlays::AUTHORED)
                    .collect::<Vec<_>>()
            };
            let portal_before = portal(&h);
            assert!(!portal_before.is_empty());
            assert_eq!(
                along(&h, mixed),
                [egui::Stroke::new(1.3, overlays::GENERATED); 3]
            );
            assert_eq!(
                along(&h, clear),
                [egui::Stroke::new(1.3, overlays::GENERATED)]
            );
            assert_eq!(
                along(&h, blocked),
                [egui::Stroke::new(1.3, overlays::GENERATED)]
            );
            assert!(along(&h, wall).is_empty());

            let original = &h.state().session;
            let brush = original.tool;
            let layer = original.elevation;
            toggle(&mut h, "Physical verdicts");
            assert!(h.state().canvas.diagnostics.show_physical_verdicts);
            h.get_by_label("Overlays").click();
            h.run();
            let legend = "Solid: all clear\nDashed: all blocked\nDash-dot: mixed\nDotted: unknown";
            assert!(h.query(By::new().role(Role::Label).value(legend)).is_some());
            h.key_press(egui::Key::Escape);
            h.run();
            assert_eq!(
                along(&h, clear),
                [egui::Stroke::new(1.8, overlays::GENERATED)]
            );
            assert_eq!(
                along(&h, blocked),
                [egui::Stroke::new(1.8, overlays::AMBER); 4]
            );
            assert_eq!(
                along(&h, mixed),
                [
                    egui::Stroke::new(1.8, overlays::GENERATED),
                    egui::Stroke::new(1.8, overlays::AMBER),
                    egui::Stroke::new(1.8, overlays::GENERATED),
                    egui::Stroke::new(1.8, overlays::AMBER),
                ]
            );
            assert!(stack_badge(&h));
            assert!(along(&h, wall).is_empty());
            assert_eq!(portal(&h), portal_before);
            toggle(&mut h, "Physical verdicts");
            assert_eq!(link_strokes(&h), before);
            assert!(!stack_badge(&h));
            let e = h.state();
            assert_eq!(e.session.map().dungeon(), &map);
            assert_eq!(
                (e.session.tool, e.session.elevation, e.session.revision()),
                (brush, layer, 0)
            );
            assert!(!e.session.unsaved() && !e.session.can_undo() && !e.session.can_redo());

            // The coloured overlay never owns ordinary Map View clicks.
            toggle(&mut h, "Physical verdicts");
            h.get_by_role_and_label(Role::Button, "Pointer").click();
            h.run();
            let at = point(&h, 1.5, 0.5);
            click(&mut h, at);
            let e = h.state();
            assert_eq!(
                e.canvas.inspection.current(&e.session),
                Some(Target::Tile(NodeId(50)))
            );
            assert_eq!(e.session.revision(), 0);
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
            h.run();
            let at = point(&h, 1.5, 0.5);
            click(&mut h, at);
            let e = h.state();
            assert!(!e.session.map().dungeon().floors().contains_key(&NodeId(50)));
            assert_eq!(e.session.revision(), 1);
            assert!(e.session.can_undo());
            assert!(along(&h, clear).is_empty());
        }
    }
}

#[test]
fn physical_verdicts_refresh_after_level_edit_undo_and_project_replacement() {
    let root = tempfile::tempdir().unwrap();
    let mut h = app(&root, verdict_fixture(), vec2(1366., 768.), 1.);
    let initial_view = View::new(vec2(3.5, 1.), 32.);
    h.state_mut().canvas.set_view(initial_view);
    h.run();
    let mixed = [(0.5, -0.5), (0.5, 0.5)];
    let blocked = [(3.5, 2.5), (4.5, 2.5)];
    toggle(&mut h, "Markers");
    toggle(&mut h, "Links");
    toggle(&mut h, "Physical verdicts");
    assert!(stack_badge(&h));

    h.state_mut().session.elevation = Elevation::from_level(4);
    h.run();
    assert!(!stack_badge(&h));
    assert_eq!(
        along(&h, mixed),
        [egui::Stroke::new(1.8, overlays::GENERATED)]
    );
    assert!(along(&h, blocked).is_empty());
    h.state_mut().session.elevation = Elevation::from_level(0);
    h.run();
    assert!(stack_badge(&h));
    assert_eq!(
        along(&h, blocked),
        [egui::Stroke::new(1.8, overlays::AMBER); 4]
    );

    let s = &mut h.state_mut().session;
    s.tool = editor_model::Tool::Clear;
    s.begin_stroke((4., 2.5));
    assert!(s.finish_stroke().unwrap());
    h.run();
    assert_eq!(
        along(&h, blocked),
        [egui::Stroke::new(1.8, overlays::GENERATED)]
    );
    assert!(h.state_mut().session.undo());
    h.run();
    assert_eq!(
        along(&h, blocked),
        [egui::Stroke::new(1.8, overlays::AMBER); 4]
    );
    assert!(h.state_mut().session.redo());
    h.run();
    assert_eq!(
        along(&h, blocked),
        [egui::Stroke::new(1.8, overlays::GENERATED)]
    );

    h.state_mut().open_from_list(MapId(2));
    h.run();
    assert!(link_strokes(&h).is_empty());
    assert!(!stack_badge(&h));
    h.state_mut().open_from_list(MapId(1));
    h.state_mut().canvas.set_view(initial_view);
    h.run();
    assert!(stack_badge(&h));
    let replacement = tempfile::tempdir().unwrap();
    let mut project = Project::default();
    project.add_map("Other".into(), Dungeon::default()).unwrap();
    project.save(replacement.path()).unwrap();
    let session = Session::open(replacement.path(), None).unwrap();
    h.state_mut().replace_session(session);
    h.run();
    assert!(link_strokes(&h).is_empty());
    assert!(!h.state().canvas.diagnostics.show_physical_verdicts);
    assert!(!h.state().canvas.diagnostics.show_links);
    assert_eq!(h.state().session.revision(), 0);
}
