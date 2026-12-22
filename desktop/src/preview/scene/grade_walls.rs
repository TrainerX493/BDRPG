//! Presentation only: generated crests and inside ramp-flank contacts.
use super::{ascent_axis, Plane};
use bdrpg::dungeon::{BoundaryKind, NodeId};
use bdrpg::navigation::{Block, CompiledMap, LinkId, Ramp, StairFlight, Travel, Traversal};
use bdrpg::spatial::{Cell, Edge, Side};
use std::collections::{BTreeMap, HashMap, HashSet};

type Columns = HashMap<(i32, i32), Option<NodeId>>;
type Trims = BTreeMap<Edge, Trim>;

pub(super) struct Trim {
    pub(super) parts: Vec<(Block, Option<Plane>)>,
    pub(super) contact: Option<Contact>,
}

#[derive(Clone, Copy)]
pub(super) struct Contact {
    pub(super) bounds: Block,
    pub(super) floor: Plane,
    inside: [f64; 2],
    heights: [f64; 2],
}

impl Contact {
    fn new(mut bounds: Block, ramp: &Ramp, inner: f64, inside: [f64; 2]) -> Option<Self> {
        let floor = Plane::ramp(ramp);
        let axis = floor.axis;
        bounds.min[axis] = bounds.min[axis].max(ramp.bounds.min[axis]);
        bounds.max[axis] = bounds.max[axis].min(ramp.bounds.max[axis]);
        bounds.min[2 - axis] = inner;
        bounds.max[2 - axis] = inner;
        bounds.max[1] = bounds.min[1]; // Preserve the true wall base above this finish.
        bounds.min[1] = floor
            .height_at(bounds.min[axis])
            .min(floor.height_at(bounds.max[axis]));
        (bounds.min[axis] < bounds.max[axis] && bounds.min[1] < bounds.max[1]).then_some(Self {
            bounds,
            floor,
            inside,
            heights: [ramp.bounds.min[1], ramp.bounds.max[1]],
        })
    }

    pub(super) fn visible_from(self, eye: [f64; 3]) -> bool {
        let along = self.floor.axis;
        let across = eye[2 - along];
        let ground = self
            .floor
            .height_at(eye[along])
            .clamp(self.heights[0], self.heights[1]);
        // The exact inner wall limits and supported surface form the visibility
        // cutoff. Cull both faces from outside, even through a near wall's air.
        // A legal standing eye in this isolated lane stays above that surface
        // and between the side walls throughout approach, travel and turns.
        self.inside[0] < across && across < self.inside[1] && eye[1] > ground
    }
}

/// Finish only the actual inner face: this is a thin oriented display
/// surface, not an expanded box. Do not hide the original exterior/underside.
/// Ordinary scene depth tests it against the real floors and walls.
pub(super) struct AuthoredContact {
    pub(super) face: Contact,
    low_flank: bool,
}

impl AuthoredContact {
    pub(super) fn visible_from(&self, eye: [f64; 3]) -> bool {
        // One plane and one normal, independent of the tile or floor the eye
        // occupies. A far inside face can be seen through an actual open
        // entrance; the near back face stays absent. The floor/depth test,
        // not a camera-region guess, decides whether other geometry occludes it.
        let cross = 2 - self.face.floor.axis;
        let inner = self.face.bounds.min[cross];
        if self.low_flank {
            eye[cross] > inner
        } else {
            eye[cross] < inner
        }
    }
}

fn ordinary_both(map: &CompiledMap, from: NodeId, to: NodeId) -> bool {
    [LinkId::Neighbor(from, to), LinkId::Neighbor(to, from)]
        .into_iter()
        .all(|link| {
            map.links()
                .get(&link)
                .is_some_and(|link| link.travel == Travel::Walk)
                && map.traversal(link) == Some(&Traversal::Walk)
        })
}

pub(super) fn authored_contacts(
    map: &CompiledMap,
    flights: &[&StairFlight],
) -> Vec<AuthoredContact> {
    let mut contacts = Vec::new();
    if map.boundaries().is_empty() || map.smooth_runs().is_empty() {
        return contacts;
    }
    // Do not scan all floors just because some authored boundary and some
    // smooth run exist. A matching, nonempty solid flank contact pays for the
    // shared occupancy set only if its other plan column needs checking.
    let mut columns = None;
    'runs: for run in map.smooth_runs() {
        let (axis, _) = ascent_axis(run.ascent);
        let cross = 2 - axis;
        let flanks = if axis == 0 {
            [Side::North, Side::South]
        } else {
            [Side::West, Side::East]
        };
        let dims = map.dimensions();
        if overlaps_flight(
            dims.center(map.floors()[&run.from]),
            dims.center(map.floors()[&run.to]),
            dims.cell_meters(),
            flights,
        ) {
            continue;
        }
        // Follow the actual constituent ramps; matching a plan column or a
        // boundary at another elevation is not an ownership match.
        let mut segments = Vec::new();
        let mut owner = run.from;
        while owner != run.to {
            let Some(segment) = map.ramps().get(&owner) else {
                continue 'runs;
            };
            if segment.ascent != run.ascent || !ordinary_both(map, owner, segment.to) {
                continue 'runs;
            }
            segments.push(segment);
            owner = segment.to;
        }
        let half = f64::from(map.dimensions().wall_thickness_mm) / 2000.0;
        let inside = [run.bounds.min[cross] + half, run.bounds.max[cross] - half];
        for segment in segments {
            // Only the uphill tile's downhill half can have a wall base above
            // this segment's true surface. Clip to the actual segment first,
            // then use the same maximal-run plane as floor rendering.
            let cell = map.floors()[&segment.to];
            for (i, flank) in flanks.into_iter().enumerate() {
                let edge = cell.edge(flank);
                let Ok(index) = map
                    .boundaries()
                    .binary_search_by_key(&edge, |plan| plan.edge)
                else {
                    continue;
                };
                let plan = &map.boundaries()[index];
                if plan.boundary.kind != BoundaryKind::Wall {
                    continue;
                }
                let [block] = plan.blocks.as_slice() else {
                    continue;
                };
                let mut clipped = *block;
                clipped.min[axis] = clipped.min[axis].max(segment.bounds.min[axis]);
                clipped.max[axis] = clipped.max[axis].min(segment.bounds.max[axis]);
                let inner = if i == 0 {
                    block.max[cross]
                } else {
                    block.min[cross]
                };
                if let Some(face) = Contact::new(clipped, run, inner, inside) {
                    if neighbor(cell, flank).is_some_and(|key| {
                        columns
                            .get_or_insert_with(|| {
                                map.floors()
                                    .values()
                                    .map(|cell| (cell.x, cell.z))
                                    .collect::<HashSet<_>>()
                            })
                            .contains(&key)
                    }) {
                        continue; // A floor on the other side is not empty flank air.
                    }
                    contacts.push(AuthoredContact {
                        face,
                        low_flank: i == 0,
                    });
                }
            }
        }
    }
    contacts
}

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
    let smooth_runs: BTreeMap<_, _> = map
        .smooth_runs()
        .iter()
        .map(|run| (run.from, run))
        .collect();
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
            let cross = 2 - axis;
            let inside = [
                map.generated_walls()[&cell.edge(flanks[0])].max[cross],
                map.generated_walls()[&cell.edge(flanks[1])].min[cross],
            ];
            // A whole Smooth contour has one actual profile under all the
            // contact pieces, so visibility cannot change at an interior tile.
            let smooth = smooth_runs
                .get(&start)
                .copied()
                .filter(|run| run.to == end && run.ascent == side);
            for (flank, inner) in flanks.into_iter().zip(inside) {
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
                    // Only the downhill half can be above the real surface.
                    // This display face never extends beneath that surface.
                    let contact = smooth.and_then(|run| {
                        let center = dims.center(map.floors()[&node])[axis];
                        let mut downhill = block;
                        if positive {
                            downhill.max[axis] = center;
                        } else {
                            downhill.min[axis] = center;
                        }
                        Contact::new(downhill, run, inner, inside)
                    });
                    trims.insert(edge, Trim { parts, contact });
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
