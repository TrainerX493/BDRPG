//! Presentation only: the drawn shape of walls beside sloped floors. The boxes
//! that collision, clearance and saved maps use never change.
use super::{ascent_axis, Plane, Profile};
use bdrpg::dungeon::{BoundaryKind, NodeId};
use bdrpg::navigation::{Block, CompiledMap, LinkId, PlanBoundary, Travel, Traversal};
use bdrpg::spatial::{Cell, Edge, Side};
use std::collections::{BTreeMap, HashMap};

type Columns = HashMap<(i32, i32), Option<NodeId>>;
pub(super) type Slopes = BTreeMap<Edge, Slope>;

pub(super) type SlopedFloors = std::collections::BTreeSet<NodeId>;

/// Meters gained from the middle of a wall to its low-coordinate and
/// high-coordinate ends. Zero keeps that half level.
pub(super) type Rises = [f64; 2];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Slope {
    foot: Rises,
    crest: Rises,
}

/// Draw one wall or door from its compiled blocks, following any slope.
pub(super) fn draw(
    map: &CompiledMap,
    slopes: &Slopes,
    edge: Edge,
    blocks: &[Block],
    mut project: impl FnMut(Block, Option<Profile>),
) {
    let Some(slope) = slopes.get(&edge) else {
        for &block in blocks {
            project(block, None);
        }
        return;
    };
    let [start, end] = edge.endpoints();
    let axis = if start[0] == end[0] { 2 } else { 0 };
    let i = axis / 2;
    let cell = map.dimensions().cell_meters();
    let middle = (start[i] + end[i]) as f64 * cell * 0.5;
    for (piece, &block) in blocks.iter().enumerate() {
        // A door is two jambs, then the lintel if it has one. Its head stays level.
        let foot = if piece == 2 { [0.; 2] } else { slope.foot };
        let plane = |height, rises: Rises, half: usize| Plane {
            axis,
            start: middle,
            height,
            grade: rises[half] * if half == 0 { -2. } else { 2. } / cell,
        };
        let halves = [0, 1].map(|half| {
            (
                plane(block.min[1], foot, half),
                plane(block.max[1], slope.crest, half),
            )
        });
        // One straight piece needs no joint in the middle.
        let straight =
            halves[0].0.grade == halves[1].0.grade && halves[0].1.grade == halves[1].1.grade;
        for (half, (foot, crest)) in halves.into_iter().enumerate() {
            let mut part = block;
            if straight {
                if half == 1 {
                    break;
                }
            } else if half == 0 {
                part.max[axis] = part.max[axis].min(middle);
            } else {
                part.min[axis] = part.min[axis].max(middle);
            }
            let ends = [part.min[axis], part.max[axis]];
            if ends[0] >= ends[1] {
                continue;
            }
            // The planes cut the wall out of the smallest box that holds it.
            part.min[1] = foot.height_at(ends[0]).min(foot.height_at(ends[1]));
            part.max[1] = crest.height_at(ends[0]).max(crest.height_at(ends[1]));
            project(part, Some(Profile::Wall { foot, crest }));
        }
    }
}

pub(super) fn flanks(axis: usize) -> [Side; 2] {
    if axis == 0 {
        [Side::North, Side::South]
    } else {
        [Side::West, Side::East]
    }
}

/// Every wall and door within reach of the eye, in meters, with a shape other
/// than its compiled box. Walls farther away may be left out.
pub(super) fn slopes(map: &CompiledMap, eye: [f64; 3], reach: f64) -> Slopes {
    let mut slopes = ramp_sides(map, eye, reach);
    stepped_crests(map, &mut slopes);
    slopes
}

/// Every floor that a ramp slopes, close enough for the eye to see a wall or a
/// floor beside it.
pub(super) fn sloped_floors(map: &CompiledMap, eye: [f64; 3], reach: f64) -> SlopedFloors {
    let dims = map.dimensions();
    // Two more cells keep both floors of every edge within reach.
    let reach = reach + 2. * dims.cell_meters();
    let mut floors = SlopedFloors::new();
    for ramp in map.ramps().values() {
        let Block { min, max } = ramp.bounds;
        if [0, 2]
            .into_iter()
            .any(|axis| min[axis] > eye[axis] + reach || max[axis] < eye[axis] - reach)
        {
            continue;
        }
        floors.extend([ramp.from, ramp.to]);
    }
    floors
}

/// Walls along a ramp normally keep their full height above the drawn floor.
/// A shortened compiled wall instead keeps its flat cap and may reach down
/// to the drawn floor, never raising its foot above the compiled base.
fn ramp_sides(map: &CompiledMap, eye: [f64; 3], reach: f64) -> Slopes {
    let mut slopes = Slopes::new();
    if map.ramps().is_empty() || map.boundaries().is_empty() {
        return slopes;
    }
    let dims = map.dimensions();
    let floors = sloped_floors(map, eye, reach);
    // Look up only the columns beside these walls, in one pass over the floors.
    let mut walls = Vec::new();
    let mut columns = HashMap::<_, Vec<(NodeId, Cell)>>::new();
    for &id in &floors {
        let cell = map.floors()[&id];
        for side in Side::ALL {
            let Some(own) = map.side_rises(id, side) else {
                continue;
            };
            let edge = cell.edge(side);
            let (doorway, shortened) = match boundary(map, edge) {
                Some(plan) if plan.boundary.kind == BoundaryKind::Opening => continue,
                Some(plan) => {
                    // Compare the compiled top with the nominal height using
                    // the same integer tenths of a millimeter and two metric
                    // divisions as the compiler. Equal tops stay unshortened.
                    let nominal_mm10 = i64::from(edge.level().tenths())
                        * i64::from(dims.elevation_mm)
                        + i64::from(dims.wall_height_mm) * 10;
                    let nominal = nominal_mm10 as f64 / 10. / 1000.;
                    let shortened = plan
                        .blocks
                        .first()
                        .is_some_and(|block| block.max[1] < nominal);
                    (doorway_top(plan), shortened)
                }
                None => continue,
            };
            let beside = neighbor(cell, side);
            for key in [Some((cell.x, cell.z)), beside].into_iter().flatten() {
                columns.entry(key).or_default();
            }
            walls.push((id, edge, beside, side, own, doorway, shortened));
        }
    }
    for (&id, &cell) in map.floors().iter() {
        if let Some(column) = columns.get_mut(&(cell.x, cell.z)) {
            column.push((id, cell));
        }
    }
    let wall_height = f64::from(dims.wall_height_mm) / 1000.;
    // Along a crossing ramp, the wall takes up this last share of the rise.
    let thickness_share = f64::from(dims.wall_thickness_mm) / f64::from(dims.cell_mm);
    let door_share = f64::from(dims.door_width_mm) / f64::from(dims.cell_mm);
    for (id, edge, beside, side, own, doorway, shortened) in walls {
        let cell = map.floors()[&id];
        let own_column = columns[&(cell.x, cell.z)].as_slice();
        let far_column = beside.map_or(&[][..], |key| columns[&key].as_slice());
        let far = far_column
            .iter()
            .find(|(_, other)| other.level == cell.level)
            .map(|&(other, _)| map.side_rises(other, side.opposite()).unwrap_or_default());
        let mut slope = Slope {
            foot: own,
            crest: own,
        };
        if let Some(far) = far {
            // One wall serves both floors. Reach down to the lower one and keep
            // the full height above the higher one.
            for half in 0..2 {
                slope.foot[half] = own[half].min(far[half]);
                slope.crest[half] = own[half].max(far[half]);
            }
        } else if !far_column.is_empty() {
            // Seen from a floor beside the ramp at another level, a rising foot
            // would open a gap that the plain box covers.
            slope.foot = own.map(|rise| rise.min(0.));
        }
        if shortened {
            // Preserve a ramp's lowered foot so no daylight opens above it.
            // Clamp an upward half to the compiled base and keep every
            // compiled jamb/lintel and wall top flat at its actual cap.
            slope.foot = slope.foot.map(|rise| rise.min(0.));
            slope.crest = [0.; 2];
            slopes.insert(edge, slope);
            continue;
        }
        let base = dims.height(cell.level);
        for (half, rise) in slope.crest.iter_mut().enumerate() {
            // Never push the top through a floor above that it doesn't reach now.
            let pierces = *rise > 0.
                && [
                    (own_column, true, side),
                    (far_column, far.is_some(), side.opposite()),
                ]
                .into_iter()
                .any(|(column, room, face)| {
                    column.iter().any(|&(other, above)| {
                        let height = dims.height(above.level) - base;
                        if height <= 0. {
                            return false;
                        }
                        let [a, middle, b] = map.side_profile(other, face);
                        let flank = flanks(ascent_axis(face).0)[half];
                        let roof = Roof {
                            height,
                            middle,
                            corner: [a, b][half],
                            flank: map.side_profile(other, flank)[1],
                        };
                        roof.is_pierced(wall_height, *rise, room, thickness_share)
                    })
                });
            // Nor cut down into a doorway.
            let beside_door = base + wall_height + *rise * door_share;
            let cuts = doorway.is_some_and(|top| beside_door <= top + 1e-9);
            if pierces || cuts {
                *rise = 0.;
            }
        }
        slopes.insert(edge, slope);
    }
    slopes
}

struct Roof {
    height: f64,
    middle: f64,
    corner: f64,
    flank: f64,
}

impl Roof {
    fn is_pierced(&self, level: f64, rise: f64, room: bool, thickness: f64) -> bool {
        let inner = 1. - thickness;
        // Height differences are linear on each triangle. The wall strip has four
        // corners plus the point where its inner face crosses the diagonal.
        let points = [
            (0., self.middle),
            (0., inner * self.middle),
            (inner, inner * self.corner),
            (1., inner * self.corner + thickness * self.flank),
            (1., self.corner),
        ];
        let below = |roof: f64, top: f64| self.height + roof < top - 1e-9;
        // A terrace entirely below the existing crest on the far side isn't a roof.
        (room || points.iter().any(|&(_, y)| !below(y, level)))
            && points.iter().any(|&(t, y)| below(y, level + t * rise))
    }
}

/// The straight wall tops beside an isolated, evenly stepped fractional grade.
/// The feet stay on the level treads.
fn stepped_crests(map: &CompiledMap, slopes: &mut Slopes) {
    if map.boundaries().is_empty()
        || (map.smooth_runs().is_empty()
            && (map.step_risers().is_empty() || !map.floors().values().any(fractional)))
    {
        return;
    }
    let mut columns = Columns::new();
    for (&node, cell) in map.floors().iter() {
        columns
            .entry((cell.x, cell.z))
            .and_modify(|found| *found = None)
            .or_insert(Some(node));
    }
    for (&start, &cell) in map.floors().iter() {
        if columns[&(cell.x, cell.z)] != Some(start) {
            continue;
        }
        for side in Side::ALL {
            let Some((next, pitch)) = rise(map, &columns, start, side) else {
                continue;
            };
            let back = side.opposite();
            // Only process the low end of a run, not each suffix of the same contour.
            if neighbor(cell, back)
                .and_then(|key| columns.get(&key).copied().flatten())
                .and_then(|previous| rise(map, &columns, previous, side))
                .is_some()
            {
                continue;
            }
            let mut nodes = vec![start, next];
            let mut end = next;
            while let Some((next, rise)) = rise(map, &columns, end, side) {
                if rise != pitch {
                    break;
                }
                nodes.push(next);
                end = next;
            }
            if !nodes.iter().any(|node| fractional(&map.floors()[node]))
                && !nodes
                    .windows(2)
                    .any(|pair| map.ramps().contains_key(&(pair[0], pair[1])))
            {
                continue;
            }
            let (axis, positive) = ascent_axis(side);
            let flanks = flanks(axis);
            let outside_clear = |cell| {
                flanks.into_iter().all(|flank| {
                    neighbor(cell, flank).is_none_or(|key| !columns.contains_key(&key))
                })
            };
            // A straight visual crest requires actual walls on both isolated
            // flanks. A Wall cap is harmless at an exposed end, but a boundary
            // at a connection (even an explicit Opening) or a Door at an end
            // rules out this isolated-wall trim.
            if !nodes.iter().all(|node| {
                let cell = map.floors()[node];
                outside_clear(cell)
                    && flanks.into_iter().all(|flank| {
                        boundary(map, cell.edge(flank))
                            .is_some_and(|plan| plan.boundary.kind == BoundaryKind::Wall)
                    })
                    && [side, back].into_iter().all(|along| {
                        boundary(map, cell.edge(along)).is_none_or(|plan| {
                            plan.boundary.kind == BoundaryKind::Wall
                                && neighbor(cell, along)
                                    .is_none_or(|key| !columns.contains_key(&key))
                        })
                    })
            }) {
                continue;
            }
            let end_cell = map.floors()[&end];
            let apron_clear = |cell: Cell, toward| match neighbor(cell, toward)
                .and_then(|key| columns.get(&key))
            {
                None => true,
                Some(Some(id)) => {
                    let adjacent = map.floors()[id];
                    adjacent.level == cell.level && outside_clear(adjacent)
                }
                Some(None) => false,
            };
            if !apron_clear(cell, back) || !apron_clear(end_cell, side) {
                continue;
            }
            let dims = map.dimensions();
            let foot = dims.height(cell.level);
            // Keep even the physical *bottoms* at their original height. If the
            // desired crest would come below one, it isn't a safe visual trim.
            if dims.height(map.floors()[&next].level) - foot
                >= 2.0 * f64::from(dims.wall_height_mm) / 1000.0
            {
                continue;
            }
            let half = (dims.height(map.floors()[&next].level) - foot) * 0.5;
            for flank in flanks {
                for &node in &nodes {
                    let edge = map.floors()[&node].edge(flank);
                    let crest = &mut slopes.entry(edge).or_default().crest;
                    if node != start {
                        crest[usize::from(!positive)] = -half;
                    }
                    if node != end {
                        crest[usize::from(positive)] = half;
                    }
                }
            }
        }
    }
}

fn fractional(cell: &Cell) -> bool {
    cell.level.tenths() % 10 != 0
}

fn neighbor(cell: Cell, side: Side) -> Option<(i32, i32)> {
    cell.neighbor(side).map(|other| (other.x, other.z))
}

fn boundary(map: &CompiledMap, edge: Edge) -> Option<&PlanBoundary> {
    let plans = map.boundaries();
    let index = plans.binary_search_by_key(&edge, |plan| plan.edge).ok()?;
    Some(&plans[index])
}

/// Where a door's compiled opening ends: at its lintel, or without one at the jambs' tops.
fn doorway_top(plan: &PlanBoundary) -> Option<f64> {
    match plan.blocks[..] {
        [_, _, lintel] => Some(lintel.min[1]),
        [jamb, _] => Some(jamb.max[1]),
        _ => None,
    }
}

fn rise(map: &CompiledMap, columns: &Columns, from: NodeId, side: Side) -> Option<(NodeId, i32)> {
    let cell = map.floors()[&from];
    let to = columns.get(&neighbor(cell, side)?)?.as_ref().copied()?;
    let other = map.floors()[&to];
    let pitch = other.level.tenths() - cell.level.tenths();
    (pitch > 0
        && [LinkId::Neighbor(from, to), LinkId::Neighbor(to, from)]
            .into_iter()
            .all(|link| {
                map.links()
                    .get(&link)
                    .is_some_and(|link| link.travel == Travel::Walk)
                    && map.traversal(link) == Some(&Traversal::Walk)
            }))
    .then_some((to, pitch))
}
