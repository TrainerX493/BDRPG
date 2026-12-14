//! Presentation only: pitch the paired full generated crests of an isolated grade.
use super::{ascent_axis, Plane};
use bdrpg::dungeon::NodeId;
use bdrpg::navigation::{Block, CompiledMap, LinkId, StairFlight, Travel, Traversal};
use bdrpg::spatial::{Cell, Edge, Side};
use std::collections::{BTreeMap, HashMap};

type Columns = HashMap<(i32, i32), Option<NodeId>>;
type Trims = BTreeMap<Edge, Vec<(Block, Option<Plane>)>>;

pub(super) fn trims(map: &CompiledMap, flights: &[&StairFlight]) -> Trims {
    let mut trims = Trims::new();
    if map.generated_walls().is_empty()
        || (map.smooth_runs().is_empty()
            && (map.step_risers().is_empty() || !map.floors().values().any(fractional)))
    {
        return trims;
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
            let flanks = if axis == 0 {
                [Side::North, Side::South]
            } else {
                [Side::West, Side::East]
            };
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
                        .all(|side| !authored(map, cell.edge(side)))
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
            for flank in flanks {
                let a = map.generated_walls()[&cell.edge(flank)];
                let b = map.generated_walls()[&end_cell.edge(flank)];
                let mut p = low;
                let mut q = high;
                (p[1], q[1]) = (a.max[1], b.max[1]);
                let crest = Plane::through(axis, p, q);
                for &node in &nodes {
                    let edge = map.floors()[&node].edge(flank);
                    let block = map.generated_walls()[&edge];
                    let mut pitched = block;
                    let mut parts =
                        Vec::with_capacity(if node == start || node == end { 2 } else { 1 });
                    if node == start || node == end {
                        let mut stub = block;
                        let start = node == start;
                        let split = if start { low[axis] } else { high[axis] };
                        if start == positive {
                            stub.max[axis] = split;
                            pitched.min[axis] = split;
                        } else {
                            stub.min[axis] = split;
                            pitched.max[axis] = split;
                        }
                        parts.push((stub, None));
                    }
                    pitched.max[1] = crest.height_at(if positive {
                        pitched.max[axis]
                    } else {
                        pitched.min[axis]
                    });
                    parts.push((pitched, Some(crest)));
                    trims.insert(edge, parts);
                }
            }
        }
    }
    trims
}

fn fractional(cell: &Cell) -> bool {
    cell.level.tenths() % 10 != 0
}

fn neighbor(cell: Cell, side: Side) -> Option<(i32, i32)> {
    cell.neighbor(side).map(|other| (other.x, other.z))
}

fn authored(map: &CompiledMap, edge: Edge) -> bool {
    map.boundaries()
        .binary_search_by_key(&edge, |plan| plan.edge)
        .is_ok()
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
