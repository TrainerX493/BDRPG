//! Presentation only: the drawn shape of walls beside sloped floors. The boxes
//! that collision, clearance and saved maps use never change.
use super::{ascent_axis, Plane, Profile};
use bdrpg::dungeon::{BoundaryKind, NodeId};
use bdrpg::navigation::{Block, CompiledMap, LinkId, Ramp, StairFlight, Travel, Traversal};
use bdrpg::spatial::{Cell, Edge, Side};
use std::collections::{BTreeMap, HashMap};

type Columns = HashMap<(i32, i32), Option<NodeId>>;
pub(super) type Slopes = BTreeMap<Edge, Slope>;

/// Each floor's ramp axis and rises, for floors with a ramp on either side.
pub(super) type SlopedFloors = BTreeMap<NodeId, (usize, Rises)>;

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
        // A door is two jambs, then the lintel. Its head stays level.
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
pub(super) fn slopes(
    map: &CompiledMap,
    flights: &[&StairFlight],
    eye: [f64; 3],
    reach: f64,
) -> Slopes {
    let mut slopes = ramp_sides(map, flights, eye, reach);
    stepped_crests(map, flights, &mut slopes);
    slopes
}

/// The ramps close enough for the eye to see a wall or a floor beside them.
fn ramps_within(map: &CompiledMap, eye: [f64; 3], reach: f64) -> impl Iterator<Item = &Ramp> {
    // Two more cells keep both floors of every edge within reach.
    let reach = reach + 2. * map.dimensions().cell_meters();
    map.ramps().values().filter(move |ramp| {
        let Block { min, max } = ramp.bounds;
        [0, 2]
            .into_iter()
            .all(|axis| min[axis] <= eye[axis] + reach && max[axis] >= eye[axis] - reach)
    })
}

/// Note a ramp's rise between its tiles' centers, in meters, on both tiles.
fn add_rises(floors: &mut SlopedFloors, ramp: &Ramp, ends: [[f64; 3]; 2]) {
    let (axis, positive) = ascent_axis(ramp.ascent);
    let half = (ends[1][1] - ends[0][1]) * 0.5;
    // A tile has ramps on one axis at most; crossing ones aren't inferred.
    floors.entry(ramp.from).or_insert((axis, [0.; 2])).1[usize::from(positive)] = half;
    floors.entry(ramp.to).or_insert((axis, [0.; 2])).1[usize::from(!positive)] = -half;
}

/// Every floor within reach that a ramp slopes.
pub(super) fn sloped_floors(map: &CompiledMap, eye: [f64; 3], reach: f64) -> SlopedFloors {
    let mut floors = SlopedFloors::new();
    for ramp in ramps_within(map, eye, reach) {
        let ends = [ramp.from, ramp.to].map(|id| map.dimensions().center(map.floors()[&id]));
        add_rises(&mut floors, ramp, ends);
    }
    floors
}

/// Walls along a ramp stand on the drawn floor and keep their full height
/// above it, so foot and top share its pitch.
fn ramp_sides(map: &CompiledMap, flights: &[&StairFlight], eye: [f64; 3], reach: f64) -> Slopes {
    let mut slopes = Slopes::new();
    if map.ramps().is_empty() || (map.boundaries().is_empty() && map.generated_walls().is_empty()) {
        return slopes;
    }
    let dims = map.dimensions();
    let mut floors = SlopedFloors::new();
    // Walls beside a legacy flight keep their boxes, but the ramps there are
    // still drawn, so they still count as roofs.
    let mut roofs = SlopedFloors::new();
    for ramp in ramps_within(map, eye, reach) {
        let ends = [ramp.from, ramp.to].map(|id| dims.center(map.floors()[&id]));
        add_rises(&mut roofs, ramp, ends);
        if !overlaps_flight(ends[0], ends[1], dims.cell_meters(), flights) {
            add_rises(&mut floors, ramp, ends);
        }
    }
    // Look up only the columns beside these walls, in one pass over the floors.
    let mut walls = Vec::new();
    let mut columns = HashMap::<_, Vec<(NodeId, Cell)>>::new();
    for (&id, &(axis, _)) in &floors {
        let cell = map.floors()[&id];
        for (flank, side) in flanks(axis).into_iter().enumerate() {
            let edge = cell.edge(side);
            let door = match boundary(map, edge) {
                Some(BoundaryKind::Opening) => continue,
                Some(kind) => kind == BoundaryKind::Door,
                None if map.generated_walls().contains_key(&edge) => false,
                None => continue,
            };
            let beside = neighbor(cell, side);
            for key in [Some((cell.x, cell.z)), beside].into_iter().flatten() {
                columns.entry(key).or_default();
            }
            walls.push((id, edge, beside, flank, door));
        }
    }
    for (&id, &cell) in map.floors().iter() {
        if let Some(column) = columns.get_mut(&(cell.x, cell.z)) {
            column.push((id, cell));
        }
    }
    let wall_height = f64::from(dims.wall_height_mm) / 1000.;
    let door_height = f64::from(dims.door_height_mm) / 1000.;
    // Along a crossing ramp, the wall takes up this last share of the rise.
    let thickness_share = f64::from(dims.wall_thickness_mm) / f64::from(dims.cell_mm);
    let door_share = f64::from(dims.door_width_mm) / f64::from(dims.cell_mm);
    for (id, edge, beside, flank, door) in walls {
        let cell = map.floors()[&id];
        let (axis, own) = floors[&id];
        let rises = |other: NodeId| match floors.get(&other) {
            Some(&(other_axis, rises)) if other_axis == axis => rises,
            // A wall at the end of a ramp stands on that ramp's level landing.
            _ => [0.; 2],
        };
        let own_column = columns[&(cell.x, cell.z)].as_slice();
        let far_column = beside.map_or(&[][..], |key| columns[&key].as_slice());
        let far = far_column
            .iter()
            .find(|(_, other)| other.level == cell.level)
            .map(|&(other, _)| rises(other));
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
        let base = dims.height(cell.level);
        for (half, rise) in slope.crest.iter_mut().enumerate() {
            // Never push the top through a floor above that it doesn't reach now.
            let pierces = *rise > 0.
                && [
                    (own_column, true, flank),
                    (far_column, far.is_some(), 1 - flank),
                ]
                .into_iter()
                .any(|(column, room, face)| {
                    column.iter().any(|&(other, above)| {
                        let height = dims.height(above.level) - base;
                        let roof = match roofs.get(&other) {
                            Some(&(other_axis, rises)) if other_axis == axis => {
                                let end = height + rises[half];
                                Roof {
                                    middle: height,
                                    end,
                                    highest: height.max(end),
                                }
                            }
                            // A crossing ramp is as high all along this wall.
                            Some(&(_, rises)) => {
                                let rise = rises[face];
                                Roof::level(height + rise - rise.max(0.) * thickness_share)
                            }
                            None => Roof::level(height),
                        };
                        height > 0. && roof.is_pierced(wall_height, *rise, room)
                    })
                });
            // Nor cut down into a doorway.
            let cuts = door && wall_height + *rise * door_share <= door_height;
            if pierces || cuts {
                *rise = 0.;
            }
        }
        slopes.insert(edge, slope);
    }
    slopes
}

/// Heights of a floor above half of a wall, from the wall's base. A roof that
/// crosses the wall counts at its lowest point over the wall's thickness.
struct Roof {
    middle: f64,
    end: f64,
    highest: f64,
}

impl Roof {
    fn level(height: f64) -> Self {
        Self {
            middle: height,
            end: height,
            highest: height,
        }
    }

    /// Would raising the end of a level wall top push it through this floor,
    /// or farther through it? Unless the floor covers a room at the wall's own
    /// elevation, one that stays part way up the wall is a terrace, not a roof.
    fn is_pierced(&self, level: f64, rise: f64, room: bool) -> bool {
        let below = |roof: f64, top: f64| roof < top - 1e-9;
        (below(self.middle, level) || below(self.end, level + rise))
            && (room || !below(self.highest, level))
    }
}

/// The straight wall tops beside an isolated, evenly stepped fractional grade.
/// The feet stay on the level treads.
fn stepped_crests(map: &CompiledMap, flights: &[&StairFlight], slopes: &mut Slopes) {
    if map.generated_walls().is_empty()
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
                && !nodes.windows(2).any(|pair| {
                    map.ramps()
                        .get(&pair[0])
                        .is_some_and(|ramp| ramp.to == pair[1])
                })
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
            // Nothing on either level of these flanks, including authored openings,
            // gates or the start/end of another floor at a different height.
            if !nodes.iter().all(|node| {
                let cell = map.floors()[node];
                outside_clear(cell)
                    && Side::ALL
                        .into_iter()
                        .all(|side| boundary(map, cell.edge(side)).is_none())
                    && flanks
                        .into_iter()
                        .all(|flank| map.generated_walls().contains_key(&cell.edge(flank)))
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
            let dims = map.dimensions();
            let (low, high) = (dims.center(cell), dims.center(end_cell));
            if !apron_clear(cell, back)
                || !apron_clear(end_cell, side)
                || overlaps_flight(low, high, dims.cell_meters(), flights)
            {
                continue;
            }
            // Keep even the physical *bottoms* at their original height. If the
            // desired crest would come below one, it isn't a safe visual trim.
            if dims.height(map.floors()[&next].level) - low[1]
                >= 2.0 * f64::from(dims.wall_height_mm) / 1000.0
            {
                continue;
            }
            let half = (dims.height(map.floors()[&next].level) - low[1]) * 0.5;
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

pub(super) fn neighbor(cell: Cell, side: Side) -> Option<(i32, i32)> {
    cell.neighbor(side).map(|other| (other.x, other.z))
}

pub(super) fn boundary(map: &CompiledMap, edge: Edge) -> Option<BoundaryKind> {
    let plans = map.boundaries();
    let index = plans.binary_search_by_key(&edge, |plan| plan.edge).ok()?;
    Some(plans[index].boundary.kind)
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

fn overlaps_flight(low: [f64; 3], high: [f64; 3], cell: f64, flights: &[&StairFlight]) -> bool {
    flights.iter().any(|flight| {
        let start = flight.route[0];
        let end = flight.route[flight.route.len() - 1];
        // Include the width of the full treads plus the cells at the ends and
        // on each side of the grade. A distant flight is irrelevant.
        [0, 2].into_iter().all(|axis| {
            start[axis].min(end[axis]) - cell * 0.5 <= low[axis].max(high[axis]) + cell * 1.5
                && start[axis].max(end[axis]) + cell * 0.5 >= low[axis].min(high[axis]) - cell * 1.5
        })
    })
}
