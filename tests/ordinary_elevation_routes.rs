//! Target regressions for #126's new ordinary adjacency policy (#162).
//! These use the default map, not a changed step allowance.
#![cfg(not(target_family = "wasm"))]

#[path = "../fixtures/explicit_perimeter.rs"]
mod explicit_perimeter;

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::navigation::{Block, FollowError, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};

const A: NodeId = NodeId(11);
const B: NodeId = NodeId(37);
const C: NodeId = NodeId(92);

// Stored tenths of an elevation increment are hundredths of the toolbar value.
// On a new default map, 30 = 0.3 = 750 mm; 70 = 0.7 = 1750 mm.
fn cell(x: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z: 0,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

fn painted_pair(ticks: i32, smooth: bool) -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(A, cell(0, 0)),
            Edit::Paint(B, cell(1, ticks)),
            Edit::SetExteriorWalls(true),
            Edit::SetSmoothUphill(A, smooth),
        ])
        .unwrap()
}

#[test]
fn ordinary_painted_steps_and_ramps_walk_each_neighbor_both_ways() {
    for (middle, middle_y, ramp_a_y, ramp_b_y) in
        [(30, 0.75, 0.09375, 0.96875), (70, 1.75, 0.21875, 1.84375)]
    {
        for smooth in [false, true] {
            let dungeon = explicit_perimeter::with_perimeter(
                &painted_pair(middle, smooth)
                    .edited(&[
                        Edit::Paint(C, cell(2, 100)),
                        Edit::SetSmoothUphill(B, smooth),
                    ])
                    .unwrap(),
                70,
            );
            assert!(dungeon.transitions().is_empty());
            let map = dungeon.compile();
            // Ordinary adjacency changed, not the stored step size.
            assert_eq!(map.dimensions().step_mm, 250);
            let lower = dungeon.compile_with_ordinary_step_mm(250);
            assert_eq!(lower.dimensions(), map.dimensions());
            assert_eq!(lower.floors(), map.floors());
            assert!(lower.links().is_empty());
            assert!(lower.ramps().is_empty());
            assert!(lower.step_risers().is_empty());
            // The changed graph limit does not rewrite any authored perimeter.
            assert_eq!(lower.boundaries(), map.boundaries());
            for (from, to, edge_from, edge_to) in [
                (
                    A,
                    B,
                    cell(0, 0).edge(Side::East),
                    cell(1, middle).edge(Side::West),
                ),
                (
                    B,
                    C,
                    cell(1, middle).edge(Side::East),
                    cell(2, 100).edge(Side::West),
                ),
            ] {
                assert!(!dungeon.boundaries().contains_key(&edge_from));
                assert!(!dungeon.boundaries().contains_key(&edge_to));
                for (from, to) in [(from, to), (to, from)] {
                    let link = LinkId::Neighbor(from, to);
                    let mut player = lower.try_preview_at(from).unwrap();
                    assert_eq!(
                        player.try_follow(link, |_| true),
                        Err(FollowError::MissingLink(link))
                    );
                    assert_eq!(player.current(), from);
                }
            }
            assert_eq!(map.floors().len(), 3);
            assert_eq!(map.links().len(), 4, "{middle}, smooth={smooth}");
            assert_eq!(map.boundaries().len(), 8);
            assert!(map
                .boundaries()
                .iter()
                .all(|b| b.boundary.kind == BoundaryKind::Wall));
            assert!(map.obstructed_floors().is_empty());
            assert_eq!(map.dimensions().center(cell(1, middle))[1], middle_y);
            assert_eq!(map.dimensions().center(cell(2, 100))[1], 2.5);

            let poses = if smooth {
                assert_eq!(map.ramps().len(), 2);
                assert_eq!((map.ramps()[&(A, B)].from, map.ramps()[&(A, B)].to), (A, B));
                assert_eq!((map.ramps()[&(B, C)].from, map.ramps()[&(B, C)].to), (B, C));
                assert!(map.step_risers().is_empty());
                [[1., ramp_a_y, 1.], [3., ramp_b_y, 1.], [5., 2.5, 1.]]
            } else {
                assert!(map.ramps().is_empty());
                let first = Block {
                    min: [2., 0., 0.],
                    max: [2., middle_y, 2.],
                };
                let second = Block {
                    min: [4., middle_y, 0.],
                    max: [4., 2.5, 2.],
                };
                assert_eq!(map.step_risers(), &[first, second]);
                [[1., 0., 1.], [3., middle_y, 1.], [5., 2.5, 1.]]
            };
            for (id, pose) in [A, B, C].into_iter().zip(poses) {
                assert_eq!(map.standing_center(id), Some(pose));
            }
            for (index, (low, high, from, to)) in [
                (cell(0, 0), cell(1, middle), A, B),
                (cell(1, middle), cell(2, 100), B, C),
            ]
            .into_iter()
            .enumerate()
            {
                assert!(!dungeon.boundaries().contains_key(&low.edge(Side::East)));
                assert!(!dungeon.boundaries().contains_key(&high.edge(Side::West)));
                let up = map.walk_route(LinkId::Neighbor(from, to)).unwrap();
                let down = map.walk_route(LinkId::Neighbor(to, from)).unwrap();
                // Independent authored geometry: centers x=1,3,5; shared faces x=2,4;
                // the body extends 0.25 m ahead, so step lifts occur at x=1.75,3.75.
                // A rising ramp rests on its forward support. The grade changes at
                // x=2.75 (support reaches B's center) and becomes flat at x=4.75.
                let expected = match (smooth, index) {
                    (false, 0) => vec![
                        [1., 0., 1.],
                        [1.75, 0., 1.],
                        [1.75, middle_y, 1.],
                        [3., middle_y, 1.],
                    ],
                    (false, _) => vec![
                        [3., middle_y, 1.],
                        [3.75, middle_y, 1.],
                        [3.75, 2.5, 1.],
                        [5., 2.5, 1.],
                    ],
                    (true, 0) => vec![[1., ramp_a_y, 1.], [2.75, middle_y, 1.], [3., ramp_b_y, 1.]],
                    (true, _) => vec![[3., ramp_b_y, 1.], [4.75, 2.5, 1.], [5., 2.5, 1.]],
                };
                assert_eq!(up.points(), expected.as_slice());
                assert!(down.points().iter().eq(expected.iter().rev()));
            }
            for edge in [cell(0, 0).edge(Side::West), cell(2, 100).edge(Side::East)] {
                assert_eq!(dungeon.boundaries()[&edge].kind, BoundaryKind::Wall);
            }

            let mut player = map.try_preview_at(A).unwrap();
            for (from, to) in [(A, B), (B, C), (C, B), (B, A)] {
                let link = LinkId::Neighbor(from, to);
                assert_eq!(player.current(), from);
                assert_eq!(map.links()[&link].travel, Travel::Walk);
                assert_eq!(map.traversal(link), Some(&Traversal::Walk));
                if from != B {
                    // The far authored Tile Space cannot replace the middle stop.
                    let other = if from == A { C } else { A };
                    let skip = LinkId::Neighbor(from, other);
                    assert_eq!(
                        player.try_follow(skip, |_| true),
                        Err(FollowError::MissingLink(skip))
                    );
                    assert_eq!(player.current(), from);
                }
                player.try_follow(link, |_| true).unwrap();
                assert_eq!(player.current(), to);
            }
        }
    }
}

#[test]
fn direct_one_unit_and_first_hundredth_above_limit_keep_their_explicit_walls() {
    for ticks in [71, 100] {
        for smooth in [false, true] {
            let dungeon = explicit_perimeter::with_perimeter(&painted_pair(ticks, smooth), 70);
            let map = dungeon.compile();
            assert_eq!(map.boundaries().len(), 8);
            assert!(map.links().is_empty());
            assert!(map.ramps().is_empty());
            assert!(map.step_risers().is_empty());
            for edge in [cell(0, 0).edge(Side::East), cell(1, ticks).edge(Side::West)] {
                assert_eq!(dungeon.boundaries()[&edge].kind, BoundaryKind::Wall);
            }
            for (from, to) in [(A, B), (B, A)] {
                let mut player = map.try_preview_at(from).unwrap();
                let link = LinkId::Neighbor(from, to);
                assert_eq!(
                    player.try_follow(link, |_| true),
                    Err(FollowError::MissingLink(link))
                );
                assert_eq!(player.current(), from);
            }
        }
    }
}

#[test]
fn authored_wall_on_either_face_is_preserved_and_removes_the_ordinary_link() {
    let wall = Boundary {
        id: BoundaryId(1),
        kind: BoundaryKind::Wall,
    };
    for smooth in [false, true] {
        for (node, side) in [(A, Side::East), (B, Side::West)] {
            let dungeon = painted_pair(70, smooth)
                .edited(&[Edit::SetBoundary(node, side, wall)])
                .unwrap();
            let edge = dungeon.floors()[&node].edge(side);
            let map = dungeon.compile();
            assert_eq!(dungeon.boundaries().get(&edge), Some(&wall));
            assert_eq!(map.boundaries().len(), 1);
            assert_eq!(
                (map.boundaries()[0].edge, map.boundaries()[0].boundary),
                (edge, wall)
            );
            assert!(!map.boundaries()[0].blocks.is_empty());
            assert!(map.links().is_empty());
            assert!(map.ramps().is_empty());
            // The step's front still fills the gap below the wall (#313).
            let [front] = map.step_risers() else {
                panic!("one front");
            };
            assert_eq!((front.min, front.max), ([2., 0., 0.], [2., 1.75, 2.]));
            // An ordinary compile never creates another record on the opposite face.
            let other_edge = if node == A {
                cell(1, 70).edge(Side::West)
            } else {
                cell(0, 0).edge(Side::East)
            };
            assert!(!dungeon.boundaries().contains_key(&other_edge));
            for (from, to) in [(A, B), (B, A)] {
                let mut player = map.try_preview_at(from).unwrap();
                let link = LinkId::Neighbor(from, to);
                assert_eq!(
                    player.try_follow(link, |_| true),
                    Err(FollowError::MissingLink(link))
                );
                assert_eq!(player.current(), from);
            }
        }
    }
}

/// With 4, 30 and 38 subdivisions, the front stands on the edges of the Tile Spaces that it
/// joins, and the route up the step is the same.
#[test]
fn subdivisions_do_not_move_the_front_or_the_route_of_a_step() {
    // The edges are at 14 and 16 m, where an error in the last digit survives adding half the
    // body's width. At 2 m that rounds it away.
    let low = Cell::new(7, 7, 0);
    for (side, min, max) in [
        (Side::North, [14., 0., 14.], [16., 0.75, 14.]),
        (Side::East, [16., 0., 14.], [16., 0.75, 16.]),
        (Side::South, [14., 0., 16.], [16., 0.75, 16.]),
        (Side::West, [14., 0., 14.], [14., 0.75, 16.]),
    ] {
        let high = Cell {
            level: Elevation::from_tenths(30).unwrap(),
            ..low.neighbor(side).unwrap()
        };
        let route = |subdivisions| {
            let map = Dungeon::default()
                .edited(&[
                    Edit::Layout(LayoutEdit::SetSubdivisions(subdivisions)),
                    Edit::Paint(A, low),
                    Edit::Paint(B, high),
                ])
                .unwrap()
                .compile();
            assert_eq!(
                map.step_risers(),
                &[Block { min, max }],
                "{subdivisions} {side:?}"
            );
            let route = map.walk_route(LinkId::Neighbor(A, B)).unwrap();
            route.points().to_vec()
        };
        let usual = route(4);
        for subdivisions in [30, 38] {
            assert_eq!(route(subdivisions), usual, "{subdivisions} {side:?}");
        }
    }
}

#[test]
fn admitted_step_or_ramp_can_still_be_blocked_by_a_roof_between_clear_centers() {
    let roof = SurfaceId(1);
    for smooth in [false, true] {
        let dungeon = explicit_perimeter::with_perimeter(&painted_pair(70, smooth), 70);
        let clear = dungeon.compile();
        let sheltered = dungeon
            .edited(&[
                Edit::Layout(LayoutEdit::SetSubdivisions(20)),
                Edit::Layout(LayoutEdit::AddSurface(
                    roof,
                    Surface {
                        min: [19, 0],
                        max: [21, 20],
                        level: Elevation::from_tenths(80).unwrap(),
                    },
                )),
            ])
            .unwrap()
            .compile();
        for edge in [cell(0, 0).edge(Side::East), cell(1, 70).edge(Side::West)] {
            // The graph admits the edge even though the physical sweep hits a roof.
            assert!(sheltered.boundaries().iter().all(|b| b.edge != edge));
        }
        let cause = Obstruction::Surface(SurfaceRef::Custom(roof));
        for (from, to) in [(A, B), (B, A)] {
            let link = LinkId::Neighbor(from, to);
            assert_eq!(clear.traversal(link), Some(&Traversal::Walk));
            assert!(sheltered.links().contains_key(&link));
            assert_eq!(sheltered.traversal(link), Some(&Traversal::Blocked(cause)));
            // Both center poses clear the roof; traversal between them doesn't.
            let mut player = sheltered.try_preview_at(from).unwrap();
            assert_eq!(
                player.try_follow(link, |_| true),
                Err(FollowError::Blocked(cause))
            );
            assert_eq!(player.current(), from);
        }
    }
}
