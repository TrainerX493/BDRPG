//! Ramps that climb a full turn or more around one corner, like a spiral staircase (#162).
//! There each floor keeps its own height at the corner. Short of a full turn, the floors
//! that ramps join there share one height, halfway between the lowest and the highest.
use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit,
    Finish::{Ramp, Step},
    NodeId,
};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, LinkId::Neighbor, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::collections::{BTreeMap, BTreeSet};

/// A corner between four columns, by the grid lines that cross there.
type Corner = [i32; 2];

/// The one that the floors go around.
const CORNER: Corner = [-3, 6];

/// Floors 1, 2, 3 and on around the corner, at the given heights in hundredths of elevation.
fn floors(heights: &[i32], back: bool) -> Dungeon {
    let ring = [[-1, -1], [0, -1], [0, 0], [-1, 0]];
    let paint = heights.iter().enumerate().map(|(i, &height)| {
        let [x, z] = ring[if back { (4 - i % 4) % 4 } else { i % 4 }];
        let (x, z) = (CORNER[0] + x, CORNER[1] + z);
        let level = Elevation::from_tenths(height).unwrap();
        Edit::Paint(NodeId(i as u64 + 1), Cell { x, z, level })
    });
    Dungeon::default()
        .edited(&paint.collect::<Vec<_>>())
        .unwrap()
}

/// Ramps from every floor to the next, where they are close enough.
fn ramps(map: &Dungeon) -> Dungeon {
    map.edited(
        &map.floors()
            .keys()
            .map(|&id| Edit::PaintFinish(id, Ramp))
            .collect::<Vec<_>>(),
    )
    .unwrap()
}

fn even(rise: i32, count: i32) -> Vec<i32> {
    (0..count).map(|i| i * rise).collect()
}

fn is_open(map: &CompiledMap) -> bool {
    map.obstructed_floors().is_empty() && map.traversals().values().all(|&t| t == Traversal::Walk)
}

/// Height in meters of a floor at one of its corners. Both sides that end there must agree.
fn height_at(map: &CompiledMap, id: NodeId, corner: Corner) -> f64 {
    let cell = map.floors()[&id];
    let [x, z] = [corner[0] - cell.x, corner[1] - cell.z];
    let flank = [Side::West, Side::East][x as usize];
    let front = [Side::North, Side::South][z as usize];
    let [a, b] = [(flank, z), (front, x)].map(|(side, end)| {
        let [first, _, last] = map.side_profile(id, side);
        [first, last][end as usize]
    });
    assert_eq!(a, b);
    map.dimensions().height(cell.level) + a
}

fn corners(cell: Cell) -> [Corner; 4] {
    let [x, z] = [cell.x, cell.z];
    [[x, z], [x + 1, z], [x + 1, z + 1], [x, z + 1]]
}

/// Compare every corner with the rule, worked out here from the ramps alone. Give back how
/// many floors keep their own height at a corner although a ramp leads from them there.
fn check(map: &CompiledMap) -> usize {
    let mut own = 0;
    for (&id, &cell) in map.floors().iter() {
        for corner in corners(cell) {
            let (mut joined, mut next) = (BTreeSet::from([id]), vec![id]);
            while let Some(from) = next.pop() {
                for &(a, b) in map.ramps().keys() {
                    let meet = [a, b].map(|id| corners(map.floors()[&id]).contains(&corner));
                    if meet == [true; 2] && (a == from || b == from) {
                        next.extend([a, b].into_iter().filter(|&id| joined.insert(id)));
                    }
                }
            }
            let cells: Vec<_> = joined.iter().map(|id| map.floors()[id]).collect();
            let columns: BTreeSet<_> = cells.iter().map(|cell| (cell.x, cell.z)).collect();
            let height = |cell: &Cell| map.dimensions().height(cell.level);
            let expected = if columns.len() < cells.len() {
                own += 1;
                height(&cell)
            } else {
                let low = cells.iter().map(height).fold(f64::INFINITY, f64::min);
                let high = cells.iter().map(height).fold(f64::NEG_INFINITY, f64::max);
                (low + high) / 2.
            };
            let found = height_at(map, id, corner);
            assert!(
                (found - expected).abs() < 1e-9,
                "{id:?} at {corner:?}: {found}, not {expected}"
            );
        }
    }
    // Back the same way, and open or blocked alike.
    for (&id, link) in map.links() {
        let back = Neighbor(link.to, link.from);
        let [there, again] = [id, back].map(|id| map.walk_route(id).unwrap());
        assert!(there.points().iter().eq(again.points().iter().rev()));
        let open = [id, back].map(|id| map.traversals()[&id] == Traversal::Walk);
        assert_eq!(open[0], open[1], "{id:?}");
    }
    own
}

#[test]
fn a_spiral_of_ramps_is_open_wherever_one_of_steps_is() {
    for back in [false, true] {
        for rise in [24, 26, 28, 30, 35, 40] {
            for turns in 1..=4 {
                let count = 4 * turns + 1;
                let steps = floors(&even(rise, count), back);
                let map = ramps(&steps).compile();
                let steps = steps.compile();
                assert!(is_open(&steps));
                assert_eq!(map.links(), steps.links());
                assert_eq!(map.ramps().len(), count as usize - 1);
                assert!(is_open(&map), "{rise} {turns} {back}");
                assert_eq!(check(&map), count as usize);
                let mut player = map.try_preview_at(NodeId(1)).unwrap();
                let up = (1..count as u64).map(|i| (i, i + 1));
                for (from, to) in up.clone().chain(up.map(|(a, b)| (b, a)).rev()) {
                    assert!(player.follow(Neighbor(NodeId(from), NodeId(to))));
                }
                assert_eq!(player.current(), NodeId(1));
            }
        }
    }
}

#[test]
fn the_smallest_spiral_keeps_every_floors_height_at_the_corner() {
    let steps = floors(&even(30, 5), false);
    let map = ramps(&steps).compile();
    for (i, height) in [0., 0.75, 1.5, 2.25, 3.].into_iter().enumerate() {
        assert_eq!(height_at(&map, NodeId(i as u64 + 1), CORNER), height);
    }
    // The ramp still meets in the middle of the shared side and at its outer end.
    assert_eq!(map.side_profile(NodeId(1), Side::East), [0.375, 0.375, 0.]);
    assert_eq!(
        map.side_profile(NodeId(2), Side::West),
        [-0.375, -0.375, 0.]
    );
    // Up the first ramp. The front of the body reaches the second floor 0.25 m before its
    // middle does. There the floor's side is 0.09375 m higher under one edge of the body.
    let route = map.walk_route(Neighbor(NodeId(1), NodeId(2))).unwrap();
    let expected = [
        [-7., 0.09375, 11.],
        [-6.25, 0.375, 11.],
        [-6.25, 0.46875, 11.],
        [-5.25, 0.84375, 11.],
        [-5., 0.84375, 11.],
    ];
    assert_eq!(route.points(), expected);
    // Under the fifth floor there is room for a taller body than on steps.
    for (map, tallest) in [(&steps, 2250), (&ramps(&steps), 2343)] {
        for body_height_mm in [tallest, tallest + 1] {
            let dimensions = Dimensions {
                body_height_mm,
                ..Dimensions::default()
            };
            let map = map.edited(&[Edit::SetDimensions(dimensions)]).unwrap();
            assert_eq!(is_open(&map.compile()), body_height_mm == tallest);
        }
    }
}

#[test]
fn floors_share_a_height_at_the_corner_unless_ramps_climb_a_full_turn() {
    let side = |id, side, kind| {
        let id = (NodeId(id), BoundaryId(1));
        Edit::SetBoundary(id.0, side, Boundary { id: id.1, kind })
    };
    let step = |a| Edit::SetFinish(NodeId(a), NodeId(a + 1), Step);
    let one = ramps(&floors(&even(30, 5), false));
    let two = ramps(&floors(&even(30, 9), false));
    let after = |map: &Dungeon, edit: Edit| check(&map.edited(&[edit]).unwrap().compile());
    assert_eq!([&one, &two].map(|map| check(&map.compile())), [5, 9]);
    for i in 1..5 {
        assert_eq!(after(&one, step(i)), 0);
        assert_eq!(after(&one, Edit::Erase(NodeId(i))), 0);
    }
    // What is left on either side of a break counts by itself.
    for (i, own) in [(1, 8), (3, 6), (4, 5), (5, 5), (8, 8)] {
        assert_eq!(after(&two, step(i)), own, "step {i}");
    }
    assert_eq!(after(&two, Edit::Erase(NodeId(5))), 0);
    assert_eq!(after(&two, Edit::Erase(NodeId(8))), 7);
    // A wall ends the ramp and a door leaves it, on either face.
    for (id, face) in [(2, Side::South), (3, Side::North)] {
        assert_eq!(after(&one, side(id, face, BoundaryKind::Wall)), 0);
        assert_eq!(after(&one, side(id, face, BoundaryKind::Door)), 5);
    }

    // A third ramp from a floor of the spiral, up or down and away from the corner. Its other
    // corners join the new floor as ever.
    let beside = |from: u64, side: Side, height| Cell {
        level: Elevation::from_tenths(height).unwrap(),
        ..one.floors()[&NodeId(from)].neighbor(side).unwrap()
    };
    for height in [10, 60] {
        let more = one.edited(&[Edit::Paint(NodeId(6), beside(2, Side::East, height))]);
        let more = ramps(&more.unwrap()).compile();
        assert_eq!((more.ramps().len(), check(&more)), (5, 5));
        assert!(is_open(&more));
    }
    // Two spirals side by side. They share the ramp from 2 to 3, and 7 lies above 2 in both.
    let more = one.edited(&[
        Edit::Paint(NodeId(8), beside(3, Side::East, 90)),
        Edit::Paint(NodeId(6), beside(2, Side::East, 120)),
        Edit::Paint(NodeId(7), beside(1, Side::East, 150)),
    ]);
    let more = ramps(&more.unwrap()).compile();
    assert_eq!((more.ramps().len(), check(&more)), (8, 6 + 5));
    assert!(is_open(&more));

    // An older file's Smooth uphill on the first floor, and paint on the rest.
    let old = floors(&even(30, 5), false)
        .edited(&[
            Edit::SetSmoothUphill(NodeId(1), true),
            Edit::PaintFinish(NodeId(3), Ramp),
            Edit::PaintFinish(NodeId(5), Ramp),
        ])
        .unwrap();
    assert_eq!(old.finishes().count(), 3);
    let (old, one) = (old.compile(), one.compile());
    assert_eq!(check(&old), 5);
    assert_eq!(old.floor_facets(), one.floor_facets());

    // Four floors in a ring come back to the first one, not to a floor above it.
    let ring = ramps(&floors(&[0, 30, 60, 30], false)).compile();
    assert_eq!((ring.ramps().len(), check(&ring)), (4, 0));
}

#[test]
fn uneven_and_broken_spirals_follow_the_same_rule_in_any_order() {
    let mut seed = 162_u64;
    let mut to = |low: i32, high: i32| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        low + (seed % (high - low + 1) as u64) as i32
    };
    let mut winding = 0;
    for _ in 0..300 {
        let mut heights = vec![to(-100, 100)];
        let (low, high) = [(20, 45), (-10, 70), (30, 70)][to(0, 2) as usize];
        for _ in 1..to(5, 11) {
            heights.push(heights.last().unwrap() + to(low, high));
        }
        let cells: BTreeSet<_> = heights
            .iter()
            .enumerate()
            .map(|(i, h)| (i % 4, h))
            .collect();
        if cells.len() < heights.len() {
            continue;
        }
        let steps = floors(&heights, to(0, 1) == 1);
        let map = ramps(&steps);
        let broken = to(1, heights.len() as i32 * 2) as u64;
        let map = match map.finish(NodeId(broken), NodeId(broken + 1)) {
            Some(_) => map
                .edited(&[Edit::SetFinish(NodeId(broken), NodeId(broken + 1), Step)])
                .unwrap(),
            None => map,
        };
        // The same map, painted from the top down with other numbers.
        let other = |id: NodeId| NodeId(50 - id.0);
        let mut edits: Vec<_> = map
            .floors()
            .iter()
            .map(|(&id, &cell)| Edit::Paint(other(id), cell))
            .collect();
        edits.reverse();
        edits.extend(
            map.finishes()
                .map(|(a, b, f)| Edit::SetFinish(other(a), other(b), f)),
        );
        let again = Dungeon::default().edited(&edits).unwrap().compile();
        let map = map.compile();
        winding += usize::from(check(&map) > 0);
        let shapes = |map: &CompiledMap| -> BTreeMap<_, _> {
            let shape = |id| Side::ALL.map(|side| map.side_profile(id, side));
            let of = |(&id, &cell)| (cell, (shape(id), map.standing_center(id)));
            map.floors().iter().map(of).collect()
        };
        assert_eq!(shapes(&map), shapes(&again), "{heights:?}");
    }
    assert!(winding > 100, "{winding}");
}
