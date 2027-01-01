#![cfg(not(target_family = "wasm"))]

#[path = "../../../tests/common/mod.rs"]
mod common;
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Finish, NodeId};
use bdrpg::project::{MapId, Project};
use bdrpg::spatial::{Cell, Elevation, Side};
use common::TestDir;
use editor_model::{BrushShape, BrushSize, CellRect, Filter, Levels, Selection, Session, Tool};

const CENTER: NodeId = NodeId(10);
const WEST: NodeId = NodeId(20);
const EAST: NodeId = NodeId(30);

fn row() -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(CENTER, Cell::new(0, 0, 0)),
            Edit::Paint(WEST, Cell::new(-1, 0, 3)),
            Edit::Paint(EAST, Cell::new(1, 0, 3)),
            Edit::SetFinish(CENTER, WEST, Finish::Step),
            Edit::SetStart(Some(CENTER)),
        ])
        .unwrap()
}

fn open(dir: &TestDir, map: Dungeon) -> (Session, MapId) {
    let mut project = Project::default();
    project.add_map("First".into(), map.clone()).unwrap();
    let other = project.add_map("Second".into(), map).unwrap();
    project.save(&dir.0).unwrap();
    (Session::open(&dir.0, None).unwrap(), other)
}

#[test]
fn one_connection_changes_only_one_stored_finish_and_survives_history_and_save() {
    let dir = TestDir::new();
    let (mut session, other) = open(&dir, row());
    session.tool = Tool::Door;
    session.brush_shape = BrushShape::Line;
    session.brush_size = BrushSize::Two;
    session.elevation = Elevation::from_tenths(-6).unwrap();
    session.set_smooth_paint_default(true);
    session.set_finish_only(true);
    assert!(session.copy(&Selection {
        area: CellRect::spanning((-1, 0), (1, 0)),
        levels: Levels::Range(Elevation::from_level(0), Elevation::from_level(3)),
        filter: Filter {
            floors: true,
            boundaries: true,
        },
    }));
    let copy = session.clipboard().unwrap().clone();
    let initial = session.map().dungeon().records();
    let mut expected = initial.clone();
    expected.finishes.push((CENTER, EAST, Finish::Ramp));
    expected.finishes.sort_by_key(|f| (f.0, f.1));
    let target = session
        .connection_finish_target(CENTER, Side::East)
        .unwrap();
    assert_eq!(target.to(), EAST);
    assert_eq!(target.stored(), None);
    assert!(session.set_connection_finish(target, Finish::Ramp).unwrap());
    assert_eq!(session.map().dungeon().records(), expected);
    assert_eq!(session.revision(), 1);
    assert!(session.unsaved());
    assert_eq!(session.tool, Tool::Door);
    assert_eq!(session.brush_shape, BrushShape::Line);
    assert_eq!(session.brush_size, BrushSize::Two);
    assert_eq!(session.elevation.tenths(), -6);
    assert!(session.smooth_paint_default());
    assert!(session.finish_only());
    assert_eq!(session.clipboard(), Some(&copy));
    assert_eq!(
        session.project().maps()[&other].dungeon().records(),
        initial
    );
    assert!(!session.set_connection_finish(target, Finish::Step).unwrap());
    let fresh = session.connection_finish_target(EAST, Side::West).unwrap();
    assert!(!session.set_connection_finish(fresh, Finish::Ramp).unwrap());
    assert_eq!(session.revision(), 1);
    assert!(session.undo());
    assert_eq!(session.map().dungeon().records(), initial);
    assert!(!session.unsaved());
    assert!(!session.can_undo());
    assert!(session.redo());
    assert_eq!(session.map().dungeon().records(), expected);
    assert!(!session.can_redo());
    session.save().unwrap();
    assert!(!session.unsaved());
    let reopened = Session::open(&dir.0, None).unwrap();
    assert_eq!(reopened.map().dungeon().records(), expected);
}

#[test]
fn reverse_face_changes_ramp_back_to_step_and_group_still_sets_all_uphill_pairs() {
    let dir = TestDir::new();
    let (mut session, _) = open(&dir, row());
    assert!(session
        .connection_finish_target(CENTER, Side::North)
        .is_none());
    assert!(session
        .connection_finish_target(NodeId(999), Side::West)
        .is_none());
    let east = session
        .connection_finish_target(CENTER, Side::East)
        .unwrap();
    assert!(session.set_connection_finish(east, Finish::Ramp).unwrap());
    let ramp = session.map().dungeon().records();
    let link = bdrpg::navigation::LinkId::Neighbor(CENTER, EAST);
    let ramp_route = session.compiled().walk_route(link).unwrap();
    assert!(session.compiled().ramps().contains_key(&(CENTER, EAST)));
    let east = session.connection_finish_target(EAST, Side::West).unwrap();
    assert_eq!(east.to(), CENTER);
    assert!(session.set_connection_finish(east, Finish::Step).unwrap());
    let mut step = ramp.clone();
    step.finishes
        .iter_mut()
        .find(|f| (f.0, f.1) == (CENTER, EAST))
        .unwrap()
        .2 = Finish::Step;
    assert_eq!(session.map().dungeon().records(), step);
    assert!(!session.compiled().ramps().contains_key(&(CENTER, EAST)));
    assert_ne!(session.compiled().walk_route(link).unwrap(), ramp_route);
    assert_eq!(session.revision(), 2);
    assert!(session.undo());
    assert_eq!(session.map().dungeon().records(), ramp);
    assert_eq!(session.revision(), 1);
    assert!(session.redo());
    assert_eq!(session.map().dungeon().records(), step);
    assert_eq!(session.revision(), 2);
    let east = session.connection_finish_target(EAST, Side::West).unwrap();
    assert!(!session.set_connection_finish(east, Finish::Step).unwrap());
    assert_eq!(session.revision(), 2);
    assert!(session.set_smooth_uphill(CENTER, true).unwrap());
    let mut all_ramps = step.clone();
    all_ramps
        .finishes
        .iter_mut()
        .for_each(|f| f.2 = Finish::Ramp);
    assert_eq!(session.map().dungeon().records(), all_ramps);
    assert_eq!(session.revision(), 3);
    assert!(session.undo());
    assert_eq!(session.map().dungeon().records(), step);
    assert!(session.undo());
    assert_eq!(session.map().dungeon().records(), ramp);
    assert!(session.undo());
    assert_eq!(session.map().dungeon(), &row());
    assert!(!session.can_undo());
}

#[test]
fn exact_target_cannot_be_reused_after_map_revision_or_session_changes() {
    let dir = TestDir::new();
    let (mut session, other) = open(&dir, row());
    let initial = session.map().dungeon().records();
    let target = session
        .connection_finish_target(CENTER, Side::East)
        .unwrap();
    assert!(session.open_map(other));
    assert!(!session.set_connection_finish(target, Finish::Ramp).unwrap());
    assert!(session.open_map(MapId(1)));
    assert_eq!(session.revision(), 0);
    assert!(!session.set_connection_finish(target, Finish::Ramp).unwrap());
    let target = session
        .connection_finish_target(CENTER, Side::East)
        .unwrap();
    let west = session
        .connection_finish_target(CENTER, Side::West)
        .unwrap();
    assert!(session.set_connection_finish(west, Finish::Ramp).unwrap());
    assert!(!session.set_connection_finish(target, Finish::Ramp).unwrap());
    assert!(session.undo());
    assert_eq!(session.revision(), 0);
    assert!(session.can_redo());
    assert!(!session.set_connection_finish(target, Finish::Ramp).unwrap());
    let target = session
        .connection_finish_target(CENTER, Side::East)
        .unwrap();
    let mut reopened = Session::open(&dir.0, None).unwrap();
    assert_eq!(reopened.revision(), session.revision());
    assert!(!reopened
        .set_connection_finish(target, Finish::Ramp)
        .unwrap());
    assert_eq!(reopened.map().dungeon().records(), initial);
    assert!(!reopened.unsaved());
    assert!(!reopened.can_undo());
    assert!(session.can_redo());
}

#[test]
fn refusal_preserves_held_stroke_and_requires_the_editable_selected_endpoint() {
    let dir = TestDir::new();
    let (mut session, _) = open(&dir, row());
    let target = session
        .connection_finish_target(CENTER, Side::East)
        .unwrap();
    let before = session.map().dungeon().records();
    session.begin_stroke((5.5, 5.5));
    assert!(session.stroke().is_some());
    assert!(!session.set_connection_finish(target, Finish::Ramp).unwrap());
    assert!(session.stroke().is_some());
    session.cancel_stroke();
    session.elevation = Elevation::from_tenths(121).unwrap();
    assert!(session
        .connection_finish_target(CENTER, Side::East)
        .is_none());
    assert!(!session.set_connection_finish(target, Finish::Ramp).unwrap());
    assert_eq!(session.map().dungeon().records(), before);
    assert!(!session.unsaved());
    assert!(!session.can_undo());

    let dir = TestDir::new();
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(CENTER, Cell::new(0, 0, 12)),
            Edit::Paint(EAST, Cell::new(1, 0, 13)),
        ])
        .unwrap();
    let (mut session, _) = open(&dir, map);
    assert!(session.connection_finish_target(EAST, Side::West).is_none());
    let pair = session
        .connection_finish_target(CENTER, Side::East)
        .unwrap();
    assert!(session.set_connection_finish(pair, Finish::Ramp).unwrap());
    assert_eq!(
        session.map().dungeon().finish(CENTER, EAST),
        Some(Finish::Ramp)
    );
}

#[test]
fn exact_mutual_rise_rule_refuses_stacks_and_flat_pairs_but_retains_wall_blocked_intent() {
    for (ticks, stack, eligible) in [
        (0, None, false),
        (70, None, true),
        (71, None, false),
        (30, Some(0), false),
        (30, Some(1), false),
    ] {
        let dir = TestDir::new();
        let mut edits = vec![
            Edit::Paint(CENTER, Cell::new(0, 0, 0)),
            Edit::Paint(
                EAST,
                Cell {
                    x: 1,
                    z: 0,
                    level: Elevation::from_tenths(ticks).unwrap(),
                },
            ),
            Edit::SetBoundary(
                CENTER,
                Side::East,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Wall,
                },
            ),
        ];
        if let Some(x) = stack {
            edits.push(Edit::Paint(WEST, Cell::new(x, 0, 1)));
        }
        let (mut session, _) = open(&dir, Dungeon::default().edited(&edits).unwrap());
        let pair = session.connection_finish_target(CENTER, Side::East);
        assert_eq!(pair.is_some(), eligible, "{ticks} stack={stack:?}");
        assert_eq!(
            session.connection_finish_target(EAST, Side::West).is_some(),
            eligible
        );
        if let Some(pair) = pair {
            let walls = session.map().dungeon().records().boundaries;
            assert!(session.set_connection_finish(pair, Finish::Ramp).unwrap());
            assert_eq!(session.map().dungeon().records().boundaries, walls);
            assert_eq!(
                session.map().dungeon().finish(CENTER, EAST),
                Some(Finish::Ramp)
            );
            assert!(session.compiled().ramps().is_empty());
            assert!(session.compiled().links().is_empty());
        } else {
            assert!(!session.unsaved());
        }
    }
}
