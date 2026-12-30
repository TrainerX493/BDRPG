//! Ordinary Floor paint replacement uses bounded exact elevations, preserving authored IDs.
#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::{
    Anchor, AnchorId, AnchorRef, LayoutEdit, LocatedAnchor, Surface, SurfaceId, SurfaceRef,
};
use bdrpg::project::{MapEditError, Project};
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use editor_model::{
    floor_paint_target, BrushShape, BrushSize, FloorPaintTarget, RejectionTarget, Session, Tool,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "editor-model-i124-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn open(&self, map: Dungeon) -> Session {
        let mut project = Project::default();
        project.add_map("Test".into(), map).unwrap();
        project.save(&self.0).unwrap();
        Session::open(&self.0, None).unwrap()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const A: NodeId = NodeId(10);
const B: NodeId = NodeId(11);
const D: NodeId = NodeId(12);
const REMOTE: NodeId = NodeId(13);
const STACKED: NodeId = NodeId(14);
const PORTAL: TransitionId = TransitionId(200);
const FLOOR_ANCHOR: AnchorId = AnchorId(300);
const INDEPENDENT_ANCHOR: AnchorId = AnchorId(301);
const INDEPENDENT_SURFACE: SurfaceId = SurfaceId(400);

fn elevation(ticks: i32) -> Elevation {
    Elevation::from_tenths(ticks).unwrap()
}

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: elevation(ticks),
    }
}

fn boundary(id: u64, kind: BoundaryKind) -> Boundary {
    Boundary {
        id: BoundaryId(id),
        kind,
    }
}

fn at(x: i32, z: i32) -> (f32, f32) {
    (x as f32 + 0.5, z as f32 + 0.5)
}

fn paint(editor: &mut Session, x: i32, z: i32, ticks: i32) -> Result<bool, MapEditError> {
    editor.tool = Tool::Floor;
    editor.elevation = elevation(ticks);
    editor.begin_stroke(at(x, z));
    editor.finish_stroke()
}

fn floors(map: &Dungeon) -> BTreeMap<NodeId, Cell> {
    map.floors().iter().map(|(&id, &cell)| (id, cell)).collect()
}

fn boundaries(map: &Dungeon) -> BTreeMap<Edge, Boundary> {
    map.boundaries()
        .iter()
        .map(|(&edge, &boundary)| (edge, boundary))
        .collect()
}

/// A at 0.20 has three sole sides and one shared side; the other same-column floor
/// at 1.10 is farther than 0.70 from the target 0.30.
fn fixture(target_boundary: Option<BoundaryKind>) -> Dungeon {
    let mut edits = vec![
        Edit::Paint(A, cell(0, 0, 20)),
        Edit::Paint(B, cell(1, 0, 20)),
        Edit::Paint(D, cell(0, -1, 30)),
        Edit::Paint(REMOTE, cell(8, -6, -30)),
        Edit::Paint(STACKED, cell(0, 0, 110)),
        Edit::SetBoundary(A, Side::West, boundary(100, BoundaryKind::Wall)),
        Edit::SetBoundary(A, Side::North, boundary(101, BoundaryKind::Door)),
        Edit::SetBoundary(A, Side::South, boundary(102, BoundaryKind::Wall)),
        Edit::Open(A, Side::South),
        Edit::SetBoundary(A, Side::East, boundary(103, BoundaryKind::Wall)),
        Edit::SetBoundary(REMOTE, Side::East, boundary(105, BoundaryKind::Wall)),
        Edit::SetExteriorWalls(true),
        Edit::SetStart(Some(A)),
        Edit::SetStartFacing(A, Side::East),
        Edit::AddTransition(Transition {
            id: PORTAL,
            from: REMOTE,
            to: A,
            kind: TransitionKind::Portal,
        }),
        Edit::Layout(LayoutEdit::AddSurface(
            INDEPENDENT_SURFACE,
            Surface {
                min: [40, -40],
                max: [44, -36],
                level: elevation(-50),
            },
        )),
        Edit::Layout(LayoutEdit::AddAnchor(
            FLOOR_ANCHOR,
            Anchor {
                owner: SurfaceRef::Floor(A),
                offset: [1, 3],
            },
        )),
        Edit::Layout(LayoutEdit::AddAnchor(
            INDEPENDENT_ANCHOR,
            Anchor {
                owner: SurfaceRef::Custom(INDEPENDENT_SURFACE),
                offset: [2, 3],
            },
        )),
    ];
    if let Some(kind) = target_boundary {
        edits.push(Edit::SetBoundary(D, Side::South, boundary(104, kind)));
    }
    Dungeon::default().edited(&edits).unwrap()
}

fn legacy_fixture(id: NodeId) -> Dungeon {
    fixture(None)
        .edited(&[Edit::SetSmoothUphill(id, true)])
        .unwrap()
}

fn expected_transferred_sides(shared_moves: bool) -> BTreeMap<Edge, Boundary> {
    let old = cell(0, 0, 20);
    let new = cell(0, 0, 30);
    BTreeMap::from([
        (new.edge(Side::West), boundary(100, BoundaryKind::Wall)),
        (new.edge(Side::North), boundary(101, BoundaryKind::Door)),
        (new.edge(Side::South), boundary(102, BoundaryKind::Opening)),
        (
            (if shared_moves { new } else { old }).edge(Side::East),
            boundary(103, BoundaryKind::Wall),
        ),
        (
            cell(8, -6, -30).edge(Side::East),
            boundary(105, BoundaryKind::Wall),
        ),
    ])
}

fn assert_stable_references(old: &Dungeon, new: &Dungeon, fresh_walls: u64) {
    assert_eq!(new.start(), Some(A));
    assert_eq!(new.start_facing(), Some(Side::East));
    assert_eq!(old.transitions(), new.transitions());
    assert_eq!(old.dimensions(), new.dimensions());
    assert_eq!(old.exterior_walls(), new.exterior_walls());
    assert_eq!(old.layout(), new.layout());
    assert_eq!(
        new.layout()
            .anchor(AnchorRef::Custom(FLOOR_ANCHOR), new.floors()),
        Some(LocatedAnchor {
            owner: SurfaceRef::Floor(A),
            position: [1, 3],
            level: elevation(30)
        }),
    );
    assert_eq!(
        new.layout()
            .anchor(AnchorRef::Custom(INDEPENDENT_ANCHOR), new.floors()),
        old.layout()
            .anchor(AnchorRef::Custom(INDEPENDENT_ANCHOR), old.floors()),
    );
    assert_eq!(
        new.next_boundary_id(),
        old.next_boundary_id()
            .map(|id| BoundaryId(id.0 + fresh_walls))
    );
    assert_eq!(new.next_transition_id(), old.next_transition_id());
}

#[test]
fn single_floor_paint_carries_sole_wall_door_clear_and_retains_shared_side() {
    let dir = TestDir::new();
    let mut editor = dir.open(legacy_fixture(A));
    let before = editor.map().dungeon().clone();
    // Hover and Paint share the exact read-only single-cell classification.
    for (ticks, expected) in [
        (20, Some(FloorPaintTarget::Exact)),
        (30, Some(FloorPaintTarget::Replace(A))),
        (50, Some(FloorPaintTarget::Ambiguous)),
        (-51, Some(FloorPaintTarget::New)),
        (121, None),
    ] {
        assert_eq!(floor_paint_target(&before, cell(0, 0, ticks)), expected);
    }
    let revision = editor.revision();
    assert!(paint(&mut editor, 0, 0, 30).unwrap());
    assert_eq!(editor.revision(), revision + 1);
    let map = editor.map().dungeon();
    let mut expected = floors(&before);
    expected.insert(A, cell(0, 0, 30));
    assert_eq!(floors(map), expected);
    assert_eq!(boundaries(map), expected_transferred_sides(false));
    assert_stable_references(&before, map, 0);
    assert!(map.smooth_uphill(A));
    assert_eq!(map.next_node_id(), before.next_node_id());
    let new_opening = cell(0, 0, 30).edge(Side::South);
    assert_eq!(map.boundaries()[&new_opening].kind, BoundaryKind::Opening);
    assert!(!map
        .boundaries()
        .contains_key(&cell(0, 0, 20).edge(Side::West)));
    let after = map.clone();
    assert!(editor.undo());
    assert_eq!(editor.revision(), revision);
    assert_eq!(editor.map().dungeon(), &before);
    assert!(editor.redo());
    assert_eq!(editor.map().dungeon(), &after);
}

#[test]
fn paint_gestures_carry_shared_side_once_and_finish_the_moved_floors() {
    for shape in [
        BrushShape::Freehand,
        BrushShape::Line,
        BrushShape::Rectangle,
    ] {
        // Both drag directions must transfer the same original shared boundary.
        for (start, end) in [(0, 2), (2, 0)] {
            let dir = TestDir::new();
            let mut editor = dir.open(legacy_fixture(B));
            let before = editor.map().dungeon().clone();
            let revision = editor.revision();
            editor.brush_shape = shape;
            editor.elevation = elevation(30);
            editor.set_smooth_paint_default(true);
            editor.begin_stroke(at(start, 0));
            editor.extend_stroke(at(end, 0));
            assert!(editor.finish_stroke().unwrap());
            let map = editor.map().dungeon();
            assert_eq!(editor.revision(), revision + 1);
            let fresh = before.next_node_id().unwrap();
            let mut expected = floors(&before);
            expected.extend([
                (A, cell(0, 0, 30)),
                (B, cell(1, 0, 30)),
                (fresh, cell(2, 0, 30)),
            ]);
            assert_eq!(floors(map), expected);
            let mut expected_sides = expected_transferred_sides(true);
            // B's two newly painted flanks and the fresh floor's three
            // exterior sides are saved once, in canonical edge order.
            let mut exposed = vec![
                cell(1, 0, 30).edge(Side::North),
                cell(1, 0, 30).edge(Side::South),
                cell(2, 0, 30).edge(Side::North),
                cell(2, 0, 30).edge(Side::East),
                cell(2, 0, 30).edge(Side::South),
            ];
            exposed.sort();
            for (offset, edge) in exposed.into_iter().enumerate() {
                expected_sides.insert(edge, boundary(106 + offset as u64, BoundaryKind::Wall));
            }
            assert_eq!(boundaries(map), expected_sides);
            assert_stable_references(&before, map, 5);
            assert!(!map.smooth_uphill(A));
            assert!(map.smooth_uphill(B));
            assert_eq!(map.finish(A, B), Some(bdrpg::dungeon::Finish::Ramp));
            assert_eq!(map.finish(B, fresh), Some(bdrpg::dungeon::Finish::Ramp));
            let after = map.clone();
            assert!(editor.undo());
            assert_eq!(editor.revision(), revision);
            assert_eq!(floors(editor.map().dungeon()), floors(&before));
            assert_eq!(boundaries(editor.map().dungeon()), boundaries(&before));
            // Undo retires the genuinely allocated fresh ID, as before.
            assert_eq!(editor.map().dungeon().next_node_id(), after.next_node_id());
            assert!(editor.redo());
            assert_eq!(editor.map().dungeon(), &after);
        }
    }
}

#[test]
fn signed_inclusive_range_stacks_outside_and_exact_occupancy_wins() {
    for (old, target, replaces) in [
        (20, 30, true),
        (0, -70, true),
        (0, 70, true),
        (0, 71, false),
        (0, -71, false),
        (-10, -80, true),
        (130, 120, false),
        (-130, -120, false),
    ] {
        let dir = TestDir::new();
        let mut edits = vec![
            Edit::Paint(A, cell(0, 0, old)),
            Edit::Paint(B, cell(2, 0, old)),
            Edit::SetExteriorWalls(true),
        ];
        for (index, (id, side)) in [A, B]
            .into_iter()
            .flat_map(|id| Side::ALL.into_iter().map(move |side| (id, side)))
            .enumerate()
        {
            edits.push(Edit::SetBoundary(
                id,
                side,
                boundary(index as u64 + 1, BoundaryKind::Wall),
            ));
        }
        let map = Dungeon::default().edited(&edits).unwrap();
        let mut editor = dir.open(map.clone());
        let fresh = map.next_node_id().unwrap();
        assert!(paint(&mut editor, 0, 0, target).unwrap());
        let after = editor.map().dungeon();
        assert_eq!(
            after.at(cell(0, 0, target)),
            Some(if replaces { A } else { fresh })
        );
        assert_eq!(
            after.at(cell(0, 0, old)),
            if replaces { None } else { Some(A) }
        );
        assert_eq!(after.floors()[&B], cell(2, 0, old));
        let old_edge = cell(0, 0, old).edge(Side::North);
        let new_edge = cell(0, 0, target).edge(Side::North);
        let prior_wall = map.boundaries()[&old_edge];
        let new_wall = after.boundaries()[&new_edge];
        assert_eq!(new_wall.kind, BoundaryKind::Wall);
        assert_eq!(new_wall.id == prior_wall.id, replaces);
        assert_eq!(
            after.boundaries().get(&old_edge).copied(),
            (!replaces).then_some(prior_wall)
        );
        assert_eq!(after.floors().len(), if replaces { 2 } else { 3 });
        assert_eq!(after.boundaries().len(), if replaces { 8 } else { 12 });
        for side in Side::ALL {
            let untouched = cell(2, 0, old).edge(side);
            assert_eq!(after.boundaries()[&untouched], map.boundaries()[&untouched]);
        }
        let exact = after.clone();
        let revision = editor.revision();
        assert!(!paint(&mut editor, 0, 0, target).unwrap());
        assert_eq!(editor.map().dungeon(), &exact);
        assert_eq!(editor.revision(), revision);
    }
}

#[test]
fn exact_height_occupancy_wins_even_with_other_eligible_floors() {
    let dir = TestDir::new();
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(A, cell(0, 0, 20)),
            Edit::Paint(B, cell(0, 0, 40)),
        ])
        .unwrap();
    let mut editor = dir.open(map.clone());
    assert!(!editor.would_change_at(at(0, 0), elevation(20)));
    assert!(!paint(&mut editor, 0, 0, 20).unwrap());
    assert_eq!(editor.map().dungeon(), &map);
    assert_eq!(editor.revision(), 0);
    assert!(!editor.can_undo());
    assert!(!editor.would_change_at(at(0, 0), elevation(30)));
    assert_eq!(
        paint(&mut editor, 0, 0, 30),
        Err(MapEditError::Edit(EditError::AmbiguousFloorReplacement(
            cell(0, 0, 30)
        )))
    );
    assert_eq!(editor.map().dungeon(), &map);
}

#[test]
fn ambiguous_or_conflicting_stroke_refuses_before_history_and_allocation_change() {
    for ambiguous in [true, false] {
        let dir = TestDir::new();
        let mut map = fixture((!ambiguous).then_some(BoundaryKind::Opening));
        if ambiguous {
            // Both nearby floors qualify, including the inclusive upper endpoint.
            map = map
                .edited(&[Edit::Paint(NodeId(15), cell(0, 0, 100))])
                .unwrap();
        }
        let mut editor = dir.open(map);
        assert!(paint(&mut editor, -4, 0, 30).unwrap());
        assert!(editor.undo());
        let before = editor.map().dungeon().clone();
        let revision = editor.revision();
        let was_unsaved = editor.unsaved();
        assert!(editor.can_redo());

        // The rest of a two-wide click could be painted, but the click as a whole is refused.
        editor.brush_size = BrushSize::Two;
        assert!(!editor.would_change_at(at(0, 0), elevation(30)));
        assert!(editor.would_change_at(at(4, 0), elevation(30)));
        editor.brush_size = BrushSize::One;

        // Cells earlier in the same stroke would allocate and move other floors.
        editor.elevation = elevation(30);
        editor.begin_stroke(at(2, 0));
        editor.extend_stroke(at(0, 0));
        let target = cell(0, 0, 30);
        let expected = if ambiguous {
            EditError::AmbiguousFloorReplacement(target)
        } else {
            EditError::EdgeOccupied(target.edge(Side::North))
        };
        assert_eq!(editor.finish_stroke(), Err(MapEditError::Edit(expected)));
        assert_eq!(
            editor.rejection().unwrap().error,
            MapEditError::Edit(expected)
        );
        if ambiguous {
            assert_eq!(
                editor.rejection().unwrap().target,
                RejectionTarget::Cell(target)
            );
        }
        assert_eq!(editor.revision(), revision);
        assert_eq!(editor.unsaved(), was_unsaved);
        // One floor alone is named, so the map can mark it.
        editor.begin_stroke(at(0, 0));
        assert_eq!(editor.finish_stroke(), Err(MapEditError::Edit(expected)));
        assert_eq!(
            editor.rejection().unwrap().target,
            if ambiguous {
                RejectionTarget::Cell(target)
            } else {
                RejectionTarget::Floor(A)
            }
        );
        assert_eq!(editor.map().dungeon(), &before);
        assert!(editor.can_redo());
        assert!(editor.redo());
        assert!(editor.map().dungeon().at(cell(-4, 0, 30)).is_some());
    }
}

#[test]
fn moving_door_keeps_its_id_instead_of_refusing_a_stationary_wall() {
    let dir = TestDir::new();
    let before = fixture(Some(BoundaryKind::Wall));
    let target = cell(0, 0, 30);
    // The raw grouped edit still refuses. Only the ordinary brush may resolve
    // the two boundary records at the destination.
    assert_eq!(
        before.edited(&[Edit::MoveFloorElevations(vec![A], target.level)]),
        Err(EditError::EdgeOccupied(target.edge(Side::North)))
    );
    let mut editor = dir.open(before.clone());
    assert_eq!(editor.refusal_at(at(0, 0), target.level), None);
    assert!(editor.would_change_at(at(0, 0), target.level));
    assert!(paint(&mut editor, 0, 0, 30).unwrap());
    assert_eq!(editor.revision(), 1);
    let map = editor.map().dungeon();
    let mut expected = floors(&before);
    expected.insert(A, target);
    assert_eq!(floors(map), expected);
    assert_eq!(boundaries(map), expected_transferred_sides(false));
    assert_stable_references(&before, map, 0);
    assert_eq!(map.next_node_id(), before.next_node_id());
    assert_eq!(
        map.boundaries()[&target.edge(Side::North)],
        boundary(101, BoundaryKind::Door)
    );
    assert!(!map.boundaries().values().any(|b| b.id == BoundaryId(104)));
    let after = map.clone();
    assert!(editor.undo());
    assert_eq!(editor.map().dungeon(), &before);
    assert!(!editor.can_undo());
    assert!(editor.redo());
    assert_eq!(editor.map().dungeon(), &after);
}

#[test]
fn a_line_pulled_back_off_an_ambiguous_column_paints() {
    let dir = TestDir::new();
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(A, cell(0, 0, 20)),
            Edit::Paint(B, cell(2, 0, 20)),
            Edit::Paint(D, cell(2, 0, 40)),
        ])
        .unwrap();
    let mut editor = dir.open(map);
    editor.elevation = elevation(30);
    let refused = Some(EditError::AmbiguousFloorReplacement(cell(2, 0, 30)));
    assert_eq!(editor.refusal_at(at(2, 0), elevation(30)), refused);
    assert_eq!(editor.refusal_at(at(1, 0), elevation(30)), None);
    for shape in [BrushShape::Rectangle, BrushShape::Line] {
        editor.brush_shape = shape;
        editor.begin_stroke(at(0, 0));
        assert_eq!(editor.stroke_refusal(), None);
        editor.extend_stroke(at(2, 0));
        assert_eq!(editor.stroke_refusal(), refused);
        editor.extend_stroke(at(1, 0));
        assert_eq!(editor.stroke_refusal(), None);
    }
    assert_eq!(editor.finish_stroke(), Ok(true));
    let map = editor.map().dungeon();
    assert_eq!(map.at(cell(0, 0, 30)), Some(A));
    assert!(map.at(cell(1, 0, 30)).is_some());
    assert_eq!(map.floors()[&B], cell(2, 0, 20));
    assert_eq!(map.floors()[&D], cell(2, 0, 40));
}

#[test]
fn different_source_levels_cannot_carry_two_boundary_ids_to_one_destination() {
    let dir = TestDir::new();
    let before = Dungeon::default()
        .edited(&[
            Edit::Paint(A, cell(0, 0, 10)),
            Edit::Paint(B, cell(1, 0, 20)),
            Edit::SetBoundary(A, Side::East, boundary(100, BoundaryKind::Door)),
            Edit::SetBoundary(B, Side::West, boundary(101, BoundaryKind::Opening)),
        ])
        .unwrap();
    let mut editor = dir.open(before.clone());
    editor.elevation = elevation(30);
    editor.begin_stroke(at(0, 0));
    editor.extend_stroke(at(1, 0));
    assert_eq!(
        editor.finish_stroke(),
        Err(MapEditError::Edit(EditError::EdgeOccupied(
            cell(0, 0, 30).edge(Side::East)
        )))
    );
    assert_eq!(editor.map().dungeon(), &before);
    assert_eq!(editor.revision(), 0);
    assert!(!editor.can_undo());
}

#[test]
fn grouped_kernel_move_checks_its_own_destinations() {
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(A, cell(0, 0, 0)),
            Edit::Paint(B, cell(1, 0, 30)),
            Edit::SetBoundary(A, Side::North, boundary(1, BoundaryKind::Wall)),
        ])
        .unwrap();
    assert_eq!(
        map.edited(&[Edit::MoveFloorElevations(vec![A, A], elevation(20))]),
        Err(EditError::DuplicateNode(A))
    );
    assert_eq!(
        map.edited(&[Edit::MoveFloorElevations(vec![A], elevation(0))]),
        Ok(map.clone())
    );

    // Ordinary explicit Move deliberately keeps its established semantics.
    let old_move = map.edited(&[Edit::Move(A, cell(0, 0, 10))]).unwrap();
    assert!(old_move.boundaries().is_empty());

    let stacked = map.edited(&[Edit::Paint(STACKED, cell(0, 0, 10))]).unwrap();
    assert_eq!(
        stacked.edited(&[Edit::MoveFloorElevations(vec![A, STACKED], elevation(20))]),
        Err(EditError::Occupied(cell(0, 0, 20)))
    );
    assert_eq!(
        stacked.edited(&[Edit::MoveFloorElevations(vec![A], elevation(10))]),
        Err(EditError::Occupied(cell(0, 0, 10)))
    );
    assert_eq!(map.at(cell(0, 0, 0)), Some(A));
    assert_eq!(map.boundaries().len(), 1);
}

#[test]
fn moved_ids_and_clear_gap_survive_save_and_reopen() {
    let dir = TestDir::new();
    let mut editor = dir.open(legacy_fixture(A));
    assert!(paint(&mut editor, 0, 0, 30).unwrap());
    let moved = editor.map().dungeon().clone();
    editor.save().unwrap();
    let mut reopened = Session::open(&dir.0, None).unwrap();
    assert_eq!(reopened.map().dungeon(), &moved);
    assert_eq!(
        boundaries(reopened.map().dungeon()),
        expected_transferred_sides(false)
    );
    // A second move of the reopened floor saves again under the same IDs.
    assert!(paint(&mut reopened, 0, 0, 35).unwrap());
    let saved = reopened.map().dungeon().clone();
    assert_eq!(saved.at(cell(0, 0, 35)), Some(A));
    reopened.save().unwrap();
    assert_eq!(Session::open(&dir.0, None).unwrap().map().dungeon(), &saved);
}

#[test]
fn paint_either_end_of_the_mixed_row_and_walk_both_ways() {
    use bdrpg::navigation::LinkId::Neighbor;
    let dir = TestDir::new();
    let mut editor = dir.open(Dungeon::default());
    for (x, ticks, ramp) in [(0, 0, false), (-1, 30, false), (1, 30, true)] {
        editor.set_smooth_paint_default(ramp);
        assert!(paint(&mut editor, x, 0, ticks).unwrap());
    }
    let middle = NodeId(1);
    let west = NodeId(2);
    let east = NodeId(3);
    let mixed = editor.compiled().clone();
    assert_eq!(mixed.ramps().len(), 1);
    assert_eq!(mixed.ramps().values().next().unwrap().to, east);
    let mut player = mixed.try_preview_at(west).unwrap();
    for to in [middle, east, middle, west] {
        let edge = Neighbor(player.current(), to);
        assert!(player.follow(edge));
    }
    assert_eq!(mixed.standing_center(middle), Some([1., 0.09375, 1.]));
    assert_eq!(
        mixed.walk_route(Neighbor(west, middle)).unwrap().points(),
        &[
            [-1., 0.75, 1.],
            [0.25, 0.75, 1.],
            [0.25, 0., 1.],
            [0.75, 0., 1.],
            [1., 0.09375, 1.]
        ]
    );
    assert_eq!(
        mixed.walk_route(Neighbor(middle, east)).unwrap().points(),
        &[[1., 0.09375, 1.], [2.75, 0.75, 1.], [3., 0.75, 1.]]
    );
    editor.save().unwrap();
    let reopened = Session::open(&dir.0, None).unwrap();
    assert_eq!(reopened.compiled(), &mixed);
    assert!(paint(&mut editor, -1, 0, 30).unwrap());
    assert_eq!(editor.compiled().ramps().len(), 2);
    assert!(!paint(&mut editor, -1, 0, 30).unwrap());
    assert!(editor.undo());
    assert_eq!(editor.compiled(), &mixed);
    assert!(editor.redo());
    assert_eq!(editor.compiled().ramps().len(), 2);
    editor.set_smooth_paint_default(false);
    assert!(paint(&mut editor, -1, 0, -10).unwrap());
    let map = editor.map().dungeon();
    assert_eq!(map.at(cell(-1, 0, -10)), Some(west));
    assert_eq!(map.finishes().count(), 2);
    assert_eq!(map.finish(west, middle), Some(bdrpg::dungeon::Finish::Step));
    assert_eq!(map.finish(east, middle), Some(bdrpg::dungeon::Finish::Ramp));
    assert!(paint(&mut editor, 0, 0, 0).unwrap());
    assert!(editor.compiled().ramps().is_empty());
}
