#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Finish, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::{Anchor, LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation, Side};
use editor_model::{
    CellRect, Clipboard, Dependents, Filter, LeftOut, Levels, Orientation, PasteError, Problem,
    RemoveError, Selection, Session, SideState,
};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "editor-model-clipboard-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn paint(cells: &[Cell]) -> Vec<Edit> {
    (1..)
        .zip(cells)
        .map(|(id, &cell)| Edit::Paint(NodeId(id), cell))
        .collect()
}

fn dungeon(cells: &[Cell], more: &[Edit]) -> Dungeon {
    let mut edits = paint(cells);
    edits.extend_from_slice(more);
    Dungeon::default().edited(&edits).unwrap()
}

fn portal(id: u64, from: u64, to: u64) -> Edit {
    Edit::AddTransition(Transition {
        id: TransitionId(id),
        from: NodeId(from),
        to: NodeId(to),
        kind: TransitionKind::Portal,
    })
}

/// A saved one-map project with floors at the given cells, IDs from 1.
fn session(dir: &TestDir, cells: &[Cell], more: &[Edit]) -> Session {
    let mut project = Project::default();
    project
        .add_map("Test".into(), dungeon(cells, more))
        .unwrap();
    project.save(&dir.0).unwrap();
    Session::open(&dir.0, None).unwrap()
}

fn tenths(t: i32) -> Elevation {
    Elevation::from_tenths(t).unwrap()
}

fn cell(x: i32, z: i32, t: i32) -> Cell {
    Cell {
        x,
        z,
        level: tenths(t),
    }
}

fn side(id: u64, kind: BoundaryKind) -> Boundary {
    Boundary {
        id: BoundaryId(id),
        kind,
    }
}

fn everything(min: (i32, i32), max: (i32, i32)) -> Selection {
    Selection {
        area: CellRect::spanning(min, max),
        levels: Levels::Range(tenths(-120), tenths(120)),
        filter: Filter::default(),
    }
}

fn active(min: (i32, i32), max: (i32, i32)) -> Selection {
    Selection {
        levels: Levels::Active,
        ..everything(min, max)
    }
}

/// Every floor's cell, smooth-rise preference and every painted side, without IDs.
type Shape = (
    BTreeSet<(Cell, bool)>,
    // The cell east or south of each side, whether it is a west side, and its kind.
    BTreeSet<(Cell, bool, String)>,
);

fn shape(map: &Dungeon) -> Shape {
    let floors = map
        .floors()
        .iter()
        .map(|(&id, &cell)| (cell, map.smooth_uphill(id)))
        .collect();
    let sides = map
        .boundaries()
        .iter()
        .map(|(&edge, b)| {
            // Name each side from the floor east or south of it, whether or not it exists.
            let [[ax, az], [bx, _]] = edge.endpoints();
            let level = edge.level();
            let (x, z) = (ax as i32, az as i32);
            let at = Cell { x, z, level };
            (at, ax == bx, format!("{:?}", b.kind))
        })
        .collect();
    (floors, sides)
}

fn kind_at(map: &Dungeon, id: NodeId, side: Side) -> Option<BoundaryKind> {
    let edge = map.floors()[&id].edge(side);
    map.boundaries().get(&edge).map(|b| b.kind)
}

/// An irregular, non-square shape across negative coordinates and fractional heights, with
/// a shared wall, a door, an opening and a smooth-rise floor.
fn sample() -> Dungeon {
    dungeon(
        &[
            cell(-3, -2, 0),
            cell(-2, -2, 0),
            cell(-1, -2, 5),
            cell(-3, -1, 0),
            cell(-3, 0, -3),
        ],
        &[
            Edit::SetBoundary(NodeId(1), Side::East, side(1, BoundaryKind::Wall)),
            Edit::SetBoundary(NodeId(1), Side::North, side(2, BoundaryKind::Door)),
            Edit::SetBoundary(NodeId(4), Side::West, side(3, BoundaryKind::Opening)),
            Edit::SetBoundary(NodeId(3), Side::East, side(4, BoundaryKind::Wall)),
            Edit::SetSmoothUphill(NodeId(3), true),
        ],
    )
}

fn copy_all(map: &Dungeon) -> Clipboard {
    Clipboard::copy(
        map,
        &everything((-10, -10), (10, 10)),
        Elevation::from_level(0),
    )
    .unwrap()
}

#[test]
fn four_turns_and_two_mirrors_give_back_the_copy() {
    let copy = copy_all(&sample());
    assert_eq!((copy.width(), copy.depth()), (3, 3));
    let turned = copy.rotated_clockwise();
    assert_ne!(turned, copy);
    assert_eq!(
        turned
            .rotated_clockwise()
            .rotated_clockwise()
            .rotated_clockwise(),
        copy
    );
    assert_ne!(copy.mirrored(), copy);
    assert_eq!(copy.mirrored().mirrored(), copy);
    // Mirroring after a turn is the same as turning the other way after a mirror.
    assert_eq!(
        turned.mirrored(),
        copy.mirrored()
            .rotated_clockwise()
            .rotated_clockwise()
            .rotated_clockwise()
    );
    // Turning and mirroring keep heights, preferences and kinds.
    let kinds = |c: &Clipboard| {
        let mut floors: Vec<_> = c
            .floors()
            .iter()
            .map(|f| (f.rise, f.smooth_uphill))
            .collect();
        let mut sides: Vec<_> = c.boundaries().iter().map(|b| (b.rise, b.kind)).collect();
        floors.sort();
        sides.sort_by_key(|&(rise, kind)| (rise, kind as u8));
        (floors, sides)
    };
    assert_eq!(kinds(&turned), kinds(&copy));
    assert_eq!(kinds(&copy.mirrored()), kinds(&copy));
}

#[test]
fn turning_moves_floors_and_sides_clockwise_on_a_non_square_copy() {
    // Two floors west to east, a wall on the west floor's north side and a door between them.
    let source = dungeon(
        &[cell(0, 0, 0), cell(1, 0, 0)],
        &[
            Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
            Edit::SetBoundary(NodeId(1), Side::North, side(1, BoundaryKind::Wall)),
            Edit::SetBoundary(NodeId(1), Side::East, side(2, BoundaryKind::Door)),
        ],
    );
    let copy = copy_all(&source).rotated_clockwise();
    assert_eq!((copy.width(), copy.depth()), (1, 2));
    let pasted = Dungeon::default()
        .edited(
            copy.place(&Dungeon::default(), (5, 5), Elevation::from_level(0))
                .edits(),
        )
        .unwrap();
    // The west floor is now the north floor, its north wall faces east, and the door lies
    // between the two floors.
    let north = pasted.at(cell(5, 5, 0)).unwrap();
    let south = pasted.at(cell(5, 6, 0)).unwrap();
    assert_eq!(pasted.finish(north, south), Some(Finish::Ramp));
    let kind = |id, side| kind_at(&pasted, id, side);
    assert_eq!(kind(north, Side::East), Some(BoundaryKind::Wall));
    assert_eq!(kind(north, Side::South), Some(BoundaryKind::Door));
    assert_eq!(kind(south, Side::North), Some(BoundaryKind::Door));
    assert_eq!(pasted.boundaries().len(), 2);

    let mirrored = copy_all(&source).mirrored();
    let pasted = Dungeon::default()
        .edited(
            mirrored
                .place(&Dungeon::default(), (0, 0), Elevation::from_level(0))
                .edits(),
        )
        .unwrap();
    // The wall was on the west floor; now it is on the east one.
    let east = pasted.at(cell(1, 0, 0)).unwrap();
    let west = pasted.at(cell(0, 0, 0)).unwrap();
    assert_eq!(pasted.finish(east, west), Some(Finish::Ramp));
    assert_eq!(
        kind_at(&pasted, east, Side::North),
        Some(BoundaryKind::Wall)
    );
    assert_eq!(kind_at(&pasted, east, Side::West), Some(BoundaryKind::Door));
}

#[test]
fn a_copy_keeps_relative_positions_heights_and_properties_wherever_it_lands() {
    let source = sample();
    let copy = copy_all(&source);
    // Land two levels up, far into positive coordinates.
    let placement = copy.place(&Dungeon::default(), (40, 7), Elevation::from_level(2));
    assert!(placement.valid(), "{:?}", placement.problems);
    let pasted = Dungeon::default().edited(placement.edits()).unwrap();
    // The lowest floor, at -0.3, lands at 2.
    let moved = |c: Cell| cell(c.x + 43, c.z + 9, c.level.tenths() + 23);
    let (floors, sides) = shape(&source);
    let expected: Shape = (
        floors.into_iter().map(|(c, s)| (moved(c), s)).collect(),
        sides
            .into_iter()
            .map(|(c, side, kind)| (moved(c), side, kind))
            .collect(),
    );
    assert_eq!(shape(&pasted), expected);
}

#[test]
fn a_shared_wall_is_copied_once_and_lands_as_one_record() {
    let source = dungeon(
        &[cell(0, 0, 0), cell(1, 0, 0)],
        &[Edit::SetBoundary(
            NodeId(1),
            Side::East,
            side(1, BoundaryKind::Wall),
        )],
    );
    let copy = copy_all(&source);
    assert_eq!(copy.boundaries().len(), 1);
    let pasted = Dungeon::default()
        .edited(
            copy.place(&Dungeon::default(), (-7, 3), Elevation::from_level(0))
                .edits(),
        )
        .unwrap();
    assert_eq!(pasted.boundaries().len(), 1);

    // A boundaries-only copy of the wall lands against existing floors, and keeps a matching
    // wall that is already there instead of adding a second one.
    let walls_only = Clipboard::copy(
        &source,
        &Selection {
            filter: Filter {
                floors: false,
                boundaries: true,
            },
            ..everything((0, 0), (1, 0))
        },
        Elevation::from_level(0),
    )
    .unwrap();
    assert!(walls_only.floors().is_empty());
    let target = dungeon(&[cell(4, 4, 0), cell(5, 4, 0), cell(4, 5, 0)], &[]);
    let placement = walls_only.place(&target, (4, 4), Elevation::from_level(0));
    assert!(placement.valid());
    let walled = target.edited(placement.edits()).unwrap();
    let again = walls_only.place(&walled, (4, 4), Elevation::from_level(0));
    assert!(again.valid());
    assert!(again.edits().is_empty());
    assert_eq!(again.boundaries[0].2, SideState::Kept);
    // With no floor on either side, the wall cannot land.
    let nowhere = walls_only.place(&target, (20, 20), Elevation::from_level(0));
    assert!(matches!(nowhere.problems[..], [Problem::NoFloor(_)]));
}

#[test]
fn auto_preference_does_not_synthesize_clipboard_walls_and_real_walls_are_copied() {
    let floor = cell(0, 0, 0);
    let source = dungeon(&[floor], &[Edit::SetExteriorWalls(true)]);
    let copy = copy_all(&source);
    assert!(copy.boundaries().is_empty());
    assert_eq!(copy.floors().len(), 1);
    let walls = Selection {
        filter: Filter {
            floors: false,
            boundaries: true,
        },
        ..everything((0, 0), (0, 0))
    };
    assert_eq!(
        Clipboard::copy(&source, &walls, Elevation::from_level(0)),
        None
    );
    // Every persisted Wall, whether placed manually or by the brush, uses the
    // same copy filter. No wall is synthesized from the preference alone.
    let id = source.at(floor).unwrap();
    let actual = source
        .edited(&[Edit::SetBoundary(
            id,
            Side::North,
            Boundary {
                id: BoundaryId(1),
                kind: BoundaryKind::Wall,
            },
        )])
        .unwrap();
    let copy = Clipboard::copy(&actual, &walls, Elevation::from_level(0)).unwrap();
    assert!(copy.floors().is_empty());
    assert_eq!(copy.boundaries().len(), 1);
}

#[test]
fn a_selection_takes_the_active_elevation_unless_a_range_is_chosen() {
    let source = sample();
    let at = |level| Clipboard::copy(&source, &active((-9, -9), (9, 9)), level);
    // Level 0 has three floors and four sides; 0.5 has one floor and its east wall.
    let ground = at(Elevation::from_level(0)).unwrap();
    assert_eq!((ground.floors().len(), ground.boundaries().len()), (3, 3));
    let half = at(tenths(5)).unwrap();
    assert_eq!((half.floors().len(), half.boundaries().len()), (1, 1));
    assert_eq!(at(tenths(1)), None);
    let range = Selection {
        levels: Levels::Range(tenths(5), tenths(-3)),
        ..everything((-9, -9), (9, 9))
    };
    let both = Clipboard::copy(&source, &range, tenths(0)).unwrap();
    assert_eq!(both.floors().len(), 5);
    let narrow = Selection {
        levels: Levels::Range(tenths(-3), tenths(0)),
        ..range
    };
    assert_eq!(
        Clipboard::copy(&source, &narrow, tenths(0))
            .unwrap()
            .floors()
            .len(),
        4
    );
}

#[test]
fn a_selection_takes_sides_on_its_edge_but_not_beyond_it() {
    let source = sample();
    // Only the north-west floor: its north door and east wall lie on the rectangle's edge.
    let copy = Clipboard::copy(&source, &active((-3, -2), (-3, -2)), tenths(0)).unwrap();
    assert_eq!(copy.floors().len(), 1);
    assert_eq!(copy.boundaries().len(), 2);
    assert_eq!((copy.width(), copy.depth()), (1, 1));
}

#[test]
fn a_copy_leaves_out_portals_surfaces_anchors_and_the_start() {
    let source = dungeon(
        &[cell(0, 0, 0), cell(0, 1, 10), cell(9, 9, 0)],
        &[
            Edit::SetStart(Some(NodeId(1))),
            Edit::AddTransition(Transition {
                id: TransitionId(1),
                from: NodeId(1),
                to: NodeId(3),
                kind: TransitionKind::Portal,
            }),
            Edit::AddTransition(Transition {
                id: TransitionId(2),
                from: NodeId(3),
                to: NodeId(1),
                kind: TransitionKind::Portal,
            }),
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(1),
                Surface {
                    min: [0, 0],
                    max: [2, 2],
                    level: Elevation::from_level(0),
                },
            )),
            Edit::Layout(LayoutEdit::AddAnchor(
                bdrpg::layout::AnchorId(1),
                Anchor {
                    owner: SurfaceRef::Floor(NodeId(1)),
                    offset: [0, 0],
                },
            )),
            // Over the same cell one elevation up: outside the selection's heights.
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(2),
                Surface {
                    min: [0, 0],
                    max: [2, 2],
                    level: Elevation::from_level(1),
                },
            )),
        ],
    );
    let copy = Clipboard::copy(&source, &active((0, 0), (0, 0)), tenths(0)).unwrap();
    assert_eq!(
        copy.left_out(),
        LeftOut {
            portals: 2,
            surfaces: 1,
            anchors: 1,
            start: true,
            ..LeftOut::default()
        }
    );
    assert_eq!(
        copy.left_out().describe().as_deref(),
        Some("2 portals, 1 custom surface, 1 anchor and the Start")
    );
    let pasted = source
        .edited(copy.place(&source, (4, 4), tenths(0)).edits())
        .unwrap();
    assert_eq!(pasted.start(), Some(NodeId(1)));
    assert_eq!(pasted.transitions().len(), 2);
    assert_eq!(pasted.layout().records(), source.layout().records());
}

#[test]
fn copy_directed_internal_portals_with_fresh_ids_and_atomic_history() {
    let dir = TestDir::new();
    let path = dir.0.join("project");
    let source = dungeon(
        &[cell(0, 0, 0), cell(2, 1, 10), cell(9, 9, 0)],
        &[portal(7, 2, 1), portal(8, 1, 3)],
    );
    // The destination deliberately reuses the source's numeric floor and portal IDs.
    let destination = dungeon(&[cell(20, 20, 0), cell(21, 20, 0)], &[portal(7, 1, 2)]);
    let mut project = Project::default();
    let source_id = project.add_map("Source".into(), source.clone()).unwrap();
    let destination_id = project
        .add_map("Destination".into(), destination.clone())
        .unwrap();
    project.create_new(&path).unwrap();
    let mut editor = Session::open(&path, Some(source_id)).unwrap();
    let selection = everything((0, 0), (2, 1));
    assert!(editor.copy(&selection));
    assert_eq!(editor.clipboard().unwrap().portal_count(), 1);
    assert_eq!(
        editor.clipboard().unwrap().left_out(),
        LeftOut {
            portals: 1,
            ..LeftOut::default()
        }
    );
    assert!(!editor.unsaved());
    assert!(editor.rotate_clipboard());
    assert!(editor.mirror_clipboard());
    assert!(editor.open_map(destination_id));
    editor.elevation = tenths(0);

    // Rotating a 3x2 copy then mirroring its 2x3 frame maps the original endpoints
    // (2,1) and (0,0) to (1,2) and (0,0) respectively. Their direction is unchanged.
    let check_portal = |editor: &Session, id: TransitionId, origin: (i32, i32)| {
        let map = editor.map().dungeon();
        let from = map.at(cell(origin.0 + 1, origin.1 + 2, 10)).unwrap();
        let to = map.at(cell(origin.0, origin.1, 0)).unwrap();
        assert!(from.0 > 2 && to.0 > 2);
        assert_eq!(
            map.transitions()[&id],
            Transition {
                id,
                from,
                to,
                kind: TransitionKind::Portal,
            }
        );
        assert_eq!(
            map.transitions()[&TransitionId(7)],
            destination.transitions()[&TransitionId(7)]
        );
        (from, to)
    };
    let original_revision = editor.revision();
    assert_eq!(editor.paste((10, 10)), Ok(true));
    let first = check_portal(&editor, TransitionId(8), (10, 10));
    assert_eq!(editor.map().dungeon().transitions().len(), 2);
    assert_eq!(editor.map().dungeon().floors().len(), 4);
    assert!(editor.undo());
    assert_eq!(editor.revision(), original_revision);
    assert_eq!(editor.map().dungeon().floors(), destination.floors());
    assert_eq!(
        editor.map().dungeon().transitions(),
        destination.transitions()
    );
    assert!(editor.redo());
    assert_eq!(check_portal(&editor, TransitionId(8), (10, 10)), first);

    assert_eq!(editor.paste((30, 10)), Ok(true));
    let undone = check_portal(&editor, TransitionId(9), (30, 10));
    assert!(editor.undo());
    assert_eq!(editor.map().dungeon().transitions().len(), 2);
    assert_eq!(editor.map().dungeon().floors().len(), 4);
    assert_eq!(check_portal(&editor, TransitionId(8), (10, 10)), first);
    assert_eq!(editor.paste((30, 10)), Ok(true));
    let fresh = check_portal(&editor, TransitionId(10), (30, 10));
    assert!(fresh.0 > undone.0 && fresh.1 > undone.1);
    assert_eq!(editor.map().dungeon().transitions().len(), 3);
    assert_eq!(editor.map().dungeon().floors().len(), 6);
    assert_eq!(editor.project().maps()[&source_id].dungeon(), &source);

    let before = editor.map().dungeon().clone();
    let revision = editor.revision();
    let history = (editor.can_undo(), editor.can_redo(), editor.unsaved());
    let blocked = editor.placement((10, 10)).unwrap();
    // Only the taken cells are named, not the portals that can't land because of them.
    assert_eq!(
        blocked.problems,
        [cell(10, 10, 0), cell(11, 12, 10)].map(Problem::Occupied)
    );
    assert!(!blocked
        .edits()
        .iter()
        .any(|edit| matches!(edit, Edit::AddTransition(_))));
    assert_eq!(
        editor.paste((10, 10)),
        Err(PasteError::Blocked(Problem::Occupied(cell(10, 10, 0))))
    );
    assert_eq!(editor.map().dungeon(), &before);
    assert_eq!(editor.revision(), revision);
    assert_eq!(
        (editor.can_undo(), editor.can_redo(), editor.unsaved()),
        history
    );
}

#[test]
fn one_turn_or_one_mirror_moves_a_portal_without_reversing_it() {
    // From the east floor to the west one, which is also one row down and one level up.
    let copy = copy_all(&dungeon(
        &[cell(2, 0, 0), cell(0, 1, 10)],
        &[portal(1, 1, 2)],
    ));
    for (moved, from, to) in [
        (copy.rotated_clockwise(), cell(1, 2, 0), cell(0, 0, 10)),
        (copy.mirrored(), cell(0, 0, 0), cell(2, 1, 10)),
    ] {
        let map = Dungeon::default()
            .edited(moved.place(&Dungeon::default(), (0, 0), tenths(0)).edits())
            .unwrap();
        let landed = map.transitions()[&TransitionId(1)];
        assert_eq!(
            (map.at(from), map.at(to)),
            (Some(landed.from), Some(landed.to))
        );
    }
}

#[test]
fn copies_of_the_same_portals_are_equal_whatever_their_ids() {
    let copy = |first, second| {
        copy_all(&dungeon(
            &[cell(0, 0, 0), cell(1, 0, 0)],
            &[portal(first, 1, 2), portal(second, 2, 1)],
        ))
    };
    assert_eq!(copy(1, 2), copy(2, 1));
}

#[test]
fn every_copied_portal_keeps_its_own_ends_and_gets_its_own_id() {
    // Both ways between two heights of one cell, twice along the floor, and to itself.
    let source = dungeon(
        &[cell(0, 0, 0), cell(0, 0, 10), cell(1, 0, 0)],
        &[
            portal(1, 1, 2),
            portal(2, 2, 1),
            portal(3, 1, 3),
            portal(4, 1, 3),
            portal(5, 3, 3),
        ],
    );
    let copy = copy_all(&source);
    assert_eq!(copy.portal_count(), 5);
    let pasted = source
        .edited(copy.place(&source, (5, 5), tenths(0)).edits())
        .unwrap();
    // Each portal as its two cells, moved to where a paste at (5, 5) puts them.
    let ends = |ids: std::ops::RangeInclusive<u64>, by: (i32, i32)| {
        let end = |id| {
            let c = pasted.floors()[&id];
            (c.x + by.0, c.z + by.1, c.level)
        };
        let mut ends: Vec<_> = ids
            .map(|id| pasted.transitions()[&TransitionId(id)])
            .map(|t| (end(t.from), end(t.to)))
            .collect();
        ends.sort_unstable();
        ends
    };
    assert_eq!(pasted.transitions().len(), 10);
    assert_eq!(ends(1..=5, (5, 5)), ends(6..=10, (0, 0)));

    // With one ID left, five portals don't fit.
    let nearly_full = dungeon(
        &[cell(20, 0, 0), cell(21, 0, 0)],
        &[portal(u64::MAX - 1, 1, 2)],
    );
    let placement = copy.place(&nearly_full, (5, 5), tenths(0));
    assert_eq!(placement.problems, [Problem::IdExhausted]);
}

#[test]
fn a_portal_copy_refuses_placement_without_a_fresh_transition_id() {
    let source = dungeon(&[cell(0, 0, 0), cell(1, 0, 0)], &[portal(1, 1, 2)]);
    let destination = dungeon(&[cell(20, 0, 0), cell(21, 0, 0)], &[portal(u64::MAX, 1, 2)]);
    let copy = Clipboard::copy(&source, &everything((0, 0), (1, 0)), tenths(0)).unwrap();
    let placement = copy.place(&destination, (3, 0), tenths(0));
    assert!(!placement.valid());
    assert_eq!(placement.problems, [Problem::IdExhausted]);
    assert!(!placement
        .edits()
        .iter()
        .any(|edit| matches!(edit, Edit::AddTransition(_))));
}

#[test]
fn each_paste_is_one_undo_step_with_fresh_ids_even_after_undo() {
    let dir = TestDir::new();
    let mut editor = session(&dir, &[cell(0, 0, 0), cell(1, 0, 0)], &[]);
    let before = editor.revision();
    assert!(editor.copy(&active((0, 0), (1, 0))));
    assert!(editor.rotate_clipboard());
    assert!(editor.mirror_clipboard());
    // Copying and turning make no revision and leave the map as it was.
    assert_eq!(editor.revision(), before);
    assert!(!editor.unsaved());

    let ids = |editor: &Session| -> BTreeSet<NodeId> {
        editor.map().dungeon().floors().keys().copied().collect()
    };
    assert_eq!(editor.paste((5, 0)), Ok(true));
    let first = ids(&editor);
    assert_eq!(first.len(), 4);
    assert_eq!(editor.paste((7, 0)), Ok(true));
    let second = ids(&editor);
    assert_eq!(second.len(), 6);
    assert!(editor.undo());
    assert_eq!(ids(&editor), first);
    assert!(editor.undo());
    assert_eq!(editor.revision(), before);
    assert!(editor.redo());
    assert_eq!(ids(&editor), first);
    // A paste after undo never reuses the IDs the undone paste had.
    assert_eq!(editor.paste((7, 0)), Ok(true));
    let third: BTreeSet<_> = ids(&editor).difference(&first).copied().collect();
    let undone: BTreeSet<_> = second.difference(&first).copied().collect();
    assert_eq!(third.len(), 2);
    assert!(third.is_disjoint(&undone));
    assert!(third.iter().all(|id| undone.iter().all(|u| id > u)));
}

#[test]
fn a_blocked_paste_changes_nothing_and_says_why() {
    let dir = TestDir::new();
    let mut editor = session(
        &dir,
        &[cell(0, 0, 0), cell(1, 0, 0), cell(5, 0, 0), cell(6, 0, 0)],
        &[
            Edit::SetBoundary(NodeId(1), Side::East, side(1, BoundaryKind::Door)),
            Edit::SetBoundary(NodeId(3), Side::East, side(2, BoundaryKind::Wall)),
        ],
    );
    let map = editor.map().dungeon().clone();
    assert_eq!(editor.paste((0, 0)), Err(PasteError::Empty));
    // A boundaries-only copy onto a different kind of side.
    assert!(editor.copy(&Selection {
        filter: Filter {
            floors: false,
            boundaries: true
        },
        ..active((0, 0), (1, 0))
    }));
    let blocked = editor.placement((6, 0)).unwrap();
    assert!(matches!(blocked.problems[..], [Problem::EdgeOccupied(_)]));
    assert_eq!(blocked.boundaries[0].2, SideState::Blocked);
    assert!(matches!(
        editor.paste((6, 0)),
        Err(PasteError::Blocked(Problem::EdgeOccupied(_)))
    ));
    // Floors onto floors.
    assert!(editor.copy(&active((0, 0), (1, 0))));
    let placement = editor.placement((1, 0)).unwrap();
    assert_eq!(placement.floors.iter().filter(|(_, ok)| !ok).count(), 1);
    assert_eq!(
        editor.paste((1, 0)),
        Err(PasteError::Blocked(Problem::Occupied(cell(1, 0, 0))))
    );
    // Outside the editable elevations.
    editor.elevation = Elevation::from_level(13);
    assert!(matches!(
        editor.paste((20, 0)),
        Err(PasteError::Blocked(Problem::NotEditable(_)))
    ));
    // Sides alone are checked too, before anything else about them.
    editor.elevation = Elevation::from_level(0);
    assert!(editor.copy(&Selection {
        filter: Filter {
            floors: false,
            boundaries: true
        },
        ..active((0, 0), (1, 0))
    }));
    editor.elevation = Elevation::from_level(13);
    let high = editor.placement((20, 0)).unwrap();
    assert!(matches!(high.problems[..], [Problem::NotEditable(_)]));
    assert_eq!(high.boundaries[0].2, SideState::Blocked);
    assert_eq!(editor.map().dungeon(), &map);
    assert_eq!(editor.revision(), 0);
    assert!(!editor.can_undo());
}

#[test]
fn copied_wall_keeps_protected_sides_but_other_differing_kinds_still_refuse() {
    for incoming in [
        BoundaryKind::Wall,
        BoundaryKind::Door,
        BoundaryKind::Opening,
    ] {
        for existing in [
            BoundaryKind::Wall,
            BoundaryKind::Door,
            BoundaryKind::Opening,
        ] {
            let dir = TestDir::new();
            let target = cell(6, 0, 0).edge(Side::West);
            // Exhaust the boundary allocator: keeping an authored side must not need an ID.
            let retained = side(u64::MAX, existing);
            let mut editor = session(
                &dir,
                &[cell(0, 0, 0), cell(1, 0, 0), cell(6, 0, 0)],
                &[
                    Edit::SetBoundary(NodeId(1), Side::East, side(1, incoming)),
                    Edit::SetBoundary(NodeId(3), Side::West, retained),
                ],
            );
            assert!(editor.copy(&Selection {
                filter: Filter {
                    floors: false,
                    boundaries: true,
                },
                ..active((0, 0), (1, 0))
            }));
            let copy = editor.clipboard().unwrap().clone();
            let before = editor.map().dungeon().clone();
            let compiled = editor.compiled().clone();
            let revision = editor.revision();
            let history = (editor.can_undo(), editor.can_redo(), editor.unsaved());
            let placement = editor.placement((6, 0)).unwrap();
            let kept = incoming == existing || incoming == BoundaryKind::Wall;
            if kept {
                assert!(placement.valid(), "{incoming:?} onto {existing:?}");
                assert_eq!(placement.boundaries, [(target, existing, SideState::Kept)]);
                assert_eq!(editor.paste((6, 0)), Ok(false));
            } else {
                assert_eq!(placement.problems, [Problem::EdgeOccupied(target)]);
                assert_eq!(
                    placement.boundaries,
                    [(target, incoming, SideState::Blocked)]
                );
                assert_eq!(
                    editor.paste((6, 0)),
                    Err(PasteError::Blocked(Problem::EdgeOccupied(target)))
                );
            }
            assert!(placement.edits().is_empty());
            assert_eq!(editor.map().dungeon(), &before);
            assert_eq!(editor.map().dungeon().boundaries()[&target], retained);
            assert_eq!(editor.map().dungeon().next_boundary_id(), None);
            assert_eq!(editor.compiled(), &compiled);
            assert_eq!(editor.revision(), revision);
            assert_eq!(
                (editor.can_undo(), editor.can_redo(), editor.unsaved()),
                history
            );
            assert_eq!(editor.clipboard(), Some(&copy));
        }
    }
}

#[test]
fn a_turned_and_mirrored_wall_preview_keeps_the_actual_protected_kind() {
    let source = dungeon(
        &[cell(0, 0, 0)],
        &[Edit::SetBoundary(
            NodeId(1),
            Side::West,
            side(1, BoundaryKind::Wall),
        )],
    );
    let copy = Clipboard::copy(
        &source,
        &Selection {
            filter: Filter {
                floors: false,
                boundaries: true,
            },
            ..active((0, 0), (0, 0))
        },
        tenths(0),
    )
    .unwrap()
    .rotated_clockwise()
    .mirrored();
    assert_eq!((copy.width(), copy.depth()), (1, 0));
    for kind in [BoundaryKind::Door, BoundaryKind::Opening] {
        // Negative coordinates at a fractional height, with a different ID.
        let cell = cell(-3, -2, -5);
        let retained = side(9, kind);
        let target = dungeon(
            &[cell],
            &[Edit::SetBoundary(NodeId(1), Side::North, retained)],
        );
        let placement = copy.place(&target, (-3, -2), tenths(-5));
        assert!(placement.valid());
        assert_eq!(
            placement.boundaries,
            [(cell.edge(Side::North), kind, SideState::Kept)]
        );
        assert!(placement.edits().is_empty());
        assert_eq!(target.edited(placement.edits()).unwrap(), target);
    }
}

#[test]
fn mixed_paste_keeps_protected_side_and_allocates_only_what_is_new_or_refuses_atomically() {
    for protected in [BoundaryKind::Door, BoundaryKind::Opening] {
        for clash in [false, true] {
            let dir = TestDir::new();
            let kept = side(99, protected);
            let west = side(
                100,
                if clash {
                    BoundaryKind::Wall
                } else {
                    BoundaryKind::Door
                },
            );
            let mut editor = session(
                &dir,
                &[cell(0, 0, 0), cell(7, 0, 0), cell(5, 0, 0)],
                &[
                    Edit::SetBoundary(NodeId(1), Side::East, side(10, BoundaryKind::Wall)),
                    Edit::SetBoundary(NodeId(1), Side::West, side(11, BoundaryKind::Door)),
                    Edit::SetBoundary(NodeId(1), Side::North, side(12, BoundaryKind::Wall)),
                    Edit::SetBoundary(NodeId(2), Side::West, kept),
                    Edit::SetBoundary(NodeId(3), Side::East, west),
                ],
            );
            let before = editor.map().dungeon().clone();
            let compiled = editor.compiled().clone();
            assert!(editor.copy(&active((0, 0), (0, 0))));
            let copy = editor.clipboard().unwrap().clone();
            let target = cell(6, 0, 0);
            let placement = editor.placement((6, 0)).unwrap();
            assert_eq!(placement.floors, [(target, true)]);
            assert_eq!(placement.boundaries.len(), 3);
            assert!(placement.boundaries.contains(&(
                target.edge(Side::East),
                protected,
                SideState::Kept
            )));
            assert!(placement.boundaries.contains(&(
                target.edge(Side::North),
                BoundaryKind::Wall,
                SideState::New
            )));
            let revision = editor.revision();
            if clash {
                assert!(placement.boundaries.contains(&(
                    target.edge(Side::West),
                    BoundaryKind::Door,
                    SideState::Blocked
                )));
                assert_eq!(
                    placement.problems,
                    [Problem::EdgeOccupied(target.edge(Side::West))]
                );
                assert_eq!(
                    editor.paste((6, 0)),
                    Err(PasteError::Blocked(placement.problems[0]))
                );
                assert_eq!(editor.map().dungeon(), &before);
                assert_eq!(editor.compiled(), &compiled);
                assert_eq!(editor.revision(), revision);
                assert!(!editor.can_undo() && !editor.can_redo() && !editor.unsaved());
                assert_eq!(
                    editor.map().dungeon().next_boundary_id(),
                    Some(BoundaryId(101))
                );
                assert_eq!(editor.map().dungeon().next_node_id(), Some(NodeId(4)));
            } else {
                assert!(placement.valid());
                assert!(placement.boundaries.contains(&(
                    target.edge(Side::West),
                    BoundaryKind::Door,
                    SideState::Kept
                )));
                let expected = before
                    .edited(&[
                        Edit::Paint(NodeId(4), target),
                        Edit::SetBoundary(NodeId(4), Side::North, side(101, BoundaryKind::Wall)),
                    ])
                    .unwrap();
                assert_eq!(editor.paste((6, 0)), Ok(true));
                assert_eq!(editor.map().dungeon(), &expected);
                assert_eq!(
                    editor.map().dungeon().boundaries()[&target.edge(Side::East)],
                    kept
                );
                assert_eq!(
                    editor.map().dungeon().boundaries()[&target.edge(Side::West)],
                    west
                );
                assert_eq!(
                    editor.map().dungeon().next_boundary_id(),
                    Some(BoundaryId(102))
                );
                assert_eq!(editor.revision(), revision + 1);
                assert!(editor.undo());
                assert_eq!(editor.map().dungeon().boundaries(), before.boundaries());
                assert_eq!(editor.map().dungeon().floors(), before.floors());
                assert_eq!(
                    editor.map().dungeon().next_boundary_id(),
                    Some(BoundaryId(102))
                );
                assert!(!editor.can_undo());
                assert!(editor.redo());
                assert_eq!(editor.map().dungeon(), &expected);
                editor.save().unwrap();
                let reopened = Session::open(&dir.0, None).unwrap();
                assert_eq!(reopened.map().dungeon(), &expected);
            }
            assert_eq!(editor.clipboard(), Some(&copy));
        }
    }
}

#[test]
fn a_copy_moves_between_maps_and_survives_save_reopen_and_more_editing() {
    let root = TestDir::new();
    let dir = root.0.join("copy");
    let mut editor = {
        let mut project = Project::default();
        project.add_map("First".into(), sample()).unwrap();
        project
            .add_map("Second".into(), Dungeon::default())
            .unwrap();
        project.create_new(&dir).unwrap();
        Session::open(&dir, None).unwrap()
    };
    let maps: Vec<_> = editor.project().maps().keys().copied().collect();
    editor.elevation = tenths(0);
    assert!(editor.copy(&everything((-9, -9), (9, 9))));
    assert!(editor.open_map(maps[1]));
    assert!(editor.clipboard().is_some());
    editor.elevation = Elevation::from_level(1);
    assert_eq!(editor.paste((10, 10)), Ok(true));
    let expected = editor.map().dungeon().clone();
    assert_eq!(expected.floors().len(), 5);
    assert_eq!(expected.boundaries().len(), 4);
    editor.save().unwrap();
    assert!(!editor.unsaved());
    let mut reopened = Session::open(&dir, Some(maps[1])).unwrap();
    assert_eq!(shape(reopened.map().dungeon()), shape(&expected));
    // Further editing keeps allocating past the pasted IDs.
    // The sample's lowest floor, at -0.3, landed at 1, so its ground floors are at 1.3.
    reopened.elevation = tenths(13);
    assert!(reopened.copy(&active((10, 10), (11, 10))));
    assert_eq!(reopened.paste((0, 0)), Ok(true));
    let fresh: Vec<_> = reopened
        .map()
        .dungeon()
        .floors()
        .keys()
        .filter(|id| !expected.floors().contains_key(id))
        .copied()
        .collect();
    assert_eq!(fresh.len(), 2);
    assert!(fresh
        .iter()
        .all(|id| expected.floors().keys().all(|old| id > old)));
}

#[test]
fn deleting_a_selection_names_what_goes_with_it_and_is_one_undo_step() {
    let dir = TestDir::new();
    let mut editor = session(
        &dir,
        &[cell(0, 0, 0), cell(1, 0, 0), cell(0, 1, 10)],
        &[
            Edit::SetStart(Some(NodeId(1))),
            Edit::Layout(LayoutEdit::AddAnchor(
                bdrpg::layout::AnchorId(1),
                Anchor {
                    owner: SurfaceRef::Floor(NodeId(1)),
                    offset: [0, 0],
                },
            )),
            // Shared between a selected floor and one that stays.
            Edit::SetBoundary(NodeId(1), Side::East, side(1, BoundaryKind::Door)),
            Edit::AddTransition(Transition {
                id: TransitionId(1),
                from: NodeId(1),
                to: NodeId(3),
                kind: TransitionKind::Portal,
            }),
        ],
    );
    let before = editor.map().dungeon().clone();
    let floors = Selection {
        filter: Filter {
            floors: true,
            boundaries: false,
        },
        ..active((0, 0), (0, 0))
    };
    let removal = editor.removal(&floors).unwrap();
    assert_eq!((removal.floors, removal.boundaries), (1, 0));
    // The door stays: the floor east of it is not erased.
    assert_eq!(
        removal.dependents,
        Dependents {
            portals: 1,
            anchors: 1,
            start: true,
            ..Dependents::default()
        }
    );
    assert_eq!(
        removal.dependents.describe().as_deref(),
        Some("1 portal, 1 anchor and the Start")
    );
    // Selecting the floor and its sides takes the door, which the floor east of it shares: ask.
    let room = editor.removal(&active((0, 0), (0, 0))).unwrap();
    assert_eq!((room.floors, room.boundaries), (1, 1));
    assert_eq!(
        room.dependents,
        Dependents {
            kept_floor_sides: 1,
            portals: 1,
            anchors: 1,
            start: true,
            ..Dependents::default()
        }
    );
    assert_eq!(
        room.dependents.describe().as_deref(),
        Some("1 wall, door or opening of a floor you keep, 1 portal, 1 anchor and the Start")
    );
    // A cut loses all of this too: its copy carries none of it.
    assert_eq!(removal.losses(true), removal.dependents);
    assert_eq!(room.losses(true), room.dependents);
    // With both floors, the door between them goes too, and nothing else needs it.
    let both = editor.removal(&active((0, 0), (1, 0))).unwrap();
    assert_eq!(both.boundaries, 1);
    assert_eq!(both.dependents.kept_floor_sides, 0);
    // Sides alone are only what was asked for.
    let sides = editor
        .removal(&Selection {
            filter: Filter {
                floors: false,
                boundaries: true,
            },
            ..active((0, 0), (0, 0))
        })
        .unwrap();
    assert_eq!(sides.boundaries, 1);
    assert!(!sides.dependents.any());
    let lone = editor
        .removal(&Selection {
            filter: floors.filter,
            ..active((0, 0), (1, 0))
        })
        .unwrap();
    assert_eq!(lone.dependents.boundaries, 1);
    assert_eq!(lone.losses(true), lone.dependents);

    assert_eq!(editor.remove(&removal), Ok(true));
    let after = editor.map().dungeon().clone();
    assert_eq!(after.floors().len(), 2);
    assert_eq!(after.start(), None);
    assert!(after.transitions().is_empty());
    // A plan made before that change is refused.
    assert_eq!(editor.remove(&both), Err(RemoveError::Stale));
    assert!(editor.undo());
    assert_eq!(editor.map().dungeon(), &before);
    assert!(editor.redo());
    assert_eq!(editor.map().dungeon(), &after);
    // Nothing selected plans nothing.
    assert!(editor.removal(&active((30, 30), (31, 31))).is_none());
}

#[test]
fn cutting_copies_then_removes_and_a_refused_cut_keeps_the_old_clipboard() {
    let dir = TestDir::new();
    let mut editor = session(
        &dir,
        &[cell(0, 0, 0), cell(1, 0, 0), cell(4, 0, 0), cell(0, 0, 130)],
        &[Edit::SetBoundary(
            NodeId(1),
            Side::East,
            side(1, BoundaryKind::Wall),
        )],
    );
    let left = active((0, 0), (1, 0));
    assert!(editor.copy(&active((4, 0), (4, 0))));
    let old = editor.clipboard().cloned();
    let plan = editor.removal(&left).unwrap();
    // Something else changes the map first.
    assert!(editor.copy(&active((4, 0), (4, 0))));
    assert_eq!(editor.paste((8, 0)), Ok(true));
    assert_eq!(editor.cut(&left, &plan), Err(RemoveError::Stale));
    assert_eq!(editor.clipboard().cloned(), old);
    // Outside the editable elevations nothing is cut.
    editor.elevation = Elevation::from_level(13);
    let high = active((0, 0), (0, 0));
    let refused = editor.removal(&high).unwrap();
    assert!(!refused.editable());
    assert_eq!(editor.cut(&high, &refused), Err(RemoveError::NotEditable));
    assert_eq!(editor.clipboard().cloned(), old);

    editor.elevation = tenths(0);
    let revision = editor.revision();
    let plan = editor.removal(&left).unwrap();
    assert_eq!(editor.cut(&left, &plan), Ok(true));
    assert_eq!(editor.map().dungeon().floors().len(), 3);
    assert!(editor.map().dungeon().boundaries().is_empty());
    let copy = editor.clipboard().unwrap();
    assert_eq!((copy.floors().len(), copy.boundaries().len()), (2, 1));
    // Paste it back where it was, as a new step.
    assert_eq!(editor.paste((0, 0)), Ok(true));
    assert!(editor.undo());
    assert!(editor.undo());
    assert_eq!(editor.revision(), revision);
}

#[test]
fn copying_or_cutting_one_end_never_attaches_its_finish_to_a_new_neighbor() {
    for cut in [false, true] {
        let dir = TestDir::new();
        let mut editor = session(
            &dir,
            &[cell(0, 0, 0), cell(1, 0, 10), cell(5, 0, 10), cell(6, 0, 0)],
            &[
                Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
                Edit::SetFinish(NodeId(3), NodeId(4), Finish::Step),
            ],
        );
        let original = editor.map().dungeon().clone();
        let one = active((0, 0), (0, 0));
        if cut {
            let plan = editor.removal(&one).unwrap();
            assert_eq!(editor.cut(&one, &plan), Ok(true));
        } else {
            assert!(editor.copy(&one));
        }
        assert_eq!(editor.paste((4, 0)), Ok(true));
        let map = editor.map().dungeon();
        let pasted = map.at(cell(4, 0, 0)).unwrap();
        assert_eq!(map.finish(pasted, NodeId(3)), None);
        assert_eq!(map.finish(NodeId(3), NodeId(4)), Some(Finish::Step));
        assert_eq!(map.finishes().count(), if cut { 1 } else { 2 });
        assert!(editor.undo());
        if cut {
            assert!(editor.undo());
        }
        assert!(editor.map().dungeon().finishes().eq(original.finishes()));
    }
}

// The center floor has two Steps and two Ramps. Another pair, on a different
// stack, is stored even though its two endpoints are at the same height.
fn finish_loss_session(dir: &TestDir) -> Session {
    session(
        dir,
        &[
            cell(-1, 0, -10),
            cell(0, 0, 0),
            cell(1, 0, 10),
            cell(0, -1, -10),
            cell(0, 1, 10),
            cell(0, 0, 30),
            cell(1, 0, 30),
            cell(4, 0, 0),
            cell(4, 1, 10),
        ],
        &[
            Edit::SetFinish(NodeId(2), NodeId(1), Finish::Step),
            Edit::SetFinish(NodeId(2), NodeId(3), Finish::Ramp),
            Edit::SetFinish(NodeId(4), NodeId(2), Finish::Step),
            Edit::SetFinish(NodeId(5), NodeId(2), Finish::Ramp),
            Edit::SetFinish(NodeId(7), NodeId(6), Finish::Ramp),
            Edit::SetBoundary(NodeId(2), Side::East, side(1, BoundaryKind::Wall)),
            Edit::SetSmoothUphill(NodeId(2), true),
        ],
    )
}

#[test]
fn finish_losses_follow_exact_selected_ids_and_only_crossing_pairs() {
    let dir = TestDir::new();
    let mut editor = finish_loss_session(&dir);
    let before = editor.map().dungeon().clone();
    let revision = editor.revision();
    let center = active((0, 0), (0, 0));
    let pair = Selection {
        // Reversed range: take the low center and its east neighbor, not the upper stack.
        levels: Levels::Range(tenths(10), tenths(0)),
        ..active((0, 0), (1, 0))
    };
    let sides = Selection {
        filter: Filter {
            floors: false,
            boundaries: true,
        },
        ..center
    };
    for (selection, level, ids, steps, ramps, text) in [
        (center, 0, &[2][..], 2, 2, Some("2 Steps and 2 Ramps")),
        (
            active((-1, 0), (-1, 0)),
            -10,
            &[1][..],
            1,
            0,
            Some("1 Step"),
        ),
        (active((1, 0), (1, 0)), 10, &[3][..], 0, 1, Some("1 Ramp")),
        (pair, 0, &[2, 3][..], 2, 1, Some("2 Steps and 1 Ramp")),
        (
            everything((0, 0), (1, 0)),
            0,
            &[2, 3, 6, 7][..],
            2,
            1,
            Some("2 Steps and 1 Ramp"),
        ),
        // Equal-height stored Ramp on the upper stack, not inferred from the lower floor.
        (center, 30, &[6][..], 0, 1, Some("1 Ramp")),
        // Adjacent unpainted floors are not stored finish records.
        (active((4, 0), (4, 0)), 0, &[8][..], 0, 0, None),
        (sides, 0, &[][..], 0, 0, None),
        (
            everything((-1, -1), (4, 1)),
            0,
            &[1, 2, 3, 4, 5, 6, 7, 8, 9][..],
            0,
            0,
            None,
        ),
    ] {
        editor.elevation = tenths(level);
        let selected = editor.selected(&selection);
        assert_eq!(
            selected.floors,
            ids.iter().copied().map(NodeId).collect::<Vec<_>>()
        );
        let plan = editor.removal(&selection).unwrap();
        let expected = Dependents {
            steps,
            ramps,
            ..Dependents::default()
        };
        // A connection with both ends picked is internal to the selection for either
        // operation. For Cut it is also carried in the clipboard.
        assert_eq!(plan.dependents, expected);
        for cut in [false, true] {
            assert_eq!(plan.losses(cut), expected);
            assert_eq!(plan.losses(cut).any(), text.is_some());
            assert_eq!(plan.losses(cut).describe().as_deref(), text);
        }

        assert!(editor.copy(&selection));
        let copy = editor.clipboard().unwrap();
        let omitted = copy.left_out();
        assert_eq!(copy.rotated_clockwise().left_out(), omitted);
        assert_eq!(copy.mirrored().left_out(), omitted);
        assert_eq!(
            omitted,
            LeftOut {
                steps,
                ramps,
                ..LeftOut::default()
            }
        );
        assert_eq!(omitted.any(), text.is_some());
        assert_eq!(omitted.describe().as_deref(), text);
        assert_eq!(editor.map().dungeon(), &before);
        assert_eq!(editor.revision(), revision);
        assert!(!editor.unsaved() && !editor.can_undo() && !editor.can_redo());
    }
}

#[test]
fn cutting_or_deleting_mixed_finishes_is_one_history_step() {
    for cut in [false, true] {
        let dir = TestDir::new();
        let mut editor = finish_loss_session(&dir);
        // Session starts at the first floor's elevation (-.10), not the center.
        editor.elevation = tenths(0);
        let before = editor.map().dungeon().clone();
        let revision = editor.revision();
        let one = active((0, 0), (0, 0));
        let copied = Clipboard::copy(&before, &one, tenths(0)).unwrap();
        assert!(editor.copy(&active((4, 0), (4, 0))));
        assert!(editor.rotate_clipboard());
        let old_copy = editor.clipboard().cloned();
        let old_orientation = editor.orientation();

        let plan = editor.removal(&one).unwrap();
        assert_eq!((plan.losses(cut).steps, plan.losses(cut).ramps), (2, 2));
        let expected = before.edited(&[Edit::Erase(NodeId(2))]).unwrap();
        if cut {
            assert_eq!(editor.cut(&one, &plan), Ok(true));
            assert_eq!(editor.clipboard(), Some(&copied));
            assert_eq!(editor.orientation(), Orientation::default());
            assert_eq!(
                copied.left_out().describe().as_deref(),
                Some("2 Steps and 2 Ramps")
            );
        } else {
            assert_eq!(editor.remove(&plan), Ok(true));
            assert_eq!(editor.clipboard().cloned(), old_copy);
            assert_eq!(editor.orientation(), old_orientation);
        }
        assert_eq!(editor.map().dungeon(), &expected);
        assert_eq!(
            editor.map().dungeon().finishes().collect::<Vec<_>>(),
            [(NodeId(6), NodeId(7), Finish::Ramp)]
        );
        assert_eq!(editor.revision(), revision + 1);
        assert!(editor.unsaved() && editor.can_undo() && !editor.can_redo());

        let after_copy = editor.clipboard().cloned();
        let after_orientation = editor.orientation();
        assert!(editor.undo());
        assert_eq!(editor.map().dungeon(), &before);
        assert_eq!(editor.revision(), revision);
        assert!(!editor.unsaved() && !editor.can_undo() && editor.can_redo());
        assert!(!editor.undo());
        assert!(editor.redo());
        assert_eq!(editor.map().dungeon(), &expected);
        assert_eq!(editor.revision(), revision + 1);
        assert!(!editor.can_redo());
        // History belongs to the map, not the clipboard.
        assert_eq!(editor.clipboard().cloned(), after_copy);
        assert_eq!(editor.orientation(), after_orientation);
    }
}

#[test]
fn fully_selected_steps_and_ramps_are_internal_and_cut_pastes_them() {
    for cut in [false, true] {
        let dir = TestDir::new();
        let mut editor = session(
            &dir,
            &[
                cell(0, 0, 0),
                cell(1, 0, 10),
                cell(0, 1, 0),
                cell(1, 1, 10),
                cell(5, 0, 0),
                cell(6, 0, 0),
            ],
            &[
                Edit::SetFinish(NodeId(2), NodeId(1), Finish::Step),
                Edit::SetFinish(NodeId(3), NodeId(4), Finish::Ramp),
                Edit::SetFinish(NodeId(5), NodeId(6), Finish::Step),
            ],
        );
        let before = editor.map().dungeon().clone();
        let revision = editor.revision();
        let room = everything((0, 0), (1, 1));
        let plan = editor.removal(&room).unwrap();
        assert_eq!(plan.losses(cut), Dependents::default());

        if cut {
            assert_eq!(editor.cut(&room, &plan), Ok(true));
            assert_eq!(editor.clipboard().unwrap().left_out(), LeftOut::default());
        } else {
            assert_eq!(editor.remove(&plan), Ok(true));
            assert!(editor.clipboard().is_none());
        }
        assert_eq!(
            editor.map().dungeon().finishes().collect::<Vec<_>>(),
            [(NodeId(5), NodeId(6), Finish::Step)]
        );
        assert_eq!(editor.revision(), revision + 1);
        assert!(editor.undo());
        assert_eq!(editor.map().dungeon(), &before);
        assert_eq!(editor.revision(), revision);
        assert!(!editor.can_undo());
        assert!(editor.redo());
        assert_eq!(editor.revision(), revision + 1);

        if cut {
            assert_eq!(editor.paste((10, 0)), Ok(true));
            let map = editor.map().dungeon();
            for (a, b, finish) in [
                (cell(10, 0, 0), cell(11, 0, 10), Finish::Step),
                (cell(10, 1, 0), cell(11, 1, 10), Finish::Ramp),
            ] {
                let (a, b) = (map.at(a).unwrap(), map.at(b).unwrap());
                assert!(a.0 > 6 && b.0 > 6);
                assert_eq!(map.finish(a, b), Some(finish));
            }
            assert_eq!(map.finish(NodeId(5), NodeId(6)), Some(Finish::Step));
            assert_eq!(map.finishes().count(), 3);
        }
    }
}

#[test]
fn a_stale_or_uneditable_finish_loss_plan_preserves_map_and_old_clipboard() {
    let dir = TestDir::new();
    let mut editor = session(
        &dir,
        &[
            cell(0, 0, 0),
            cell(1, 0, 10),
            cell(0, 0, 130),
            cell(1, 0, 120),
            cell(4, 0, 0),
        ],
        &[
            Edit::SetFinish(NodeId(1), NodeId(2), Finish::Step),
            Edit::SetFinish(NodeId(3), NodeId(4), Finish::Ramp),
        ],
    );
    let one = active((0, 0), (0, 0));
    assert!(editor.copy(&active((4, 0), (4, 0))));
    assert!(editor.rotate_clipboard() && editor.mirror_clipboard());
    let copy = editor.clipboard().cloned();
    let orientation = editor.orientation();
    let stale = editor.removal(&one).unwrap();
    assert_eq!(stale.losses(true).describe().as_deref(), Some("1 Step"));

    assert_eq!(editor.paste((8, 0)), Ok(true));
    let before = editor.map().dungeon().clone();
    let state = (
        editor.revision(),
        editor.unsaved(),
        editor.can_undo(),
        editor.can_redo(),
    );
    let unchanged = |editor: &Session| {
        assert_eq!(editor.map().dungeon(), &before);
        assert_eq!(editor.clipboard().cloned(), copy);
        assert_eq!(editor.orientation(), orientation);
        assert_eq!(
            (
                editor.revision(),
                editor.unsaved(),
                editor.can_undo(),
                editor.can_redo()
            ),
            state
        );
    };
    assert_eq!(editor.cut(&one, &stale), Err(RemoveError::Stale));
    unchanged(&editor);
    assert_eq!(editor.remove(&stale), Err(RemoveError::Stale));
    unchanged(&editor);

    editor.elevation = tenths(130);
    let high = editor.removal(&one).unwrap();
    assert!(!high.editable());
    assert_eq!(high.losses(false).describe().as_deref(), Some("1 Ramp"));
    assert_eq!(editor.cut(&one, &high), Err(RemoveError::NotEditable));
    unchanged(&editor);
    assert_eq!(editor.remove(&high), Err(RemoveError::NotEditable));
    unchanged(&editor);
}

#[test]
fn a_cut_carries_the_portals_a_copy_would_and_undo_gives_the_old_ones_back() {
    let dir = TestDir::new();
    // Both ways between two heights of the room, one from a floor to itself, then one portal out
    // of the room and one into it.
    let source = dungeon(
        &[cell(0, 0, 0), cell(1, 0, 10), cell(5, 0, 0)],
        &[
            Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
            portal(1, 1, 2),
            portal(2, 2, 1),
            portal(3, 1, 3),
            portal(4, 3, 2),
            portal(5, 1, 1),
        ],
    );
    let mut project = Project::default();
    let hall = project.add_map("Hall".into(), source.clone()).unwrap();
    let yard = project.add_map("Yard".into(), Dungeon::default()).unwrap();
    let path = dir.0.join("project");
    project.create_new(&path).unwrap();
    let mut editor = Session::open(&path, Some(hall)).unwrap();
    let room = everything((0, 0), (1, 0));
    assert!(editor.copy(&room));
    let copied = editor.clipboard().unwrap().clone();
    assert!(editor.copy(&everything((5, 0), (5, 0))));
    assert!(editor.rotate_clipboard());
    let plan = editor.removal(&room).unwrap();
    // A delete loses all five portals, a cut only the two that its copy leaves out.
    assert_eq!(plan.losses(false), plan.dependents);
    assert_eq!(plan.dependents.portals, 5);
    assert_eq!(plan.losses(true).portals, 2);

    assert_eq!(editor.cut(&room, &plan), Ok(true));
    assert_eq!(editor.clipboard(), Some(&copied));
    assert_eq!(editor.orientation(), Orientation::default());
    assert_eq!((copied.portal_count(), copied.left_out().portals), (3, 2));
    assert!(editor.map().dungeon().transitions().is_empty());
    let after_cut = editor.map().dungeon().clone();

    // Back where it was and once more: each paste joins its own floors, both ways.
    let joined = |editor: &Session, x: i32| {
        let map = editor.map().dungeon();
        let ends = (map.at(cell(x, 0, 0))?, map.at(cell(x + 1, 0, 10))?);
        assert_eq!(map.finish(ends.0, ends.1), Some(Finish::Ramp));
        let there = |from, to| {
            let mut found = map.transitions().values();
            found.any(|t| (t.from, t.to) == (from, to))
        };
        Some((there(ends.0, ends.1), there(ends.1, ends.0)))
    };
    assert_eq!(editor.paste((0, 0)), Ok(true));
    let once = editor.map().dungeon().clone();
    assert_eq!(editor.paste((10, 0)), Ok(true));
    let twice = editor.map().dungeon().clone();
    assert_eq!(joined(&editor, 0), Some((true, true)));
    assert_eq!(joined(&editor, 10), Some((true, true)));
    let ids: Vec<_> = twice.transitions().keys().map(|id| id.0).collect();
    assert_eq!(ids, [6, 7, 8, 9, 10, 11]);

    // Undo gives back the records. The IDs that the pastes used stay taken.
    let same = |editor: &Session, map: &Dungeon| {
        let now = editor.map().dungeon();
        assert_eq!(now.floors(), map.floors());
        assert_eq!(now.transitions(), map.transitions());
        assert!(now.finishes().eq(map.finishes()));
    };
    for map in [&once, &after_cut, &source] {
        assert!(editor.undo());
        same(&editor, map);
    }
    for map in [&after_cut, &once, &twice] {
        assert!(editor.redo());
        same(&editor, map);
    }

    // A cut room moves to another map with its portals too.
    assert!(editor.open_map(yard));
    assert_eq!(editor.paste((3, 0)), Ok(true));
    assert_eq!(joined(&editor, 3), Some((true, true)));
    assert_eq!(editor.map().dungeon().transitions().len(), 3);
}

#[test]
fn the_centre_anchor_keeps_a_turned_copy_under_the_cursor() {
    let copy = copy_all(&dungeon(
        &[cell(0, 0, 0), cell(1, 0, 0), cell(2, 0, 0)],
        &[],
    ));
    let cursor = (10.4, -3.6);
    let origin = copy.origin_for(cursor);
    assert_eq!(origin, (9, -4));
    let turned = copy.rotated_clockwise();
    let turned_origin = turned.origin_for(cursor);
    assert_eq!(turned_origin, (10, -5));
    // The centre stays in the same cell.
    assert_eq!(copy.anchor(origin), (10.5, -3.5));
    assert_eq!(turned.anchor(turned_origin), (10.5, -3.5));
}

#[test]
fn the_orientation_readout_follows_turns_and_mirrors() {
    let o = Orientation::default();
    assert_eq!(o.degrees(), 0);
    let turned = o.rotated_clockwise();
    assert_eq!(turned.degrees(), 90);
    assert_eq!(
        turned
            .rotated_clockwise()
            .rotated_clockwise()
            .rotated_clockwise(),
        o
    );
    let mirrored = turned.mirrored();
    assert_eq!((mirrored.degrees(), mirrored.mirrored), (270, true));
    assert_eq!(mirrored.mirrored(), turned);

    // A new copy starts unturned, whatever the last one was turned to.
    let dir = TestDir::new();
    let mut session = session(&dir, &[cell(0, 0, 0), cell(1, 0, 0)], &[]);
    let all = everything((-2, -2), (2, 2));
    assert!(session.copy(&all));
    assert!(session.rotate_clipboard() && session.mirror_clipboard());
    assert_ne!(session.orientation(), o);
    assert!(session.copy(&all));
    assert_eq!(session.orientation(), o);
}

#[test]
fn a_kept_floors_own_side_on_the_selections_edge_is_named_before_it_goes() {
    let dir = TestDir::new();
    // One floor at (1, 0) with a door on its west side; (0, 0) is empty.
    let editor = session(
        &dir,
        &[cell(1, 0, 0)],
        &[Edit::SetBoundary(
            NodeId(1),
            Side::West,
            side(1, BoundaryKind::Door),
        )],
    );
    let revision = editor.revision();
    let margin = editor.removal(&active((0, 0), (0, 0))).unwrap();
    assert_eq!((margin.floors, margin.boundaries), (0, 1));
    assert_eq!(
        margin.dependents,
        Dependents {
            kept_floor_sides: 1,
            ..Dependents::default()
        }
    );
    assert_eq!(
        margin.dependents.describe().as_deref(),
        Some("1 wall, door or opening of a floor you keep")
    );
    // With floors filtered out, the door is exactly what was picked: nothing to ask.
    let sides = editor
        .removal(&Selection {
            filter: Filter {
                floors: false,
                boundaries: true,
            },
            ..active((0, 0), (0, 0))
        })
        .unwrap();
    assert!(!sides.dependents.any());
    assert_eq!(editor.revision(), revision);
}
