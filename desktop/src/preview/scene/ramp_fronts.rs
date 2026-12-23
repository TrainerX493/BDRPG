//! Presentation only: the upright faces along the open sides of a ramp, where it
//! is higher or lower than the floor beside it.
use super::grade_walls::{flanks, neighbor, sloped_floors, Rises};
use super::{Plane, Profile};
use bdrpg::dungeon::NodeId;
use bdrpg::navigation::{Block, CompiledMap, LinkId};
use bdrpg::spatial::{Cell, Side};

/// Draw the faces within reach of the eye, in meters. Like the front of a step,
/// each joins two floors close enough to step between, even if a wall stands
/// there or the walk is blocked. Neither side has a second floor like that.
pub(super) fn draw(
    map: &CompiledMap,
    eye: [f64; 3],
    reach: f64,
    mut project: impl FnMut(Block, Profile),
) {
    let sloped = sloped_floors(map, eye, reach);
    for (&id, &(axis, own)) in &sloped {
        let cell = map.floors()[&id];
        for side in flanks(axis) {
            let Some(other) = only_neighbor(map, id, side) else {
                continue;
            };
            let far = match sloped.get(&other) {
                Some(&(other_axis, rises)) if other_axis == axis => {
                    if other < id {
                        continue; // Drawn from the other side.
                    }
                    rises
                }
                _ => [0.; 2],
            };
            let beside = map.floors()[&other];
            if only_neighbor(map, other, side.opposite()) != Some(id) {
                continue;
            }
            faces(
                map,
                cell,
                axis,
                side,
                [(cell, own), (beside, far)],
                &mut project,
            );
        }
    }
}

/// The floor linked across this side, or else the one that only a wall keeps
/// apart, if there is exactly one.
fn only_neighbor(map: &CompiledMap, id: NodeId, side: Side) -> Option<NodeId> {
    let column = neighbor(map.floors()[&id], side)?;
    let there = |to: &NodeId| {
        let cell = map.floors()[to];
        (cell.x, cell.z) == column
    };
    let ends = [NodeId(0), NodeId(u64::MAX)];
    let [first, last] = ends.map(|to| LinkId::Neighbor(id, to));
    let mut linked = map
        .links()
        .range(first..=last)
        .map(|(_, link)| link.to)
        .filter(there);
    if let Some(found) = linked.next() {
        return linked.next().is_none().then_some(found);
    }
    let [first, last] = ends.map(|to| (id, to));
    let mut walled = map
        .walled_steps()
        .range(first..=last)
        .map(|&(_, to)| to)
        .filter(there);
    walled.next().filter(|_| walled.next().is_none())
}

fn faces(
    map: &CompiledMap,
    cell: Cell,
    axis: usize,
    side: Side,
    floors: [(Cell, Rises); 2],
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
        let planes = floors.map(|(floor, rises)| Plane {
            axis,
            start: middle,
            height: dims.height(floor.level),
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
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
    use bdrpg::metrics::Dimensions;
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
        // Two floors to step to on one side: neither owns the gap.
        let mut above = base.floors()[&BESIDE[2]];
        above.level = Elevation::from_tenths(120).unwrap();
        assert_eq!(count(&[Edit::Paint(NodeId(7), above)]), 4);
        // The same from the other side, with a floor below the ramp's top.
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
        // A second floor behind the wall leaves the gap to neither.
        let mut above = base.floors()[&BESIDE[1]];
        above.level = Elevation::from_tenths(95).unwrap();
        let id = NodeId(7);
        let more = [
            walls[1].clone(),
            Edit::Paint(id, above),
            side(id, Side::East, BoundaryKind::Wall),
        ];
        assert_eq!(count(&more), 2);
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
            let mut edits = vec![Edit::SetExteriorWalls(true)];
            for z in 0..6 {
                for x in 0..3 {
                    let tenths = if z < 2 { 40 } else { 0 };
                    let level = Elevation::from_tenths(tenths).unwrap();
                    let id = NodeId((z * 3 + x + 1) as u64);
                    edits.push(Edit::Paint(id, Cell { x, z, level }));
                }
            }
            edits.extend_from_slice(extra);
            Dungeon::default().edited(&edits).unwrap().compile()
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
            // A step up to the foot of a ramp as wide as the room, too high to climb.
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
