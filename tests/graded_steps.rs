//! A ramp never closes a step that is open without it (owner decision, 2026-12-25).
//!
//! Two neighbors that the 0.7 rule links stay walkable however high the lift beside a
//! ramp is, both ways. Only real contact closes a way.
#![cfg(not(target_family = "wasm"))]

#[path = "../fixtures/explicit_perimeter.rs"]
mod explicit_perimeter;

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, FollowError, LinkId, Obstruction, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::collections::BTreeSet;

const A: NodeId = NodeId(11);
const B: NodeId = NodeId(37);
const C: NodeId = NodeId(92);
const LANDING: NodeId = NodeId(115);

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

fn painted(floors: &[(NodeId, Cell)], smooth: &[NodeId]) -> Dungeon {
    let mut edits = vec![Edit::SetExteriorWalls(false)];
    edits.extend(floors.iter().map(|&(id, at)| Edit::Paint(id, at)));
    edits.extend(smooth.iter().map(|&id| Edit::SetSmoothUphill(id, true)));
    Dungeon::default().edited(&edits).unwrap()
}

/// Walks there and back in Preview, along `route` and the same route reversed.
fn check_round_trip(map: &CompiledMap, from: NodeId, to: NodeId, route: &[[f64; 3]]) {
    let (out, back) = (LinkId::Neighbor(from, to), LinkId::Neighbor(to, from));
    assert_eq!(map.walk_route(out).unwrap().points(), route);
    let returned = map.walk_route(back).unwrap();
    assert!(returned.points().iter().eq(route.iter().rev()));
    let mut player = map.try_preview_at(from).unwrap();
    for (link, arrived) in [(out, to), (back, from)] {
        assert_eq!(map.traversal(link), Some(&Traversal::Walk));
        assert_eq!(player.try_follow(link, |_| true), Ok(()));
        assert_eq!(player.current(), arrived);
    }
}

#[test]
fn a_ramp_up_to_the_foot_of_a_step_leaves_the_step_open() {
    // The owner's example: 0, 0.1 and 0.5 in a row. From 0.1 up to 0.5 is a lift of
    // 1000 mm, with or without a ramp from 0 up to 0.1.
    let floors = [(A, cell(0, 0, 0)), (B, cell(1, 0, 10)), (C, cell(2, 0, 50))];
    let step = [
        [3., 0.25, 1.],
        [3.75, 0.25, 1.],
        [3.75, 1.25, 1.],
        [5., 1.25, 1.],
    ];
    let plain = painted(&floors, &[]).compile();
    assert!(plain.ramps().is_empty());
    check_round_trip(&plain, B, C, &step);

    let map = painted(&floors, &[A]).compile();
    assert_eq!(map.ramps().keys().copied().collect::<Vec<_>>(), [(A, B)]);
    check_round_trip(&map, B, C, &step);
    // The ramp itself: its height under the leading edge, 250 mm ahead of the center.
    let ramp = [[1., 0.03125, 1.], [2.75, 0.25, 1.], [3., 0.25, 1.]];
    check_round_trip(&map, A, B, &ramp);
}

#[test]
fn a_ramp_starting_beside_a_step_leaves_the_step_open() {
    // The body on B rests on the ramp under its uphill edge, 250 * 250 / 2000 = 31.25 mm
    // above B's center. So the step up from the side is 281.25 mm, not 250.
    let floors = [
        (B, cell(1, 0, 10)),
        (C, cell(2, 0, 20)),
        (LANDING, cell(1, 1, 0)),
    ];
    let step = |high| {
        [
            [3., 0., 3.],
            [3., 0., 2.25],
            [3., high, 2.25],
            [3., high, 1.],
        ]
    };
    check_round_trip(&painted(&floors, &[]).compile(), LANDING, B, &step(0.25));
    let map = painted(&floors, &[B]).compile();
    assert_eq!(map.ramps().keys().copied().collect::<Vec<_>>(), [(B, C)]);
    check_round_trip(&map, LANDING, B, &step(0.28125));
}

#[test]
fn the_stored_step_size_changes_nothing_beside_a_ramp() {
    // A, B and C rise 150 mm per tile. On B the body rests under its uphill edge, at
    // 150 + 250 * 150 / 2000 = 168.75 mm. So the side step down to -100 mm is 268.75 mm.
    let floors = [
        (A, cell(0, 0, 0)),
        (B, cell(1, 0, 6)),
        (C, cell(2, 0, 12)),
        (LANDING, cell(1, 1, -4)),
    ];
    let side = [
        [3., 0.16875, 1.],
        [3., 0.16875, 2.25],
        [3., -0.1, 2.25],
        [3., -0.1, 3.],
    ];
    for step_mm in [1, 250, 268, 269, 100_000] {
        let dimensions = Dimensions {
            step_mm,
            ..Dimensions::default()
        };
        let map = painted(&floors, &[A, B])
            .edited(&[Edit::SetDimensions(dimensions)])
            .unwrap()
            .compile();
        assert_eq!(map.dimensions().step_mm, step_mm);
        assert_eq!(map.ramps().len(), 2);
        assert_eq!(map.links().len(), 6);
        for &id in map.links().keys() {
            assert_eq!(map.traversal(id), Some(&Traversal::Walk), "{step_mm}");
        }
        check_round_trip(&map, B, LANDING, &side);
    }
}

#[test]
fn a_high_lift_beside_a_ramp_is_still_blocked_by_what_it_passes_through() {
    // The owner's example for a 300 mm tall body, with two thin slabs over the last 500 mm
    // of B. The body walks under them, its head at 550 mm, and stands on C above them, at
    // 1250 mm. Only the lift in between meets them: going up its head reaches the slab at
    // 1200 mm first, and going down its feet reach the one at 1225 mm.
    let slabs = [(SurfaceId(1), 48), (SurfaceId(2), 49)];
    let floors = [(A, cell(0, 0, 0)), (B, cell(1, 0, 10)), (C, cell(2, 0, 50))];
    for smooth in [&[][..], &[A]] {
        let mut edits = vec![Edit::SetDimensions(Dimensions {
            body_height_mm: 300,
            eye_mm: 250,
            ..Dimensions::default()
        })];
        edits.extend(slabs.map(|(id, ticks)| {
            let surface = Surface {
                min: [7, 0],
                max: [8, 4],
                level: Elevation::from_tenths(ticks).unwrap(),
            };
            Edit::Layout(LayoutEdit::AddSurface(id, surface))
        }));
        let map = painted(&floors, smooth).edited(&edits).unwrap().compile();
        assert_eq!(map.ramps().len(), smooth.len());
        assert!(map.obstructed_floors().is_empty());
        for (from, to, (slab, _)) in [(B, C, slabs[0]), (C, B, slabs[1])] {
            let cause = Obstruction::Surface(SurfaceRef::Custom(slab));
            let mut player = map.try_preview_at(from).unwrap();
            assert_eq!(
                player.try_follow(LinkId::Neighbor(from, to), |_| true),
                Err(FollowError::Blocked(cause))
            );
            assert_eq!(player.current(), from);
        }
    }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }
}

/// One floor at most in each column, so nothing is overhead, and walls but no doors.
fn random_map(random: &mut Random) -> Dungeon {
    let mut edits = vec![
        Edit::SetDimensions(Dimensions {
            cell_mm: random.pick(&[2000, 2000, 1999]),
            // Up to the widest body that fits between the walls of a Tile Space.
            body_width_mm: random.pick(&[500, 500, 1, 1799]),
            elevation_mm: random.pick(&[250, 250, 251, 100]),
            step_mm: random.pick(&[250, 1, 60, 1750]),
            ..Dimensions::default()
        }),
        Edit::SetExteriorWalls(random.below(2) == 0),
    ];
    let mut walls = Vec::new();
    let mut edges = BTreeSet::new();
    for (n, id) in (0..20).zip(1..) {
        if random.below(6) == 0 {
            continue;
        }
        let ticks = random.pick(&[0, 0, 1, 6, 10, 10, 12, 20, 30, 50, 60, 70, 71, 80, 100]);
        let at = cell(n % 5, n / 5, ticks);
        edits.push(Edit::Paint(NodeId(id), at));
        edits.push(Edit::SetSmoothUphill(NodeId(id), random.below(2) == 0));
        for side in Side::ALL {
            if random.below(10) == 0 && edges.insert(at.edge(side)) {
                let boundary = Boundary {
                    id: BoundaryId(edges.len() as u64),
                    kind: BoundaryKind::Wall,
                };
                walls.push(Edit::SetBoundary(NodeId(id), side, boundary));
            }
        }
    }
    edits.extend(walls);
    let map = Dungeon::default().edited(&edits).unwrap();
    if map.exterior_walls() {
        explicit_perimeter::with_perimeter(&map, 70)
    } else {
        map
    }
}

#[test]
fn every_link_on_random_maps_with_ramps_and_walls_is_walked_both_ways() {
    let mut random = Random(126);
    let (mut links, mut beside, mut high, mut walled) = (0, 0, 0, 0);
    for round in 0..1_000 {
        let map = random_map(&mut random).compile();
        assert!(map.obstructed_floors().is_empty(), "{round}");
        walled += map.boundaries().len();
        let sloped: BTreeSet<_> = map.ramps().values().flat_map(|r| [r.from, r.to]).collect();
        for (&id, link) in map.links() {
            assert!(map
                .links()
                .contains_key(&LinkId::Neighbor(link.to, link.from)));
            assert_eq!(map.traversal(id), Some(&Traversal::Walk), "{round} {id:?}");
            let mut player = map.try_preview_at(link.from).unwrap();
            assert_eq!(player.try_follow(id, |_| true), Ok(()), "{round} {id:?}");
            assert_eq!(player.current(), link.to);

            links += 1;
            if sloped.contains(&link.from) || sloped.contains(&link.to) {
                beside += 1;
                let route = map.walk_route(id).unwrap();
                let lift = |p: &[[f64; 3]]| p[0][0] == p[1][0] && p[0][2] == p[1][2];
                high += usize::from(
                    route
                        .points()
                        .windows(2)
                        .any(|p| lift(p) && (p[0][1] - p[1][1]).abs() > 0.25),
                );
            }
        }
    }
    // Fixed seed, so these only fail if the generator stops reaching a kind of way.
    let seen = format!("{links} ways, {beside} on a ramp, {high} over 250 mm, {walled} walls");
    assert!(beside > 10_000 && high > 3_000 && walled > 5_000, "{seen}");
}
