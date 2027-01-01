//! Presentation only: the upright faces along the open sides of a ramp, where it
//! is higher or lower than the floor beside it, and between its own two floors
//! where ramps climb a full turn around a corner.
use super::grade_walls::{sloped_floors, Rises};
use super::{Plane, Profile};
use bdrpg::navigation::{Block, CompiledMap};
use bdrpg::spatial::{Cell, Side};

/// Draw the faces within reach of the eye, in meters. Like the front of a step,
/// each joins two floors close enough to step between, even if a wall stands
/// there or the walk is blocked.
pub(super) fn draw(
    map: &CompiledMap,
    eye: [f64; 3],
    reach: f64,
    mut project: impl FnMut(Block, Profile),
) {
    let sloped = sloped_floors(map, eye, reach);
    let height = |cell: Cell| map.dimensions().height(cell.level);
    for &id in &sloped {
        let cell = map.floors()[&id];
        for side in Side::ALL {
            let Some(other) = map.floor_beside_ramp(id, side) else {
                continue;
            };
            let axis = 2 - super::ascent_axis(side).0;
            let own = map.side_rises(id, side).unwrap();
            let far = map.side_rises(other, side.opposite());
            if far.is_some() && other < id {
                continue;
            }
            let far = far.unwrap_or_default();
            let floors = [(height(cell), own), (height(map.floors()[&other]), far)];
            faces(map, cell, axis, side, floors, &mut project);
        }
    }
    // The two floors of a ramp meet in the middle of their shared side. They part
    // toward a corner only where each floor keeps its own height there.
    for ramp in map.ramps().values() {
        if !sloped.contains(&ramp.from) {
            continue;
        }
        let ends = [(ramp.from, ramp.ascent), (ramp.to, ramp.ascent.opposite())];
        let floors = ends.map(|(id, side)| {
            let [a, middle, b] = map.side_profile(id, side);
            (height(map.floors()[&id]) + middle, [a - middle, b - middle])
        });
        let [(lower, here), (upper, there)] = floors;
        if (lower - upper).abs() < 1e-9 && here == there {
            continue;
        }
        let axis = 2 - super::ascent_axis(ramp.ascent).0;
        let cell = map.floors()[&ramp.from];
        faces(map, cell, axis, ramp.ascent, floors, &mut project);
    }
}

/// Between two floors along one side of a cell, given the height of each in the
/// middle of that side and its rises from there.
fn faces(
    map: &CompiledMap,
    cell: Cell,
    axis: usize,
    side: Side,
    floors: [(f64, Rises); 2],
    project: &mut impl FnMut(Block, Profile),
) {
    let dims = map.dimensions();
    let size = dims.cell_meters();
    // Divide after multiplying, as the floors do, so the edges are the same.
    let edge = |n: i64| (n * i64::from(dims.cell_mm)) as f64 / 1000.;
    let at = [cell.x, 0, cell.z].map(i64::from);
    let across = edge(at[2 - axis] + i64::from(matches!(side, Side::East | Side::South)));
    let ends = [edge(at[axis]), edge(at[axis] + 1)];
    let middle = (ends[0] + ends[1]) * 0.5;
    for half in 0..2 {
        let planes = floors.map(|(height, rises)| Plane {
            axis,
            start: middle,
            height,
            grade: rises[half] * if half == 0 { -2. } else { 2. } / size,
        });
        let gap = |station: f64| planes[1].height_at(station) - planes[0].height_at(station);
        let [from, to] = if half == 0 {
            [ends[0], middle]
        } else {
            [middle, ends[1]]
        };
        // Where the floors cross, the higher one changes sides.
        let crossing = (gap(from) * gap(to) < 0.)
            .then(|| from + (to - from) * gap(from) / (gap(from) - gap(to)));
        let cut = crossing.unwrap_or(to);
        for [from, to] in [[from, cut], [cut, to]] {
            let rise = gap((from + to) * 0.5);
            if from >= to || rise.abs() < 1e-9 {
                continue;
            }
            let [foot, crest] = if rise > 0. {
                planes
            } else {
                [planes[1], planes[0]]
            };
            let mut block = Block {
                min: [across; 3],
                max: [across; 3],
            };
            (block.min[axis], block.max[axis]) = (from, to);
            block.min[1] = foot.height_at(from).min(foot.height_at(to));
            block.max[1] = crest.height_at(from).max(crest.height_at(to));
            project(block, Profile::Wall { foot, crest });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Finish, NodeId};
    use bdrpg::metrics::Dimensions;
    use bdrpg::navigation::LinkId;
    use bdrpg::spatial::{Cell, Elevation, Side};

    /// The ramp's tiles, then the floors beside them.
    const RAMP: [NodeId; 3] = [NodeId(1), NodeId(2), NodeId(3)];
    const BESIDE: [NodeId; 3] = [NodeId(4), NodeId(5), NodeId(6)];

    /// A ramp up through three tiles at 0, 0.3 and 0.6, with a floor beside each
    /// at the given heights, in hundredths of elevation.
    fn beside_a_ramp(ascent: Side, flank: Side, heights: [i32; 3]) -> Dungeon {
        let mut cell = Cell::new(5, 5, 0);
        let mut edits = Vec::new();
        for i in 0..3 {
            cell.level = Elevation::from_tenths(30 * i as i32).unwrap();
            edits.push(Edit::Paint(RAMP[i], cell));
            if i < 2 {
                edits.push(Edit::SetSmoothUphill(RAMP[i], true));
            }
            let mut next = cell.neighbor(flank).unwrap();
            next.level = Elevation::from_tenths(heights[i]).unwrap();
            edits.push(Edit::Paint(BESIDE[i], next));
            cell = cell.neighbor(ascent).unwrap();
        }
        Dungeon::default().edited(&edits).unwrap()
    }

    fn collect(map: &CompiledMap) -> Vec<(Block, Plane, Plane)> {
        let mut found = Vec::new();
        ramp_fronts::draw(map, [0.; 3], f64::INFINITY, |block, profile| {
            let Profile::Wall { foot, crest } = profile else {
                panic!("a front is upright");
            };
            found.push((block, foot, crest));
        });
        found
    }

    fn height(map: &CompiledMap, id: NodeId, axis: usize, station: f64) -> f64 {
        map.ramps()
            .values()
            .filter(|ramp| [ramp.from, ramp.to].contains(&id) && ascent_axis(ramp.ascent).0 == axis)
            .find(|ramp| (ramp.bounds.min[axis]..=ramp.bounds.max[axis]).contains(&station))
            .map_or(map.dimensions().height(map.floors()[&id].level), |ramp| {
                Plane::ramp(ramp).height_at(station)
            })
    }

    /// Every place along the shared edges is closed from the lower floor to the
    /// higher one, exactly once.
    fn assert_closed(map: &CompiledMap, axis: usize, across: f64, pairs: &[[NodeId; 2]]) {
        let mut fronts = collect(map);
        // Where neither floor slopes, it is an ordinary step's front.
        fronts.extend(map.step_risers().iter().map(|&block| {
            let level = |height| Plane {
                axis,
                start: 0.,
                height,
                grade: 0.,
            };
            (block, level(block.min[1]), level(block.max[1]))
        }));
        for pair in pairs {
            let cell = map.floors()[&pair[0]];
            let start = f64::from(if axis == 0 { cell.x } else { cell.z });
            for i in 0..40 {
                let station = (start + (f64::from(i) + 0.5) / 40.) * map.dimensions().cell_meters();
                let [a, b] = pair.map(|id| height(map, id, axis, station));
                let here: Vec<_> = fronts
                    .iter()
                    .filter(|(block, ..)| (block.min[axis]..block.max[axis]).contains(&station))
                    .collect();
                if (a - b).abs() < 1e-9 {
                    assert!(here.is_empty(), "nothing to close at {station}");
                    continue;
                }
                let [(block, foot, crest)] = here[..] else {
                    panic!("{} fronts at {station} between {pair:?}", here.len());
                };
                assert_eq!([block.min[2 - axis], block.max[2 - axis]], [across; 2]);
                let drawn = [foot, crest].map(|plane| plane.height_at(station));
                assert!((drawn[0] - a.min(b)).abs() < 1e-9 && (drawn[1] - a.max(b)).abs() < 1e-9);
                assert!(block.min[1] <= drawn[0] + 1e-9 && drawn[1] <= block.max[1] + 1e-9);
            }
        }
    }

    #[test]
    fn a_ramp_is_closed_down_or_up_to_the_floors_beside_it() {
        for ascent in Side::ALL {
            let (axis, _) = ascent_axis(ascent);
            for flank in grade_walls::flanks(axis) {
                let far = matches!(flank, Side::East | Side::South);
                let across = if far { 12. } else { 10. };
                let pairs = [0, 1, 2].map(|i| [RAMP[i], BESIDE[i]]);
                // Level with every tile, higher at the top, lower everywhere, and
                // crossing the ramp part way along a tile.
                for heights in [[0, 30, 60], [0, 30, 90], [-20, 0, 30], [-10, 20, 50]] {
                    let map = beside_a_ramp(ascent, flank, heights).compile();
                    assert_eq!(map.ramps().len(), 2, "{heights:?}");
                    assert_closed(&map, axis, across, &pairs);
                }
                // Other sizes of cell and elevation.
                let dims = Dimensions {
                    cell_mm: 3000,
                    elevation_mm: 400,
                    ..Dimensions::default()
                };
                let map = beside_a_ramp(ascent, flank, [-10, 20, 50])
                    .edited(&[Edit::SetDimensions(dims)])
                    .unwrap()
                    .compile();
                assert_eq!(map.ramps().len(), 2);
                assert_closed(&map, axis, across * 1.5, &pairs);
                // A ramp that starts beside this one and leads away from it.
                let base = beside_a_ramp(ascent, flank, [0, 30, 30]);
                let mut away = base.floors()[&BESIDE[1]].neighbor(flank).unwrap();
                away.level = Elevation::from_tenths(60).unwrap();
                let map = base
                    .edited(&[
                        Edit::Paint(NodeId(7), away),
                        Edit::SetSmoothUphill(BESIDE[1], true),
                    ])
                    .unwrap()
                    .compile();
                assert_eq!(map.ramps().len(), 3);
                assert_closed(&map, axis, across, &pairs);
                // A steeper ramp beside it from the same floor, then an equal one.
                let map = beside_a_ramp(ascent, flank, [0, 60, 90])
                    .edited(&[
                        Edit::SetSmoothUphill(RAMP[1], false),
                        Edit::SetSmoothUphill(BESIDE[0], true),
                    ])
                    .unwrap()
                    .compile();
                assert_eq!(map.ramps().len(), 2);
                assert_closed(&map, axis, across, &pairs);
                let map = beside_a_ramp(ascent, flank, [0, 30, 60])
                    .edited(&[
                        Edit::SetSmoothUphill(BESIDE[0], true),
                        Edit::SetSmoothUphill(BESIDE[1], true),
                    ])
                    .unwrap()
                    .compile();
                assert_eq!(map.ramps().len(), 4);
                assert!(collect(&map).is_empty());
            }
        }
    }

    /// Ramps up around one corner, each floor 0.3 above the last. Numbered from the top
    /// if `falling`, and then with a door on the second ramp.
    fn around_a_corner(count: usize, back: bool, falling: bool) -> CompiledMap {
        let ring = [[0, 0], [1, 0], [1, 1], [0, 1]];
        let id = |i: usize| NodeId(if falling { count - i } else { i + 1 } as u64);
        let mut edits: Vec<_> = (0..count)
            .map(|i| {
                let [x, z] = ring[if back { (4 - i % 4) % 4 } else { i % 4 }];
                let level = Elevation::from_tenths(30 * i as i32).unwrap();
                Edit::Paint(id(i), Cell { x, z, level })
            })
            .collect();
        edits.extend((1..count).map(|i| Edit::SetFinish(id(i - 1), id(i), Finish::Ramp)));
        if falling {
            let door = Boundary {
                id: BoundaryId(1),
                kind: BoundaryKind::Door,
            };
            edits.push(Edit::SetBoundary(id(1), Side::South, door));
        }
        Dungeon::default().edited(&edits).unwrap().compile()
    }

    #[test]
    fn a_face_closes_each_ramp_at_the_corner_it_winds_around() {
        for (back, falling) in [(false, false), (true, false), (false, true)] {
            // Short of a full turn, the floors meet there and there is nothing to close.
            assert!(collect(&around_a_corner(4, back, falling)).is_empty());
            for count in [5, 9] {
                let map = around_a_corner(count, back, falling);
                assert_eq!(map.ramps().len(), count - 1);
                let fronts = collect(&map);
                assert_eq!(fronts.len(), count - 1);
                for ramp in map.ramps().values() {
                    // A triangle from the middle of the shared side to the corner, 0.75 m high
                    // there: from the lower floor's height to the upper one's.
                    let axis = 2 - ascent_axis(ramp.ascent).0;
                    let lower = map.floors()[&ramp.from].level;
                    let middle = map.dimensions().height(lower) + 0.375;
                    let found: Vec<_> = fronts
                        .iter()
                        .filter(|(block, ..)| (block.min[1] - middle + 0.375).abs() < 1e-9)
                        .collect();
                    let [(block, foot, crest)] = found[..] else {
                        panic!("{} faces on the ramp from {lower:?}", found.len());
                    };
                    assert_eq!([block.min[2 - axis], block.max[2 - axis]], [2.; 2]);
                    let outer = [1_f64, 3.][usize::from(block.min[axis] == 2.)];
                    let ends = [block.min[axis], block.max[axis]];
                    assert_eq!(ends, [outer.min(2.), outer.max(2.)]);
                    for (station, half) in [(outer, 0.), ((outer + 2.) / 2., 0.1875), (2., 0.375)] {
                        let drawn = [foot, crest].map(|plane| plane.height_at(station));
                        for (drawn, y) in drawn.into_iter().zip([middle - half, middle + half]) {
                            assert!((drawn - y).abs() < 1e-9, "{drawn}, not {y}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_face_at_that_corner_is_teal_with_floor_above_and_below_it() {
        let (size, eye) = ([344, 240], [0.2, 0.9, 1.]);
        let focal = 172. / 40_f64.to_radians().tan();
        let image = render(
            &around_a_corner(5, false, false),
            eye,
            std::f64::consts::FRAC_PI_2,
            size,
        );
        // Looking east up the first ramp, at a point of its upper side with the second floor.
        let color = |y: f64, z: f64| {
            let (column, row) = (z - eye[2], y - eye[1]);
            let [column, row] = [172. + focal * column / 1.8, 120. - focal * row / 1.8];
            image.pixels[row as usize * size[0] + column as usize]
        };
        let teal = |c: Color32| c.g() > c.r() + 50 && c.b() > c.r() + 50;
        for i in 0..10 {
            let away = 0.1 + 0.09 * f64::from(i);
            // From the middle of the side to the corner, one floor falls and the other rises
            // by 0.375 m.
            for (y, face) in [
                (0.375 - 0.375 * away - 0.04, false),
                (0.375 - 0.3 * away, true),
                (0.375 + 0.3 * away, true),
                (0.375 + 0.375 * away + 0.04, false),
            ] {
                let seen = color(y, 1. + away);
                assert_eq!(teal(seen), face, "{away} {y} {seen:?}");
                assert_ne!(seen, VOID);
            }
            assert!(!teal(color(0.375, 1. - away)));
        }
    }

    #[test]
    fn only_one_floor_within_a_step_closes_a_ramps_side() {
        let base = beside_a_ramp(Side::North, Side::West, [0, 20, 60]);
        let side = |id: NodeId, side, kind| {
            let id = (id, BoundaryId(id.0));
            Edit::SetBoundary(id.0, side, Boundary { id: id.1, kind })
        };
        let count = |edits: &[Edit]| collect(&base.edited(edits).unwrap().compile()).len();
        // Half of the first tile, three pieces of the middle, where the floors
        // cross, and half of the last. Each face has its own elevation.
        assert_eq!(count(&[]), 5);
        for (id, face) in [(RAMP[1], Side::West), (BESIDE[1], Side::East)] {
            for kind in [
                BoundaryKind::Door,
                BoundaryKind::Wall,
                BoundaryKind::Opening,
            ] {
                assert_eq!(count(&[side(id, face, kind)]), 5, "{kind:?} {face:?}");
            }
        }
        // Out of reach above or below, as under a bridge, or nothing there.
        for tenths in [-80, 110] {
            let mut cell = base.floors()[&BESIDE[1]];
            cell.level = Elevation::from_tenths(tenths).unwrap();
            assert_eq!(count(&[Edit::Move(BESIDE[1], cell)]), 2, "{tenths}");
        }
        assert_eq!(count(&[Edit::Erase(BESIDE[1])]), 2);
        // A floor above both changes nothing.
        let mut above = base.floors()[&BESIDE[2]];
        above.level = Elevation::from_tenths(120).unwrap();
        assert_eq!(count(&[Edit::Paint(NodeId(7), above)]), 5);
        // With a floor below the ramp's top, that side is open.
        let mut low = base.floors()[&BESIDE[2]];
        low.level = Elevation::from_tenths(10).unwrap();
        assert_eq!(count(&[Edit::Move(BESIDE[2], low)]), 6);
        let mut under = base.floors()[&RAMP[2]];
        under.level = Elevation::from_tenths(-50).unwrap();
        assert_eq!(
            count(&[Edit::Move(BESIDE[2], low), Edit::Paint(NodeId(7), under)]),
            4
        );
        // With walls all along the side, the same places are closed.
        let walls = BESIDE.map(|id| side(id, Side::East, BoundaryKind::Wall));
        let map = base.edited(&walls).unwrap().compile();
        assert!(!map
            .links()
            .contains_key(&LinkId::Neighbor(RAMP[1], BESIDE[1])));
        assert_eq!(map.ramps().len(), 2);
        assert_closed(&map, 2, 10., &[[RAMP[1], BESIDE[1]]]);
        // A room further down is covered, as an ordinary step covers a cellar.
        let mut room = base.floors()[&BESIDE[2]];
        room.level = Elevation::from_tenths(-40).unwrap();
        assert_eq!(count(&[Edit::Paint(NodeId(7), room)]), 5);
        // Of two floors behind walls, the lower one is joined to the ramp if the
        // other is no lower than the ramp's tile.
        let mut near = base.floors()[&BESIDE[1]];
        near.level = Elevation::from_tenths(30).unwrap();
        let id = NodeId(7);
        let more = [
            walls[1].clone(),
            Edit::Paint(id, near),
            side(id, Side::East, BoundaryKind::Wall),
        ];
        let map = base.edited(&more).unwrap().compile();
        assert_eq!(map.floor_beside_ramp(RAMP[1], Side::West), Some(BESIDE[1]));
        assert_closed(&map, 2, 10., &[[RAMP[1], BESIDE[1]]]);
    }

    #[test]
    fn a_ramps_side_is_teal_up_to_its_slope_and_no_further() {
        let map = beside_a_ramp(Side::East, Side::South, [0, 0, 0]).compile();
        assert_eq!(map.ramps().len(), 2);
        let (size, eye) = ([344, 194], [13., 1.25, 17.]);
        let focal = 172. / 40_f64.to_radians().tan();
        for pitch in [0_f64, -0.2] {
            let image = render_look(&map, eye, 0., pitch, size, size);
            let teal = |x: f64, y: f64| {
                // Looking north at the ramp's side, five meters away.
                let (up, sin, cos) = (y - eye[1], pitch.sin(), pitch.cos());
                let depth = up * sin + 5. * cos;
                let column = 172. + focal * (x - eye[0]) / depth;
                let row = 97. - focal * (up * cos - 5. * sin) / depth;
                let color = image.pixels[row as usize * size[0] + column as usize];
                color.g() > color.r() + 50 && color.b() > color.r() + 50
            };
            for i in 0..=12 {
                // It climbs from 0 to 1.5 m between x = 11 and x = 15.
                let x = 11.8 + 0.25 * f64::from(i);
                let slope = (x - 11.) * 0.375;
                assert!(teal(x, slope - 0.08), "{pitch} {x}");
                assert!(teal(x, 0.08), "{pitch} {x}");
                assert!(!teal(x, slope + 0.08), "{pitch} {x}");
            }
        }
    }

    #[test]
    fn no_background_shows_beside_a_ramp_or_on_a_step() {
        let size = [344, 194];
        let look = |map: &CompiledMap, eye, yaw, pitch| {
            let image = render_look(map, eye, yaw, pitch, size, size);
            // Below the horizon of a level look, every ray ends on a floor or a front.
            image.pixels[size[0] * (size[1] / 2 + 12)..]
                .iter()
                .filter(|&&color| color == VOID)
                .count()
        };
        let wide = |extra: &[Edit]| {
            let mut edits = Vec::new();
            for z in 0..6 {
                for x in 0..3 {
                    let tenths = if z < 2 { 40 } else { 0 };
                    let level = Elevation::from_tenths(tenths).unwrap();
                    let id = NodeId((z * 3 + x + 1) as u64);
                    edits.push(Edit::Paint(id, Cell { x, z, level }));
                }
            }
            edits.extend_from_slice(extra);
            super::super::enclosed_fixture(Dungeon::default().edited(&edits).unwrap()).compile()
        };
        let side = |id, side, kind| {
            let id = (NodeId(id), BoundaryId(1));
            Edit::SetBoundary(id.0, side, Boundary { id: id.1, kind })
        };
        let door = |id, face| side(id, face, BoundaryKind::Door);
        for map in [
            wide(&[door(5, Side::South)]),
            wide(&[door(8, Side::North)]),
            wide(&[side(5, Side::South, BoundaryKind::Wall)]),
            wide(&[side(5, Side::South, BoundaryKind::Opening)]),
            // The middle of the step as a ramp: lower than the floors at its top,
            // higher than those at its foot.
            wide(&[Edit::SetSmoothUphill(NodeId(8), true)]),
            // A step up to the foot of a ramp as wide as the room.
            wide(&[0, 1, 2, 3, 4, 5].map(|i| {
                let id = NodeId(7 + i % 3);
                if i < 3 {
                    Edit::Move(id, Cell::new(i as i32, 2, 2))
                } else {
                    Edit::SetSmoothUphill(id, true)
                }
            })),
        ] {
            for pitch in [0., -0.2] {
                for (eye, yaw) in [
                    ([3., 1.25, 9.], 0.),
                    ([3., 1.25, 7.], 0.),
                    ([1., 1.25, 7.], std::f64::consts::FRAC_PI_4),
                    ([1., 2.25, 3.], std::f64::consts::FRAC_PI_2),
                    ([5., 2.25, 3.], -std::f64::consts::FRAC_PI_2),
                ] {
                    assert_eq!(look(&map, eye, yaw, pitch), 0, "{eye:?} {yaw} {pitch}");
                }
            }
        }
    }
}
