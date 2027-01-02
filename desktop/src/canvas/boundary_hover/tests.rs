use super::*;
use crate::canvas::{Canvas, MapMode, View};
use bdrpg::dungeon::{BoundaryId, Dungeon, Edit, Finish, NodeId};
use bdrpg::spatial::{Cell, Side};
use bevy_egui::egui::{self, pos2, vec2};
use editor_model::{CellRect, Filter, Levels, Selection};

fn cell(x: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z: 0,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

fn put(id: u64, kind: BoundaryKind, side: Side, floor: u64) -> Edit {
    Edit::SetBoundary(
        NodeId(floor),
        side,
        Boundary {
            id: BoundaryId(id),
            kind,
        },
    )
}

fn readout(s: &Session, point: (f32, f32), ticks: i32) -> Option<String> {
    let brush = Elevation::from_tenths(ticks).unwrap();
    let mut plan = Plan::default();
    plan.rebuild(s, brush, true);
    plan.hover_label(s, point, brush)
}

#[test]
fn wall_readout_uses_current_compiled_cap_and_both_faces_of_exact_identity() {
    let root = tempfile::tempdir().unwrap();
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), cell(0, 50)),
            Edit::Paint(NodeId(2), cell(1, 50)),
            Edit::Paint(NodeId(3), cell(0, 80)),
            put(1, BoundaryKind::Wall, Side::East, 1),
            Edit::Paint(NodeId(4), cell(10, -50)),
            Edit::Paint(NodeId(5), cell(11, -50)),
            put(2, BoundaryKind::Wall, Side::East, 4),
            Edit::Paint(NodeId(6), cell(20, 0)),
            Edit::Paint(NodeId(7), cell(21, 70)),
            put(3, BoundaryKind::Wall, Side::East, 6),
            Edit::Paint(NodeId(8), cell(30, 0)),
            Edit::Paint(NodeId(9), cell(31, 71)),
            put(4, BoundaryKind::Wall, Side::East, 8),
        ])
        .unwrap();
    let mut s = crate::authored_fixture::open(root.path(), &map);
    s.tool = Tool::Wall;
    for (x, side) in [(0.92, "East"), (1.08, "West")] {
        assert_eq!(readout(&s, (x, 0.5), 50).as_deref(), Some(format!(
            "Wall #1 · Base 0.5 · Height 0.3 (map 1.2) · Compiled top 0.8 capped · {side}: Ambiguous connection"
        ).as_str()));
    }
    assert_eq!(readout(&s, (10.92, 0.5), -50).as_deref(), Some(
        "Wall #2 · Base -0.5 · Height 1.2 (map 1.2) · Compiled top 0.7 · East: Level to #5 at -0.5"));
    assert_eq!(readout(&s, (11.08, 0.5), -50).as_deref(), Some(
        "Wall #2 · Base -0.5 · Height 1.2 (map 1.2) · Compiled top 0.7 · West: Level to #4 at -0.5"));
    assert_eq!(
        readout(&s, (20.92, 0.5), 0).as_deref(),
        Some(
            "Wall #3 · Base 0 · Height 1.2 (map 1.2) · Compiled top 1.2 · East: Step to #7 at 0.7"
        )
    );
    assert_eq!(readout(&s, (30.92, 0.5), 0).as_deref(), Some(
        "Wall #4 · Base 0 · Height 0.71 (map 1.2) · Compiled top 0.71 capped · East: No connection"));
    assert_eq!(s.map().dungeon(), &map);
}

#[test]
fn door_readout_distinguishes_lintel_absence_and_current_setting_from_compiled_geometry() {
    let root = tempfile::tempdir().unwrap();
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), cell(0, 0)),
            Edit::Paint(NodeId(2), cell(1, 30)),
            Edit::Paint(NodeId(3), cell(0, 100)),
            put(1, BoundaryKind::Door, Side::East, 1),
            Edit::Paint(NodeId(4), cell(10, 0)),
            Edit::Paint(NodeId(5), cell(11, 0)),
            Edit::Paint(NodeId(6), cell(10, 90)),
            put(2, BoundaryKind::Door, Side::East, 4),
        ])
        .unwrap();
    let mut s = crate::authored_fixture::open(root.path(), &map);
    s.tool = Tool::Door;
    assert_eq!(readout(&s, (0.92, 0.5), 0).as_deref(), Some(
        "Door #1 · Base 0 · Frame 1.0 (map 1.2) · Compiled top 1.0 capped · Opening setting 0.88 from highest joined floor (or base) · No lintel · East: Ambiguous connection"));
    assert_eq!(readout(&s, (10.92, 0.5), 0).as_deref(), Some(
        "Door #2 · Base 0 · Frame 0.9 (map 1.2) · Compiled top 0.9 capped · Opening setting 0.88 from highest joined floor (or base) · Lintel starts 0.88 · East: Level to #5 at 0"));
    assert_eq!(s.map().dungeon(), &map);
    assert_eq!(compiled_mm10(f64::NAN), None);
    assert_eq!(compiled_mm10(0.000_012_345), None);
    let scaled = Dimensions {
        elevation_mm: 137,
        ..Dimensions::default()
    };
    assert_eq!(units(scaled, 30_000), "3.0000 m");
    assert_eq!(units(scaled, -19 * 137), "-0.19");
    let metric_root = tempfile::tempdir().unwrap();
    let metric_map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(scaled),
            Edit::Paint(NodeId(1), cell(0, -19)),
            put(1, BoundaryKind::Wall, Side::North, 1),
        ])
        .unwrap();
    let mut metric = crate::authored_fixture::open(metric_root.path(), &metric_map);
    metric.tool = Tool::Wall;
    assert_eq!(readout(&metric, (0.5, 0.08), -19).as_deref(), Some(
        "Wall #1 · Base -0.19 · Height 3.0000 m (map 3.0000 m) · Compiled top 2.7397 m · North: No connection"));
    let mut altered = s.compiled().boundaries()[0].clone();
    altered.blocks[0].max[1] = f64::NAN;
    assert_eq!(compiled_heights(&altered, 0), None);
    assert_eq!(
        compiled_details(
            &s,
            altered.edge,
            Boundary {
                id: BoundaryId(999),
                ..altered.boundary
            }
        ),
        None
    );
    assert_eq!(
        compiled_details(&s, cell(40, 0).edge(Side::North), altered.boundary),
        None
    );
}

#[test]
fn visible_boundary_is_not_brush_target_and_exact_connection_does_not_guess() {
    let root = tempfile::tempdir().unwrap();
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), cell(0, 14)),
            Edit::Paint(NodeId(2), cell(1, 44)),
            put(1, BoundaryKind::Wall, Side::East, 1),
            Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
            Edit::Paint(NodeId(3), cell(10, 14)),
            Edit::Paint(NodeId(4), cell(11, 44)),
            put(2, BoundaryKind::Opening, Side::East, 3),
            Edit::SetFinish(NodeId(3), NodeId(4), Finish::Ramp),
            Edit::Paint(NodeId(5), cell(20, 4)),
            Edit::Paint(NodeId(6), cell(20, 14)),
            put(3, BoundaryKind::Wall, Side::North, 5),
            put(4, BoundaryKind::Door, Side::North, 6),
        ])
        .unwrap();
    let mut s = crate::authored_fixture::open(root.path(), &map);
    s.tool = Tool::Wall;
    let actual = readout(&s, (0.92, 0.5), 14).unwrap();
    assert!(actual.starts_with("Wall #1 · Base 0.14 · Height 1.2 (map 1.2)"));
    assert!(
        actual.ends_with("East: Ramp inactive to #2 at 0.44"),
        "{actual}"
    );
    let visible = readout(&s, (0.92, 0.5), 5).unwrap();
    assert!(visible.starts_with("Visible Wall #1 · Base 0.14"));
    assert!(visible.contains("No boundary at brush 0.05"));
    // Hovering from the other column uses the same exact original endpoint,
    // not the nearby floor at a different elevation.
    assert_eq!(readout(&s, (1.08, 0.5), 14), Some(actual));
    s.tool = Tool::Door;
    assert_eq!(
        readout(&s, (10.92, 0.5), 14).as_deref(),
        Some("Opening #2 · Base 0.14 · No solid · Brush Door · East: Ramp to #4 at 0.44")
    );
    assert!(readout(&s, (20.5, 0.08), 4)
        .unwrap()
        .starts_with("Wall #3 · Base 0.04"));
    assert!(readout(&s, (20.5, 0.08), 14)
        .unwrap()
        .starts_with("Door #4 · Base 0.14"));
    assert!(readout(&s, (20.5, 0.08), 9)
        .unwrap()
        .starts_with("Visible Wall #3 · Base 0.04"));
    assert_eq!(readout(&s, (0.5, 0.08), 14), None);
    assert_eq!(readout(&s, (f32::NAN, 0.5), 14), None);
    assert_eq!(readout(&s, (f32::MAX, 0.5), 14), None);
    s.tool = Tool::Clear;
    assert_eq!(
        readout(&s, (0.92, 0.5), 5).as_deref(),
        Some("Wall #1 at 0.14 · Brush 0.05")
    );
}

#[test]
fn routed_boundary_readout_keeps_brush_caption_history_and_current_map() {
    use egui::Event;
    let root = tempfile::tempdir().unwrap();
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), cell(0, 0)),
            put(1, BoundaryKind::Wall, Side::North, 1),
        ])
        .unwrap();
    let mut s = crate::authored_fixture::open(root.path(), &map);
    let original = s.map_id();
    let empty = s.add_map("Empty").unwrap();
    assert!(s.open_map(original));
    for x in [20.5, 22.5] {
        s.begin_stroke((x, 0.5));
        assert!(s.finish_stroke().unwrap());
    }
    assert!(s.undo());
    s.save().unwrap();
    let saved = std::fs::read(root.path().join("project.json")).unwrap();
    let before = s.map().dungeon().clone();
    let revision = s.revision();
    let depth = s.map().retained_undo_depth();
    let selection = Selection {
        area: CellRect::spanning((0, 0), (0, 0)),
        levels: Levels::Active,
        filter: Filter {
            floors: true,
            boundaries: false,
        },
    };
    assert!(s.copy(&selection));
    assert!(s.rotate_clipboard());
    let clipboard = s.clipboard().unwrap().clone();
    let orientation = s.orientation();
    s.tool = Tool::Wall;
    let mut canvas = Canvas::new(Some(View::new(vec2(0.5, 0.5), 36.)));
    assert!(canvas.selecting.choose(&s, selection));
    let ctx = egui::Context::default();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(600., 280.));
    let keys = crate::shortcuts::Keymap::for_capture();
    let draw = |canvas: &mut Canvas, s: &mut Session, events| {
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                canvas.show(ui, s, &mut None, &keys, false, None);
            },
        )
    };
    draw(&mut canvas, &mut s, vec![]).drop_without_applying_deltas();
    let (frame, view) = canvas.drawn.unwrap();
    let at = view.to_screen(frame, pos2(0.5, 0.08));
    let expected =
        "Wall #1 · Base 0 · Height 1.2 (map 1.2) · Compiled top 1.2 · North: No connection";
    let hint_count = |out: &egui::FullOutput| {
        out.shapes.iter().filter(|shape| {
        matches!(&shape.shape,egui::Shape::Text(text) if text.galley.text().contains("Wall #1 · Base"))
    }).count()
    };
    let out = draw(&mut canvas, &mut s, vec![Event::PointerMoved(at)]);
    let (text, clip) = out
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(t) if t.galley.text() == expected => Some((t, shape.clip_rect)),
            _ => None,
        })
        .expect("actual clipped boundary hint");
    let bounds = Rect::from_min_size(text.pos, text.galley.size()).expand(4.);
    let target =
        super::super::floor_hover::finish_hover_target(frame, view, (0.5, 0.08), s.elevation, &[]);
    assert!(clip.contains_rect(bounds) && !bounds.intersects(target));
    let caption = out
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(t) if t.galley.text() == "1 × 1 · 1 floor · 0 sides" => {
                Some(Rect::from_min_size(t.pos, t.galley.size()).expand(4.))
            }
            _ => None,
        })
        .expect("existing selection caption");
    assert!(!caption.intersects(bounds));
    out.drop_without_applying_deltas();
    let gone = draw(&mut canvas, &mut s, vec![Event::PointerGone]);
    assert_eq!(hint_count(&gone), 0);
    gone.drop_without_applying_deltas();
    s.tool = Tool::Clear;
    let a = draw(&mut canvas, &mut s, vec![Event::PointerMoved(at)]);
    assert_eq!(hint_count(&a), 0);
    a.drop_without_applying_deltas();
    s.tool = Tool::Wall;
    for mode in [MapMode::Pointer, MapMode::Move] {
        canvas.change_mode(&mut s, mode);
        let blocked = draw(&mut canvas, &mut s, vec![Event::PointerMoved(at)]);
        assert_eq!(hint_count(&blocked), 0);
        blocked.drop_without_applying_deltas();
    }
    canvas.change_mode(&mut s, MapMode::Pencil);
    let restored = draw(&mut canvas, &mut s, vec![Event::PointerMoved(at)]);
    assert_eq!(hint_count(&restored), 1);
    restored.drop_without_applying_deltas();
    assert!(s.open_map(empty));
    let b = draw(&mut canvas, &mut s, vec![Event::PointerMoved(at)]);
    assert_eq!(hint_count(&b), 0);
    b.drop_without_applying_deltas();
    assert!(s.open_map(original));
    draw(&mut canvas, &mut s, vec![Event::PointerGone]).drop_without_applying_deltas();
    assert_eq!(s.map().dungeon(), &before);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.map().retained_undo_depth(), depth);
    assert!(s.can_undo() && s.can_redo() && !s.unsaved());
    assert_eq!(s.clipboard(), Some(&clipboard));
    assert_eq!(s.orientation(), orientation);
    assert_eq!(s.tool, Tool::Wall);
    assert!(s.stroke().is_none());
    s.save().unwrap();
    assert_eq!(
        std::fs::read(root.path().join("project.json")).unwrap(),
        saved
    );
    let small = Rect::from_min_size(Pos2::ZERO, vec2(70., 40.));
    assert!(!clear_boundary_label(
        small,
        small,
        pos2(4., 4.),
        vec2(10., 10.),
        &[]
    ));
}
