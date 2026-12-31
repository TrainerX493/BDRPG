#![cfg(not(target_family = "wasm"))]

//! #167 ordinary authoring, through the actual Session and project round trip.

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, Finish, NodeId,
};
use bdrpg::project::{MapEditError, Project};
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use editor_model::{
    BrushShape, BrushSize, CellRect, Filter, Levels, Point, Selection, Session, Tool,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "editor-model-i167-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn level(ticks: i32) -> Elevation {
    Elevation::from_tenths(ticks).unwrap()
}

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: level(ticks),
    }
}

fn at(x: i32, z: i32) -> Point {
    (x as f32 + 0.5, z as f32 + 0.5)
}

fn boundary(id: u64, kind: BoundaryKind) -> Boundary {
    Boundary {
        id: BoundaryId(id),
        kind,
    }
}

fn side(node: u64, face: Side, id: u64, kind: BoundaryKind) -> Edit {
    Edit::SetBoundary(NodeId(node), face, boundary(id, kind))
}

fn session(dir: &TestDir, auto: bool, cells: &[Cell], more: &[Edit]) -> Session {
    let mut edits: Vec<_> = (1..)
        .zip(cells)
        .map(|(id, &cell)| Edit::Paint(NodeId(id), cell))
        .collect();
    edits.extend_from_slice(more);
    edits.push(Edit::SetExteriorWalls(auto));
    let mut project = Project::default();
    project
        .add_map("Test".into(), Dungeon::default().edited(&edits).unwrap())
        .unwrap();
    project.save(&dir.0).unwrap();
    Session::open(&dir.0, None).unwrap()
}

fn dungeon(s: &Session) -> &Dungeon {
    s.map().dungeon()
}

fn boundaries(s: &Session) -> BTreeMap<Edge, Boundary> {
    dungeon(s)
        .boundaries()
        .iter()
        .map(|(&edge, &boundary)| (edge, boundary))
        .collect()
}

fn floors(s: &Session) -> BTreeMap<NodeId, Cell> {
    dungeon(s)
        .floors()
        .iter()
        .map(|(&id, &cell)| (id, cell))
        .collect()
}

fn click(s: &mut Session, tool: Tool, at: Point) -> bool {
    s.tool = tool;
    s.begin_stroke(at);
    s.finish_stroke().unwrap()
}

fn stroke(s: &mut Session, tool: Tool, shape: BrushShape, a: Point, b: Point) -> bool {
    s.tool = tool;
    s.brush_shape = shape;
    s.begin_stroke(a);
    s.extend_stroke(b);
    s.finish_stroke().unwrap()
}

fn expected_perimeter(cells: &[Cell]) -> BTreeSet<Edge> {
    let cells: BTreeSet<_> = cells.iter().copied().collect();
    cells
        .iter()
        .copied()
        .flat_map(|cell| {
            let cells = &cells;
            Side::ALL
                .into_iter()
                .filter(move |&side| {
                    cell.neighbor(side)
                        .is_none_or(|other| !cells.contains(&other))
                })
                .map(move |side| cell.edge(side))
        })
        .collect()
}

#[cfg(target_os = "linux")]
#[test]
fn toggle_is_not_retroactive_and_authored_walls_and_deliberate_gaps_round_trip() {
    let dir = TestDir::new();
    let old = cell(0, 0, 0);
    let mut s = session(
        &dir,
        false,
        &[old],
        &[
            side(1, Side::North, 7, BoundaryKind::Wall),
            side(1, Side::West, 8, BoundaryKind::Door),
            side(1, Side::South, 9, BoundaryKind::Opening),
        ],
    );
    let old_sides = boundaries(&s);
    assert!(s.set_exterior_walls(true).unwrap());
    assert_eq!(boundaries(&s), old_sides);
    assert!(s.undo());
    assert!(!dungeon(&s).exterior_walls());
    assert_eq!(boundaries(&s), old_sides);
    assert!(s.redo());
    assert!(dungeon(&s).exterior_walls());
    assert_eq!(boundaries(&s), old_sides);

    let revision = s.revision();
    assert!(!click(&mut s, Tool::Floor, at(0, 0)));
    assert_eq!(s.revision(), revision);
    assert_eq!(boundaries(&s), old_sides);
    assert!(click(&mut s, Tool::Floor, at(10, 0)));
    let mut expected = old_sides;
    for (edge, id) in expected_perimeter(&[cell(10, 0, 0)]).into_iter().zip(10..) {
        expected.insert(edge, boundary(id, BoundaryKind::Wall));
    }
    assert_eq!(boundaries(&s), expected);
    assert!(s.set_exterior_walls(false).unwrap());
    assert_eq!(boundaries(&s), expected);
    assert!(click(&mut s, Tool::Floor, at(20, 0)));
    assert_eq!(boundaries(&s), expected);

    s.save().unwrap();
    let opened = Session::open(&dir.0, None).unwrap();
    assert_eq!(boundaries(&opened), expected);
    assert_eq!(floors(&opened), floors(&s));
    assert!(!dungeon(&opened).exterior_walls());
    assert_eq!(
        dungeon(&opened).boundaries().get(&old.edge(Side::South)),
        Some(&boundary(9, BoundaryKind::Opening))
    );
    assert!(!dungeon(&opened)
        .boundaries()
        .contains_key(&old.edge(Side::East)));
}

#[test]
fn whole_brush_uses_one_perimeter_and_one_undo() {
    let dir = TestDir::new();
    let mut s = session(&dir, true, &[], &[]);
    assert!(stroke(
        &mut s,
        Tool::Floor,
        BrushShape::Rectangle,
        at(0, 0),
        at(1, 1)
    ));
    assert_eq!(dungeon(&s).floors().len(), 4);
    let expected =
        expected_perimeter(&[cell(0, 0, 0), cell(1, 0, 0), cell(0, 1, 0), cell(1, 1, 0)]);
    assert_eq!(expected.len(), 8);
    assert_eq!(
        boundaries(&s),
        expected
            .into_iter()
            .zip(1..)
            .map(|(edge, id)| (edge, boundary(id, BoundaryKind::Wall)))
            .collect::<BTreeMap<_, _>>()
    );
    assert_eq!(s.revision(), 1);
    let after = dungeon(&s).clone();
    assert!(s.undo());
    assert!(dungeon(&s).floors().is_empty());
    assert!(dungeon(&s).boundaries().is_empty());
    // Undo restores records, not the allocation high-water mark.
    assert_eq!(dungeon(&s).next_boundary_id(), Some(BoundaryId(9)));
    assert!(!s.can_undo());
    assert!(s.redo());
    assert_eq!(dungeon(&s), &after);
    assert_eq!(s.revision(), 1);
}

#[test]
fn fresh_wall_ids_are_canonical_even_when_drag_order_changes_floor_ids() {
    let left_dir = TestDir::new();
    let right_dir = TestDir::new();
    let mut left = session(&left_dir, true, &[], &[]);
    let mut right = session(&right_dir, true, &[], &[]);
    assert!(stroke(
        &mut left,
        Tool::Floor,
        BrushShape::Freehand,
        at(0, 0),
        at(1, 0)
    ));
    assert!(stroke(
        &mut right,
        Tool::Floor,
        BrushShape::Freehand,
        at(1, 0),
        at(0, 0)
    ));
    assert_ne!(floors(&left), floors(&right));
    let expected: BTreeMap<_, _> = expected_perimeter(&[cell(0, 0, 0), cell(1, 0, 0)])
        .into_iter()
        .zip(1..)
        .map(|(edge, id)| (edge, boundary(id, BoundaryKind::Wall)))
        .collect();
    assert_eq!(expected.len(), 6);
    assert_eq!(boundaries(&left), expected);
    assert_eq!(boundaries(&right), expected);
}

#[test]
fn fresh_shared_wall_joins_with_auto_on_or_off_without_touching_other_sides() {
    for auto in [false, true] {
        let dir = TestDir::new();
        let old = cell(0, 0, 0);
        let new = cell(1, 0, 0);
        let mut s = session(
            &dir,
            auto,
            &[old],
            &[
                side(1, Side::East, 10, BoundaryKind::Wall),
                side(1, Side::North, 11, BoundaryKind::Door),
                side(1, Side::South, 12, BoundaryKind::Opening),
                side(1, Side::West, 13, BoundaryKind::Wall),
            ],
        );
        let before = boundaries(&s);
        assert!(click(&mut s, Tool::Floor, at(1, 0)));
        let mut expected = before.clone();
        expected.remove(&old.edge(Side::East));
        if auto {
            for (edge, id) in [Side::North, Side::East, Side::South]
                .into_iter()
                .map(|side| new.edge(side))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .zip(14..)
            {
                expected.insert(edge, boundary(id, BoundaryKind::Wall));
            }
        }
        assert_eq!(boundaries(&s), expected);
        assert_eq!(s.revision(), 1);
        let after = dungeon(&s).clone();
        assert!(s.undo());
        assert_eq!(boundaries(&s), before);
        assert_eq!(dungeon(&s).floors().len(), 1);
        assert!(s.redo());
        assert_eq!(dungeon(&s), &after);
    }
}

#[test]
fn a_new_same_height_pair_preserves_door_or_opening_and_its_id() {
    for kind in [BoundaryKind::Door, BoundaryKind::Opening] {
        let dir = TestDir::new();
        let old = cell(0, 0, 0);
        let mut s = session(&dir, true, &[old], &[side(1, Side::East, 19, kind)]);
        assert!(click(&mut s, Tool::Floor, at(1, 0)));
        assert_eq!(
            dungeon(&s).boundaries().get(&old.edge(Side::East)),
            Some(&boundary(19, kind))
        );
        assert_eq!(dungeon(&s).boundaries().len(), 4);
    }
}

#[test]
fn new_step_or_ramp_pair_joins_both_wall_faces_but_not_unrelated_stack() {
    for finish in [Finish::Step, Finish::Ramp] {
        let dir = TestDir::new();
        let low = cell(0, 0, 0);
        let old_high = cell(1, 0, 80);
        let high = cell(1, 0, 60);
        let stacked = cell(1, 0, 150);
        // The first pair was beyond step reach. Moving the high floor within
        // reach creates a new unique pair; its authored wall follows the move.
        let mut s = session(
            &dir,
            false,
            &[low, old_high, stacked],
            &[
                side(1, Side::East, 11, BoundaryKind::Wall),
                side(2, Side::West, 12, BoundaryKind::Wall),
                side(3, Side::West, 13, BoundaryKind::Wall),
            ],
        );
        let before = boundaries(&s);
        assert_eq!(dungeon(&s).finish_neighbor(NodeId(1), Side::East), None);
        s.elevation = high.level;
        s.set_smooth_paint_default(finish == Finish::Ramp);
        assert!(click(&mut s, Tool::Floor, at(1, 0)));
        assert_eq!(dungeon(&s).at(high), Some(NodeId(2)));
        assert_eq!(dungeon(&s).at(stacked), Some(NodeId(3)));
        assert_eq!(
            dungeon(&s).finish_neighbor(NodeId(1), Side::East),
            Some(NodeId(2))
        );
        assert_eq!(dungeon(&s).finish(NodeId(1), NodeId(2)), Some(finish));
        assert_eq!(
            boundaries(&s),
            BTreeMap::from([(stacked.edge(Side::West), boundary(13, BoundaryKind::Wall))])
        );
        assert!(s.undo());
        assert_eq!(boundaries(&s), before);
        assert_eq!(dungeon(&s).at(old_high), Some(NodeId(2)));
        assert!(s.redo());
        assert_eq!(dungeon(&s).at(high), Some(NodeId(2)));
    }
}

#[test]
fn paired_wall_joins_preserve_the_other_face_if_it_is_a_door_or_opening() {
    for kind in [BoundaryKind::Door, BoundaryKind::Opening] {
        let dir = TestDir::new();
        let low = cell(0, 0, 0);
        let old_high = cell(1, 0, 80);
        let high = cell(1, 0, 60);
        let mut s = session(
            &dir,
            false,
            &[low, old_high],
            &[
                side(1, Side::East, 11, BoundaryKind::Wall),
                side(2, Side::West, 12, kind),
            ],
        );
        s.elevation = high.level;
        assert!(click(&mut s, Tool::Floor, at(1, 0)));
        assert_eq!(
            boundaries(&s),
            BTreeMap::from([(high.edge(Side::West), boundary(12, kind))])
        );
    }
}

#[test]
fn stacked_near_floors_join_every_new_face_but_not_outside_step_reach() {
    let dir = TestDir::new();
    let low = cell(1, 0, -70);
    let high = cell(1, 0, 70);
    let outside = cell(1, 0, 71);
    let mut s = session(
        &dir,
        true,
        &[low, high, outside],
        &[
            side(1, Side::West, 17, BoundaryKind::Wall),
            side(2, Side::West, 18, BoundaryKind::Wall),
            side(3, Side::West, 19, BoundaryKind::Wall),
        ],
    );
    let before = dungeon(&s).clone();
    s.elevation = level(0);
    assert!(click(&mut s, Tool::Floor, at(0, 0)));
    // Authored Wall joins do not pick a finish or route in an ambiguous stack.
    assert_eq!(dungeon(&s).finish_neighbor(NodeId(4), Side::East), None);
    assert_eq!(dungeon(&s).finish(NodeId(4), NodeId(1)), None);
    assert_eq!(dungeon(&s).finish(NodeId(4), NodeId(2)), None);
    let fresh = cell(0, 0, 0);
    let mut expected =
        BTreeMap::from([(outside.edge(Side::West), boundary(19, BoundaryKind::Wall))]);
    for (edge, id) in [Side::North, Side::South, Side::West]
        .map(|face| fresh.edge(face))
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .zip(20..)
    {
        expected.insert(edge, boundary(id, BoundaryKind::Wall));
    }
    assert_eq!(boundaries(&s), expected);
    assert_eq!(dungeon(&s).next_boundary_id(), Some(BoundaryId(23)));
    let after = dungeon(&s).clone();
    assert!(s.undo());
    assert_eq!(
        floors(&s),
        before
            .floors()
            .iter()
            .map(|(&id, &c)| (id, c))
            .collect::<BTreeMap<_, _>>()
    );
    assert_eq!(
        boundaries(&s),
        before
            .boundaries()
            .iter()
            .map(|(&edge, &b)| (edge, b))
            .collect::<BTreeMap<_, _>>()
    );
    assert_eq!(dungeon(&s).next_boundary_id(), Some(BoundaryId(23)));
    assert!(s.redo());
    assert_eq!(dungeon(&s), &after);
}

#[test]
fn stacked_new_near_pair_never_removes_door_opening_or_outside_wall() {
    let dir = TestDir::new();
    let mut s = session(
        &dir,
        false,
        &[
            cell(1, 0, -70),
            cell(1, 0, 0),
            cell(1, 0, 70),
            cell(1, 0, 71),
        ],
        &[
            side(1, Side::West, 17, BoundaryKind::Door),
            side(2, Side::West, 18, BoundaryKind::Wall),
            side(3, Side::West, 19, BoundaryKind::Opening),
            side(4, Side::West, 20, BoundaryKind::Wall),
        ],
    );
    let mut expected = boundaries(&s);
    expected.remove(&cell(1, 0, 0).edge(Side::West));
    assert!(click(&mut s, Tool::Floor, at(0, 0)));
    assert_eq!(boundaries(&s), expected);
    assert_eq!(dungeon(&s).next_boundary_id(), Some(BoundaryId(21)));
    assert_eq!(dungeon(&s).finish_neighbor(NodeId(5), Side::East), None);
}

#[test]
fn changing_a_third_floor_does_not_join_the_preexisting_pair_again() {
    let dir = TestDir::new();
    let left = cell(0, 0, 0);
    let right = cell(1, 0, 40);
    let third = cell(-1, 0, 100);
    let moved = cell(-1, 0, 60);
    let mut s = session(
        &dir,
        false,
        &[left, right, third],
        &[
            side(1, Side::East, 10, BoundaryKind::Wall),
            side(2, Side::West, 11, BoundaryKind::Wall),
            side(1, Side::West, 12, BoundaryKind::Wall),
            side(3, Side::East, 13, BoundaryKind::Wall),
        ],
    );
    assert_eq!(
        dungeon(&s).finish_neighbor(NodeId(1), Side::East),
        Some(NodeId(2))
    );
    assert_eq!(dungeon(&s).finish_neighbor(NodeId(1), Side::West), None);
    s.elevation = moved.level;
    assert!(click(&mut s, Tool::Floor, at(-1, 0)));
    assert_eq!(dungeon(&s).at(moved), Some(NodeId(3)));
    assert_eq!(
        boundaries(&s),
        BTreeMap::from([
            (left.edge(Side::East), boundary(10, BoundaryKind::Wall)),
            (right.edge(Side::West), boundary(11, BoundaryKind::Wall)),
        ])
    );
    assert_eq!(
        dungeon(&s).finish_neighbor(NodeId(1), Side::East),
        Some(NodeId(2))
    );
    assert_eq!(
        dungeon(&s).finish_neighbor(NodeId(1), Side::West),
        Some(NodeId(3))
    );
}

#[test]
fn bringing_another_stacked_floor_near_keeps_the_old_neighbors_own_face() {
    let dir = TestDir::new();
    let left = cell(0, 0, 0);
    let old_neighbor = cell(1, 0, -60);
    let third = cell(1, 0, 100);
    let moved = cell(1, 0, 60);
    let mut s = session(
        &dir,
        false,
        &[left, old_neighbor, third],
        &[
            side(1, Side::East, 10, BoundaryKind::Wall),
            side(2, Side::West, 11, BoundaryKind::Wall),
            side(3, Side::West, 12, BoundaryKind::Wall),
        ],
    );
    assert_eq!(
        dungeon(&s).finish_neighbor(NodeId(1), Side::East),
        Some(NodeId(2))
    );
    s.elevation = moved.level;
    assert!(click(&mut s, Tool::Floor, at(1, 0)));
    assert_eq!(dungeon(&s).at(moved), Some(NodeId(3)));
    // The old neighbor's own face is not new. The common middle face and
    // third floor's face are newly related, despite the ambiguous stack.
    assert_eq!(
        boundaries(&s),
        BTreeMap::from([(
            old_neighbor.edge(Side::West),
            boundary(11, BoundaryKind::Wall)
        )])
    );
    assert_eq!(dungeon(&s).finish_neighbor(NodeId(1), Side::East), None);
}

#[test]
fn old_pair_keeps_its_wall_on_repaint_finish_only_and_grouped_move() {
    let dir = TestDir::new();
    let left = cell(0, 0, 0);
    let right = cell(1, 0, 0);
    let mut s = session(
        &dir,
        true,
        &[left, right],
        &[side(1, Side::East, 20, BoundaryKind::Wall)],
    );
    let before = boundaries(&s);
    s.set_smooth_paint_default(true);
    assert!(click(&mut s, Tool::Floor, at(0, 0)));
    assert_eq!(boundaries(&s), before);
    s.set_finish_only(true);
    s.set_smooth_paint_default(false);
    assert!(click(&mut s, Tool::Floor, (0.95, 0.5)));
    assert_eq!(boundaries(&s), before);
    s.set_finish_only(false);
    assert!(s.set_exterior_walls(false).unwrap());
    s.elevation = level(10);
    assert!(stroke(
        &mut s,
        Tool::Floor,
        BrushShape::Freehand,
        at(0, 0),
        at(1, 0)
    ));
    assert_eq!(
        boundaries(&s),
        BTreeMap::from([(
            cell(0, 0, 10).edge(Side::East),
            boundary(20, BoundaryKind::Wall)
        )])
    );
}

#[test]
fn erase_walls_only_missing_new_exposure_on_surviving_neighbors() {
    for auto in [false, true] {
        let dir = TestDir::new();
        let survivor = cell(-1, 0, 0);
        let mut s = session(
            &dir,
            auto,
            &[
                survivor,
                cell(0, 0, 0),
                cell(1, 0, 0),
                cell(2, 0, 0),
                cell(0, -1, 30),
                cell(1, 1, 0),
                cell(9, 9, 0),
            ],
            &[
                side(4, Side::West, 11, BoundaryKind::Wall),
                side(5, Side::South, 12, BoundaryKind::Door),
                side(6, Side::North, 13, BoundaryKind::Opening),
            ],
        );
        let before = boundaries(&s);
        assert!(stroke(
            &mut s,
            Tool::Erase,
            BrushShape::Rectangle,
            at(0, 0),
            at(1, 0)
        ));
        assert_eq!(dungeon(&s).floors().len(), 5);
        assert_eq!(s.revision(), 1);
        let mut expected = before.clone();
        if auto {
            expected.insert(survivor.edge(Side::East), boundary(14, BoundaryKind::Wall));
        }
        assert_eq!(boundaries(&s), expected);
        let after = dungeon(&s).clone();
        assert!(s.undo());
        assert_eq!(boundaries(&s), before);
        assert_eq!(dungeon(&s).floors().len(), 7);
        assert!(s.redo());
        assert_eq!(dungeon(&s), &after);
    }
}

#[test]
fn floor_replacement_walls_new_exposure_at_old_and_new_locations() {
    let dir = TestDir::new();
    let survivor = cell(0, 0, 0);
    let old = cell(1, 0, 50);
    let new = cell(1, 0, 100);
    let mut s = session(&dir, true, &[survivor, old], &[]);
    s.elevation = new.level;
    assert!(click(&mut s, Tool::Floor, at(1, 0)));
    assert_eq!(dungeon(&s).at(new), Some(NodeId(2)));
    let mut edges = expected_perimeter(&[new]);
    edges.insert(survivor.edge(Side::East));
    assert_eq!(
        boundaries(&s),
        edges
            .into_iter()
            .zip(1..)
            .map(|(edge, id)| (edge, boundary(id, BoundaryKind::Wall)))
            .collect::<BTreeMap<_, _>>()
    );
}

#[test]
fn empty_fill_joins_only_new_inner_pairs_without_backfilling_the_rim() {
    let dir = TestDir::new();
    // An enclosed two-cell gap; the two new cells also touch one another.
    let cells: Vec<_> = (0..3)
        .flat_map(|z| (0..4).map(move |x| (x, z)))
        .filter(|&(x, z)| x == 0 || x == 3 || z == 0 || z == 2)
        .map(|(x, z)| cell(x, z, 0))
        .collect();
    let id = |x, z| cells.iter().position(|&c| c == cell(x, z, 0)).unwrap() as u64 + 1;
    let mut s = session(
        &dir,
        true,
        &cells,
        &[
            side(id(0, 1), Side::East, 17, BoundaryKind::Wall),
            side(id(1, 0), Side::South, 18, BoundaryKind::Door),
            side(id(2, 2), Side::North, 19, BoundaryKind::Opening),
        ],
    );
    let before = boundaries(&s);
    assert!(s.fill(at(1, 1)).unwrap());
    assert_eq!(dungeon(&s).floors().len(), cells.len() + 2);
    assert!(dungeon(&s).at(cell(1, 1, 0)).is_some());
    assert!(dungeon(&s).at(cell(2, 1, 0)).is_some());
    let mut expected = before.clone();
    expected.remove(&cell(0, 1, 0).edge(Side::East));
    assert_eq!(boundaries(&s), expected);
    assert_eq!(s.revision(), 1);
    let after = dungeon(&s).clone();
    assert!(s.undo());
    assert_eq!(boundaries(&s), before);
    assert_eq!(dungeon(&s).floors().len(), cells.len());
    assert!(s.redo());
    assert_eq!(dungeon(&s), &after);
}

#[test]
fn paste_is_exact_clipboard_authoring_not_an_auto_wall_brush() {
    let dir = TestDir::new();
    let mut s = session(&dir, true, &[], &[]);
    assert!(click(&mut s, Tool::Floor, at(0, 0)));
    let before = boundaries(&s);
    assert_eq!(before.len(), 4);
    let selection = Selection {
        area: CellRect::spanning((0, 0), (0, 0)),
        levels: Levels::Active,
        filter: Filter {
            floors: true,
            boundaries: false,
        },
    };
    assert!(s.copy(&selection));
    // The old Wall between the source and this adjacent paste stays put.
    assert!(s.paste((1, 0)).unwrap());
    assert_eq!(boundaries(&s), before);
    assert_eq!(dungeon(&s).next_boundary_id(), Some(BoundaryId(5)));

    let all = Selection {
        filter: Filter::default(),
        ..selection
    };
    assert!(s.copy(&all));
    assert!(s.paste((8, 0)).unwrap());
    assert_eq!(dungeon(&s).boundaries().len(), 8);
    for side in Side::ALL {
        assert_eq!(
            dungeon(&s)
                .boundaries()
                .get(&cell(8, 0, 0).edge(side))
                .unwrap()
                .kind,
            BoundaryKind::Wall
        );
    }
    assert_eq!(dungeon(&s).next_boundary_id(), Some(BoundaryId(9)));
}

#[test]
fn failed_automatic_wall_allocation_keeps_floor_join_redo_and_cursors_atomic() {
    let dir = TestDir::new();
    let mut s = session(
        &dir,
        true,
        &[cell(0, 0, 0)],
        &[side(1, Side::East, u64::MAX - 1, BoundaryKind::Wall)],
    );
    let before = dungeon(&s).clone();
    assert!(s.set_exterior_walls(false).unwrap());
    assert!(s.undo());
    assert!(s.can_redo());
    let before_revision = s.revision();
    let before_compiled = s.compiled().clone();
    s.tool = Tool::Floor;
    // One available ID, but the new adjacent floor needs three walls. Even
    // the otherwise-eligible join is rolled back.
    assert!(!s.would_change(at(1, 0)));
    assert_eq!(
        s.refusal_at(at(1, 0), level(0)),
        Some(EditError::IdExhausted)
    );
    s.begin_stroke(at(1, 0));
    let err = MapEditError::Edit(EditError::IdExhausted);
    assert_eq!(s.finish_stroke(), Err(err));
    assert_eq!(s.rejection().unwrap().error, err);
    assert_eq!(dungeon(&s), &before);
    assert_eq!(s.compiled(), &before_compiled);
    assert_eq!(s.revision(), before_revision);
    assert!(!s.unsaved());
    assert!(!s.can_undo() && s.can_redo());
    assert_eq!(dungeon(&s).next_node_id(), Some(NodeId(2)));
    assert_eq!(dungeon(&s).next_boundary_id(), Some(BoundaryId(u64::MAX)));

    // Switching Auto Wall off permits the same join without allocating walls.
    assert!(s.redo());
    assert!(click(&mut s, Tool::Floor, at(1, 0)));
    assert!(dungeon(&s).boundaries().is_empty());
    assert_eq!(dungeon(&s).next_boundary_id(), Some(BoundaryId(u64::MAX)));
}

#[test]
fn erase_allocation_exhaustion_keeps_all_floors_and_boundaries() {
    let dir = TestDir::new();
    let mut s = session(
        &dir,
        true,
        &[cell(0, 0, 0), cell(1, 0, 0), cell(2, 0, 0)],
        &[side(1, Side::West, u64::MAX - 1, BoundaryKind::Door)],
    );
    let before = dungeon(&s).clone();
    s.tool = Tool::Erase;
    assert_eq!(
        s.refusal_at(at(1, 0), level(0)),
        Some(EditError::IdExhausted)
    );
    s.begin_stroke(at(1, 0));
    assert_eq!(
        s.finish_stroke(),
        Err(MapEditError::Edit(EditError::IdExhausted))
    );
    assert_eq!(dungeon(&s), &before);
    assert_eq!(s.revision(), 0);
    assert!(!s.unsaved() && !s.can_undo());
}

/// A Door or an explicit Opening keeps its original identity over a Wall. Two
/// protected sides cannot be merged by ordinary paint, even if they have the
/// same kind. With two Walls, only the lower existing BoundaryId survives.
fn expected_collision_winner(first: Boundary, second: Boundary) -> Option<Boundary> {
    match (first.kind, second.kind) {
        (BoundaryKind::Wall, BoundaryKind::Wall) => {
            Some(if first.id < second.id { first } else { second })
        }
        (BoundaryKind::Wall, _) => Some(second),
        (_, BoundaryKind::Wall) => Some(first),
        _ => None,
    }
}

fn assert_refused_floor_batch(s: &mut Session, start: Point, end: Point, expected: EditError) {
    s.tool = Tool::Floor;
    let saved = dungeon(s).clone();
    // Use a real nonempty redo stack without advancing any allocation cursor.
    assert!(s.set_exterior_walls(!saved.exterior_walls()).unwrap());
    let redo = dungeon(s).clone();
    assert!(s.undo());
    assert_eq!(dungeon(s), &saved);
    let compiled = s.compiled().clone();
    let revision = s.revision();
    let dirty = s.unsaved();
    let selection = Selection {
        area: CellRect::spanning((-2, -2), (4, 2)),
        levels: Levels::Range(level(-120), level(120)),
        filter: Filter::default(),
    };
    assert!(s.copy(&selection));
    assert!(s.rotate_clipboard());
    let clipboard = s.clipboard().cloned();
    let orientation = s.orientation();
    assert!(!s.can_undo() && s.can_redo());
    if start == end {
        assert_eq!(s.refusal_at(start, s.elevation), Some(expected));
        assert!(!s.would_change_at(start, s.elevation));
    }
    s.begin_stroke(start);
    if start != end {
        s.extend_stroke(end);
    }
    let err = MapEditError::Edit(expected);
    assert_eq!(s.finish_stroke(), Err(err));
    assert_eq!(s.rejection().unwrap().error, err);
    assert_eq!(dungeon(s), &saved);
    assert_eq!(s.compiled(), &compiled);
    assert_eq!(dungeon(s).next_node_id(), saved.next_node_id());
    assert_eq!(dungeon(s).next_boundary_id(), saved.next_boundary_id());
    assert_eq!(dungeon(s).next_transition_id(), saved.next_transition_id());
    assert_eq!(s.revision(), revision);
    assert_eq!(s.unsaved(), dirty);
    assert_eq!(s.clipboard(), clipboard.as_ref());
    assert_eq!(s.orientation(), orientation);
    assert!(!s.can_undo() && s.can_redo());
    assert!(s.redo());
    assert_eq!(dungeon(s), &redo);
    assert_eq!(s.clipboard(), clipboard.as_ref());
    assert_eq!(s.orientation(), orientation);
}

#[test]
fn grouped_paint_resolves_carried_side_collisions_at_an_existing_point_seven_pair() {
    // The old pair is exactly 0.70 apart, so it was related already. The
    // survivor may be normalized onto the target, but not newly joined away.
    let kinds = [
        BoundaryKind::Wall,
        BoundaryKind::Door,
        BoundaryKind::Opening,
    ];
    let target = level(35);
    let target_edge = cell(0, 0, 35).edge(Side::East);
    for first_kind in kinds {
        for second_kind in kinds {
            for (first_id, second_id) in [(11, 17), (17, 11)] {
                for reverse in [false, true] {
                    let dir = TestDir::new();
                    let first = boundary(first_id, first_kind);
                    let second = boundary(second_id, second_kind);
                    let mut s = session(
                        &dir,
                        false,
                        &[cell(0, 0, 0), cell(1, 0, 70)],
                        &[
                            side(1, Side::East, first_id, first_kind),
                            side(2, Side::West, second_id, second_kind),
                            Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
                        ],
                    );
                    let before = dungeon(&s).clone();
                    assert_eq!(
                        before.finish_neighbor(NodeId(1), Side::East),
                        Some(NodeId(2))
                    );
                    let ids = if reverse {
                        vec![NodeId(2), NodeId(1)]
                    } else {
                        vec![NodeId(1), NodeId(2)]
                    };
                    assert_eq!(
                        before.edited(&[Edit::MoveFloorElevations(ids, target)]),
                        Err(EditError::EdgeOccupied(target_edge))
                    );
                    let (start, end) = if reverse {
                        (at(1, 0), at(0, 0))
                    } else {
                        (at(0, 0), at(1, 0))
                    };
                    s.elevation = target;
                    if let Some(winner) = expected_collision_winner(first, second) {
                        assert!(stroke(
                            &mut s,
                            Tool::Floor,
                            BrushShape::Freehand,
                            start,
                            end
                        ));
                        assert_eq!(
                            floors(&s),
                            BTreeMap::from([
                                (NodeId(1), cell(0, 0, 35)),
                                (NodeId(2), cell(1, 0, 35)),
                            ])
                        );
                        assert_eq!(boundaries(&s), BTreeMap::from([(target_edge, winner)]));
                        assert_eq!(dungeon(&s).finish(NodeId(1), NodeId(2)), Some(Finish::Step));
                        assert_eq!(dungeon(&s).next_boundary_id(), before.next_boundary_id());
                        assert_eq!(dungeon(&s).next_node_id(), before.next_node_id());
                        assert_eq!(s.revision(), 1);
                        let after = dungeon(&s).clone();
                        assert!(s.undo());
                        assert_eq!(dungeon(&s), &before);
                        assert!(!s.can_undo());
                        assert!(s.redo());
                        assert_eq!(dungeon(&s), &after);
                    } else {
                        assert_refused_floor_batch(
                            &mut s,
                            start,
                            end,
                            EditError::EdgeOccupied(target_edge),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn single_floor_paint_resolves_carried_onto_stationary_side_collisions() {
    let kinds = [
        BoundaryKind::Wall,
        BoundaryKind::Door,
        BoundaryKind::Opening,
    ];
    for moving_kind in kinds {
        for stationary_kind in kinds {
            for (moving_id, stationary_id) in [(11, 17), (17, 11)] {
                for (x, moving_face) in [(1, Side::East), (-1, Side::West)] {
                    let dir = TestDir::new();
                    let moving = boundary(moving_id, moving_kind);
                    let stationary = boundary(stationary_id, stationary_kind);
                    let target = cell(0, 0, 50);
                    let target_edge = target.edge(moving_face);
                    let mut s = session(
                        &dir,
                        false,
                        &[cell(0, 0, 0), cell(x, 0, 50)],
                        &[
                            side(1, moving_face, moving_id, moving_kind),
                            side(2, moving_face.opposite(), stationary_id, stationary_kind),
                            Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
                        ],
                    );
                    let before = dungeon(&s).clone();
                    assert_eq!(
                        before.finish_neighbor(NodeId(1), moving_face),
                        Some(NodeId(2))
                    );
                    assert_eq!(
                        before.edited(&[Edit::MoveFloorElevations(vec![NodeId(1)], target.level)]),
                        Err(EditError::EdgeOccupied(target_edge))
                    );
                    s.elevation = target.level;
                    if let Some(winner) = expected_collision_winner(moving, stationary) {
                        assert_eq!(s.refusal_at(at(0, 0), target.level), None);
                        assert!(s.would_change_at(at(0, 0), target.level));
                        assert!(click(&mut s, Tool::Floor, at(0, 0)));
                        assert_eq!(
                            floors(&s),
                            BTreeMap::from([(NodeId(1), target), (NodeId(2), cell(x, 0, 50)),])
                        );
                        assert_eq!(boundaries(&s), BTreeMap::from([(target_edge, winner)]));
                        assert_eq!(dungeon(&s).next_boundary_id(), before.next_boundary_id());
                        assert_eq!(dungeon(&s).next_node_id(), before.next_node_id());
                        assert_eq!(dungeon(&s).finish(NodeId(1), NodeId(2)), Some(Finish::Step));
                        assert_eq!(s.revision(), 1);
                        let after = dungeon(&s).clone();
                        assert!(s.undo());
                        assert_eq!(dungeon(&s), &before);
                        assert!(!s.can_undo());
                        assert!(s.redo());
                        assert_eq!(dungeon(&s), &after);
                    } else {
                        assert_refused_floor_batch(
                            &mut s,
                            at(0, 0),
                            at(0, 0),
                            EditError::EdgeOccupied(target_edge),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn crossing_point_seven_one_then_levelling_joins_the_normalized_wall() {
    for (start, end) in [(at(0, 0), at(1, 0)), (at(1, 0), at(0, 0))] {
        let dir = TestDir::new();
        let mut s = session(
            &dir,
            false,
            &[cell(0, 0, 0), cell(1, 0, 71)],
            &[
                side(1, Side::East, 17, BoundaryKind::Wall),
                side(2, Side::West, 11, BoundaryKind::Wall),
            ],
        );
        let before = dungeon(&s).clone();
        assert_eq!(before.finish_neighbor(NodeId(1), Side::East), None);
        s.elevation = level(35);
        assert!(stroke(
            &mut s,
            Tool::Floor,
            BrushShape::Freehand,
            start,
            end
        ));
        assert_eq!(
            dungeon(&s).finish_neighbor(NodeId(1), Side::East),
            Some(NodeId(2))
        );
        assert_eq!(dungeon(&s).finish(NodeId(1), NodeId(2)), Some(Finish::Step));
        assert!(boundaries(&s).is_empty());
        assert_eq!(dungeon(&s).next_boundary_id(), Some(BoundaryId(18)));
        let after = dungeon(&s).clone();
        assert!(s.undo());
        assert_eq!(dungeon(&s), &before);
        assert!(!s.can_undo());
        assert!(s.redo());
        assert_eq!(dungeon(&s), &after);
    }
}

#[test]
fn grouped_paint_carries_a_shared_source_once_and_keeps_old_stationary_support() {
    for (start, end) in [(at(0, 0), at(1, 0)), (at(1, 0), at(0, 0))] {
        let dir = TestDir::new();
        let mut s = session(
            &dir,
            false,
            &[cell(0, 0, 0), cell(1, 0, 0), cell(0, 1, 0), cell(0, -1, 50)],
            &[
                side(1, Side::East, 17, BoundaryKind::Door),
                side(1, Side::South, 18, BoundaryKind::Opening),
                side(1, Side::North, 19, BoundaryKind::Door),
                side(4, Side::South, 20, BoundaryKind::Wall),
            ],
        );
        let before = dungeon(&s).clone();
        s.elevation = level(50);
        assert!(stroke(
            &mut s,
            Tool::Floor,
            BrushShape::Freehand,
            start,
            end
        ));
        assert_eq!(
            floors(&s),
            BTreeMap::from([
                (NodeId(1), cell(0, 0, 50)),
                (NodeId(2), cell(1, 0, 50)),
                (NodeId(3), cell(0, 1, 0)),
                (NodeId(4), cell(0, -1, 50)),
            ])
        );
        assert_eq!(
            boundaries(&s),
            BTreeMap::from([
                (
                    cell(0, 0, 50).edge(Side::East),
                    boundary(17, BoundaryKind::Door)
                ),
                (
                    cell(0, 0, 0).edge(Side::South),
                    boundary(18, BoundaryKind::Opening)
                ),
                (
                    cell(0, 0, 50).edge(Side::North),
                    boundary(19, BoundaryKind::Door)
                ),
            ])
        );
        assert_eq!(dungeon(&s).next_boundary_id(), before.next_boundary_id());
        let after = dungeon(&s).clone();
        assert!(s.undo());
        assert_eq!(dungeon(&s), &before);
        assert!(!s.can_undo());
        assert!(s.redo());
        assert_eq!(dungeon(&s), &after);
    }
}

#[test]
fn one_unmergeable_later_group_refuses_the_entire_floor_batch() {
    let dir = TestDir::new();
    let mut s = session(
        &dir,
        false,
        &[cell(0, 0, 0), cell(1, 0, 70), cell(2, 0, 0), cell(3, 0, 70)],
        &[
            side(1, Side::East, 11, BoundaryKind::Wall),
            side(2, Side::West, 12, BoundaryKind::Wall),
            side(3, Side::East, 13, BoundaryKind::Door),
            side(4, Side::West, 14, BoundaryKind::Opening),
            Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
        ],
    );
    s.elevation = level(35);
    assert_refused_floor_batch(
        &mut s,
        at(0, 0),
        at(4, 0),
        EditError::EdgeOccupied(cell(2, 0, 35).edge(Side::East)),
    );
}

#[test]
fn grouped_point_five_normalization_allocates_exactly_the_six_perimeter_ids_or_refuses() {
    for (auto, available) in [(true, 6_u64), (true, 5), (false, 5)] {
        for (start, end) in [(at(0, 0), at(1, 0)), (at(1, 0), at(0, 0))] {
            let dir = TestDir::new();
            let high_id = u64::MAX - available;
            let mut s = session(
                &dir,
                auto,
                &[cell(0, 0, 0), cell(1, 0, 100)],
                &[
                    side(1, Side::East, high_id - 1, BoundaryKind::Wall),
                    side(2, Side::West, high_id, BoundaryKind::Wall),
                ],
            );
            let before = dungeon(&s).clone();
            s.elevation = level(50);
            if auto && available == 5 {
                assert_refused_floor_batch(&mut s, start, end, EditError::IdExhausted);
                // The saved Auto-on batch refused; the retained redo switches
                // Auto off, where the exact same stroke needs no fresh IDs.
                assert!(!dungeon(&s).exterior_walls());
                assert!(stroke(
                    &mut s,
                    Tool::Floor,
                    BrushShape::Freehand,
                    start,
                    end
                ));
                assert!(boundaries(&s).is_empty());
                assert_eq!(dungeon(&s).next_boundary_id(), before.next_boundary_id());
                continue;
            }
            assert!(stroke(
                &mut s,
                Tool::Floor,
                BrushShape::Freehand,
                start,
                end
            ));
            assert_eq!(
                floors(&s),
                BTreeMap::from([(NodeId(1), cell(0, 0, 50)), (NodeId(2), cell(1, 0, 50)),])
            );
            let expected = if auto {
                expected_perimeter(&[cell(0, 0, 50), cell(1, 0, 50)])
                    .into_iter()
                    .zip(u64::MAX - 5..=u64::MAX)
                    .map(|(edge, id)| (edge, boundary(id, BoundaryKind::Wall)))
                    .collect()
            } else {
                BTreeMap::new()
            };
            assert_eq!(boundaries(&s), expected);
            assert_eq!(dungeon(&s).next_node_id(), before.next_node_id());
            assert_eq!(
                dungeon(&s).next_boundary_id(),
                if auto {
                    None
                } else {
                    before.next_boundary_id()
                }
            );
            assert_eq!(dungeon(&s).finish(NodeId(1), NodeId(2)), Some(Finish::Step));
            let after = dungeon(&s).clone();
            assert_eq!(s.revision(), 1);
            // Reconstruct the original authored records plus the exact retired
            // high-water independently of brush normalization.
            let undo_expected = if auto {
                before
                    .edited(&[
                        side(1, Side::North, u64::MAX, BoundaryKind::Wall),
                        Edit::ClearBoundary(NodeId(1), Side::North),
                    ])
                    .unwrap()
            } else {
                before
            };
            assert!(s.undo());
            assert_eq!(dungeon(&s), &undo_expected);
            assert!(!s.can_undo() && s.can_redo());
            assert!(s.redo());
            assert_eq!(dungeon(&s), &after);
            assert_eq!(s.revision(), 1);
            s.save().unwrap();
            assert_eq!(Session::open(&dir.0, None).unwrap().map().dungeon(), &after);
        }
    }
}

#[test]
fn mixed_exact_hits_use_the_same_normalized_click_preview_at_the_allocation_limit() {
    for available in [4_u64, 3] {
        let dir = TestDir::new();
        let high_id = u64::MAX - available;
        let mut s = session(
            &dir,
            true,
            &[
                cell(0, 0, 0),
                cell(1, 0, 100),
                cell(0, 1, 50),
                cell(1, 1, 50),
            ],
            &[
                side(1, Side::East, high_id - 1, BoundaryKind::Wall),
                side(2, Side::West, high_id, BoundaryKind::Wall),
                Edit::SetFinish(NodeId(3), NodeId(4), Finish::Step),
            ],
        );
        let before = dungeon(&s).clone();
        // The adjacent exact hits will repaint their explicit Step. That part of
        // the preview must see the same candidate as the two moving floors.
        s.elevation = level(50);
        s.brush_size = BrushSize::Two;
        s.set_smooth_paint_default(true);
        let preview = s.preview_stroke_at(at(0, 0), level(50)).unwrap();
        assert_eq!(preview.cells().len(), 4);
        assert_eq!(
            preview.cells().iter().copied().collect::<BTreeSet<_>>(),
            BTreeSet::from([(0, 0), (1, 0), (0, 1), (1, 1)])
        );
        assert_eq!(dungeon(&s), &before);
        if available == 3 {
            assert_refused_floor_batch(&mut s, at(0, 0), at(0, 0), EditError::IdExhausted);
        } else {
            assert_eq!(s.refusal_at(at(0, 0), level(50)), None);
            assert!(s.would_change(at(0, 0)));
            assert!(click(&mut s, Tool::Floor, at(0, 0)));
            let left = cell(0, 0, 50);
            let right = cell(1, 0, 50);
            let expected: BTreeMap<_, _> = [
                left.edge(Side::North),
                left.edge(Side::West),
                right.edge(Side::North),
                right.edge(Side::East),
            ]
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .zip(u64::MAX - 3..=u64::MAX)
            .map(|(edge, id)| (edge, boundary(id, BoundaryKind::Wall)))
            .collect();
            assert_eq!(boundaries(&s), expected);
            assert_eq!(dungeon(&s).next_boundary_id(), None);
            assert_eq!(dungeon(&s).finish(NodeId(3), NodeId(4)), Some(Finish::Ramp));
            assert_eq!(s.revision(), 1);
        }
    }
}

/// A new floor and one that stays beside an erased one, with floors 0.70 and 0.71 up and down.
#[test]
fn a_side_gets_its_wall_from_seven_tenths_and_a_hundredth_on() {
    let middle = cell(0, 0, 0);
    for (apart, near) in [(70, true), (-70, true), (71, false), (-71, false)] {
        for face in Side::ALL {
            let beside = Cell {
                level: level(apart),
                ..middle.neighbor(face).unwrap()
            };
            let dir = TestDir::new();
            let mut s = session(&dir, true, &[beside], &[]);
            s.elevation = middle.level;
            assert!(click(&mut s, Tool::Floor, at(0, 0)));
            let sides = Side::ALL
                .into_iter()
                .filter(|&side| !(near && side == face));
            let walls: BTreeSet<_> = sides.map(|side| middle.edge(side)).collect();
            assert!(
                boundaries(&s).keys().eq(&walls),
                "{apart} {face:?}: {:?}",
                boundaries(&s)
            );

            // Erased again, the floor that stays had it within reach or not.
            assert!(click(&mut s, Tool::Erase, at(0, 0)));
            let exposed = near.then(|| beside.edge(face.opposite()));
            assert!(boundaries(&s).keys().eq(&exposed), "{apart} {face:?}");
        }
    }
}

/// Past the first and the last cell of the grid there is no floor either.
#[test]
fn a_floor_at_the_end_of_the_grid_gets_all_its_walls() {
    for (x, z) in [i32::MIN, i32::MAX]
        .into_iter()
        .flat_map(|end| [(end, 0), (0, end)])
    {
        let dir = TestDir::new();
        let mut s = session(&dir, true, &[], &[]);
        assert!(click(&mut s, Tool::Floor, at(x, z)));
        let floor = cell(x, z, 0);
        assert_eq!(floors(&s), BTreeMap::from([(NodeId(1), floor)]));
        let edges: BTreeSet<_> = Side::ALL.map(|side| floor.edge(side)).into();
        let walls = (1..).map(|id| boundary(id, BoundaryKind::Wall));
        assert_eq!(boundaries(&s), edges.into_iter().zip(walls).collect());
    }
}

/// Erasing one floor can leave a wall to do for every floor above and below on each side.
#[test]
fn the_hint_counts_the_walls_of_every_floor_that_stays() {
    let middle = cell(0, 0, 0);
    let stacks = Side::ALL.into_iter().flat_map(|face| {
        [-70, 70].map(|ticks| Cell {
            level: level(ticks),
            ..middle.neighbor(face).unwrap()
        })
    });
    let cells: Vec<_> = [middle].into_iter().chain(stacks).collect();
    for (left, refusal) in [(8, None), (7, Some(EditError::IdExhausted))] {
        let used = [
            side(1, Side::North, u64::MAX - left, BoundaryKind::Wall),
            Edit::ClearBoundary(NodeId(1), Side::North),
        ];
        let dir = TestDir::new();
        let mut s = session(&dir, true, &cells, &used);
        s.tool = Tool::Erase;
        assert_eq!(s.refusal_at(at(0, 0), level(0)), refusal, "{left} left");
        s.begin_stroke(at(0, 0));
        let refused = refusal.map(|error| Err(MapEditError::Edit(error)));
        assert_eq!(s.finish_stroke(), refused.unwrap_or(Ok(true)));
        assert_eq!(boundaries(&s).len(), if left == 8 { 8 } else { 0 });
    }
}
