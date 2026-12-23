//! Derived structures for one revision. Graph links and physical traversal are independent.
use crate::chunked::Chunked;
use crate::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, NodeId, TransitionId, TransitionKind,
};
use crate::layout::SurfaceRef;
use crate::metrics::Dimensions;
use crate::spatial::{Cell, Edge, Elevation, Side};
use collision::Solids;
use std::collections::{BTreeMap, BTreeSet};

mod collision;
mod exact;
#[cfg(test)]
mod flat_support_trace;
mod grade;
mod profile;
#[cfg(test)]
mod profile_sweep_trace;
mod seam;
pub use grade::{Ramp, SmoothUphillStatus, WalkRoute};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum LinkId {
    Neighbor(NodeId, NodeId),
    Transition(TransitionId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Travel {
    Walk,
    Door(BoundaryId),
    Transition(TransitionKind),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Link {
    pub from: NodeId,
    pub to: NodeId,
    pub travel: Travel,
}

/// Axis-aligned metric geometry suitable for instancing in the native viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Block {
    fn meters(self) -> Self {
        Self {
            min: self.min.map(|n| n / 1000.0),
            max: self.max.map(|n| n / 1000.0),
        }
    }
}

type Point = [f64; 3];

#[derive(Clone, Debug, PartialEq)]
pub struct PlanBoundary {
    pub edge: Edge,
    pub boundary: Boundary,
    pub blocks: Vec<Block>,
}

fn boundary_blocks(edge: Edge, kind: BoundaryKind, dimensions: Dimensions) -> Vec<Block> {
    let [[x, z], [end_x, _]] = edge.endpoints();
    let along_x = x != end_x;
    let cell = f64::from(dimensions.cell_mm);
    let height = i64::from(dimensions.wall_height_mm) * 10;
    let half = f64::from(dimensions.wall_thickness_mm) / 2.0;
    let (x, y, z) = (
        x as f64 * cell,
        dimensions.height_mm10(edge.level()),
        z as f64 * cell,
    );
    let section = |from: f64, to: f64, low: i64| {
        let low = (y + low) as f64 / 10.0;
        let high = (y + height) as f64 / 10.0;
        if along_x {
            Block {
                min: [x + from, low, z - half],
                max: [x + to, high, z + half],
            }
        } else {
            Block {
                min: [x - half, low, z + from],
                max: [x + half, high, z + to],
            }
        }
    };
    match kind {
        BoundaryKind::Opening => Vec::new(),
        BoundaryKind::Wall => vec![section(0.0, cell, 0)],
        BoundaryKind::Door => {
            let jamb = (cell - f64::from(dimensions.door_width_mm)) / 2.0;
            vec![
                section(0.0, jamb, 0),
                section(cell - jamb, cell, 0),
                section(jamb, cell - jamb, i64::from(dimensions.door_height_mm) * 10),
            ]
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Obstruction {
    AuthoredBoundary(Edge, BoundaryId),
    GeneratedWall(Edge),
    Surface(SurfaceRef),
    StairTread(TransitionId),
    /// The run is geometrically impossible: noncardinal, level, too steep or too long.
    InvalidStairRun,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Traversal {
    Walk,
    Stair,
    AbstractStair,
    Portal,
    Blocked(Obstruction),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FollowError {
    MissingStart,
    MissingLink(LinkId),
    WrongOrigin,
    AbstractStair,
    Blocked(Obstruction),
    Denied,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StairFlight {
    /// Ordered foot points in meters, including vertical step motions.
    pub route: Vec<[f64; 3]>,
    /// Horizontal tread surfaces in meters.
    pub treads: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompiledMap {
    floors: Chunked<NodeId, Cell>,
    dimensions: Dimensions,
    ordinary_step_mm: u32,
    over_limit_steps: BTreeSet<(NodeId, u8)>,
    beside_ramps: BTreeMap<(NodeId, u8), NodeId>,
    subdivisions: u16,
    ramps: BTreeMap<NodeId, Ramp>,
    profiles: profile::Profiles,
    step_risers: Vec<Block>,
    smooth_statuses: BTreeMap<NodeId, SmoothUphillStatus>,
    boundaries: Vec<PlanBoundary>,
    generated_walls: BTreeMap<Edge, Block>,
    links: BTreeMap<LinkId, Link>,
    traversal: BTreeMap<LinkId, Traversal>,
    stair_flights: BTreeMap<TransitionId, StairFlight>,
    occupancy: BTreeMap<NodeId, Obstruction>,
    start: Option<NodeId>,
}

/// Longer flights report `InvalidStairRun`, bounding allocation and sweep cost per flight.
pub const MAX_STAIR_RISERS: usize = 1024;

/// An explicitly enabled stair derives one cardinal flight between its nodes.
/// Every riser fits the step allowance and each new tread has a minimum run.
/// The upper flight reaches landing height before the body enters that floor.
#[cfg(test)]
fn stair_flight(from: Cell, to: Cell, dimensions: Dimensions) -> Result<StairFlight, Obstruction> {
    stair_plan(from, to, dimensions).map(|plan| plan.build(None).0)
}

struct StairPlan {
    axis: usize,
    sign: f64,
    descending: bool,
    low: Point,
    high: Point,
    low_y10: i64,
    rise10: i64,
    count: usize,
    stride: f64,
    landing: f64,
    body_half: f64,
    cell_half: f64,
}

/// Validate a run and size its flight without allocating any of it.
fn stair_plan(from: Cell, to: Cell, dimensions: Dimensions) -> Result<StairPlan, Obstruction> {
    let invalid = Obstruction::InvalidStairRun;
    let axis = match (from.x == to.x, from.z == to.z) {
        (false, true) => 0,
        (true, false) => 2,
        _ => return Err(invalid),
    };
    let descending = from.level > to.level;
    let (lower, upper) = if descending { (to, from) } else { (from, to) };
    let low = dimensions.center_mm(lower);
    let high = dimensions.center_mm(upper);
    let run = (high[axis] - low[axis]).abs();
    let sign = (high[axis] - low[axis]).signum();
    let low_y10 = dimensions.height_mm10(lower.level);
    let rise10 = dimensions.height_mm10(upper.level) - low_y10;
    let allowance = dimensions.step_mm10();
    if rise10 <= 0 || allowance == 0 {
        return Err(invalid);
    }
    let count = (rise10 + allowance - 1) / allowance;
    if count > MAX_STAIR_RISERS as i64 {
        return Err(invalid);
    }
    let count = count as usize;
    let cell_half = f64::from(dimensions.cell_mm) / 2.0;
    let body_half = f64::from(dimensions.body_width_mm) / 2.0;
    let landing = run - cell_half;
    let tread = f64::from(dimensions.tread_min_mm);
    let final_depth = body_half.max(tread);
    let available = landing - body_half - final_depth;
    if available < tread * (count - 1) as f64 {
        return Err(invalid);
    }
    let stride = if count == 1 {
        0.0
    } else {
        (available / (count - 1) as f64).floor()
    };
    Ok(StairPlan {
        axis,
        sign,
        descending,
        low,
        high,
        low_y10,
        rise10,
        count,
        stride,
        landing,
        body_half,
        cell_half,
    })
}

impl StairPlan {
    fn build(self, exact: Option<exact::Grid>) -> (StairFlight, Vec<exact::Point>) {
        let StairPlan {
            axis,
            sign,
            descending,
            low,
            high,
            low_y10,
            rise10,
            count,
            stride,
            landing,
            body_half,
            cell_half,
        } = self;
        let point = |distance, y| {
            let mut p = low;
            p[axis] += sign * distance;
            p[1] = y;
            p
        };
        let mut route = vec![low];
        let mut treads = Vec::with_capacity(count);
        let mut current_y = low[1];
        let denominator = (10 * count) as f64;
        let base_y = low_y10 * count as i64;
        let mut numerator = base_y;
        let mut precise = Vec::new();
        if let Some(grid) = exact {
            precise.push(grid.legacy_vertex(low, numerator));
        }
        for step in 0..count {
            let distance = stride * step as f64;
            // Lift at front-edge contact with the next tread, before its higher
            // surface would enter the body. During that step the body stays
            // alongside the previous support surface.
            let before = point(distance, current_y);
            let before_y = numerator;
            numerator = base_y + rise10 * (step + 1) as i64;
            current_y = numerator as f64 / denominator;
            let after = point(distance, current_y);
            let edge = point(distance + body_half, current_y);
            let end = point(
                if step + 1 == count {
                    landing
                } else {
                    distance + body_half + stride
                },
                current_y,
            );
            let transverse = 2 - axis;
            let mut min = edge;
            let mut max = end;
            min[axis] = edge[axis].min(end[axis]);
            max[axis] = edge[axis].max(end[axis]);
            min[transverse] -= cell_half;
            max[transverse] += cell_half;
            treads.push(Block { min, max });
            if route.last() != Some(&before) {
                route.push(before);
                if let Some(grid) = exact {
                    precise.push(grid.legacy_vertex(before, before_y));
                }
            }
            route.push(after);
            if let Some(grid) = exact {
                precise.push(grid.legacy_vertex(after, numerator));
            }
        }
        route.push(high);
        if let Some(grid) = exact {
            precise.push(grid.legacy_vertex(high, numerator));
        }
        if descending {
            route.reverse();
            treads.reverse();
            precise.reverse();
        }
        (StairFlight { route, treads }, precise)
    }
}

/// Exact 0.7 on the native Elevation toolbar (100 ticks per displayed unit).
pub const DEFAULT_ORDINARY_STEP_TICKS: u32 = 70;

impl Dungeon {
    pub fn compile(&self) -> CompiledMap {
        // An exact tick is elevation_mm / 10 mm. Seventy ticks is integral in mm.
        self.compile_with_ordinary_step_mm(
            self.dimensions().elevation_mm * DEFAULT_ORDINARY_STEP_TICKS / 10,
        )
    }

    /// Compile with an explicit physical limit on ordinary neighbor admission.
    ///
    /// This does not alter authored Dimensions, actual support-transfer limits,
    /// legacy stair risers, or the subsequent physical clearance verdict.
    pub fn compile_with_ordinary_step_mm(&self, ordinary_step_mm: u32) -> CompiledMap {
        let dimensions = self.dimensions();
        // Retain marked flights' existing structural routes until retirement.
        // A newly eligible pair must not add a parallel ordinary link on top of
        // its flight; historically eligible pairs keep their existing behavior.
        let marked_pairs: BTreeSet<_> = self
            .stair_runs()
            .iter()
            .flat_map(|id| {
                let t = self.transitions()[id];
                [(t.from, t.to), (t.to, t.from)]
            })
            .collect();
        let mut links = BTreeMap::new();
        let mut over_limit_steps = BTreeSet::new();
        let mut boundaries = Vec::new();
        let mut generated_walls = BTreeMap::new();
        let mut stepped_faces = Vec::new();
        let mut solids = Solids::new(dimensions);
        let exact_grid = self
            .smooth_uphill_tiles()
            .next()
            .map(|_| exact::Grid::new(dimensions, self.layout().subdivisions()));
        let mut exact_solids = Vec::new();
        for (&edge, &boundary) in self.boundaries().iter() {
            let blocks = boundary_blocks(edge, boundary.kind, dimensions);
            for (i, &block) in blocks.iter().enumerate() {
                let source = Obstruction::AuthoredBoundary(edge, boundary.id);
                solids.insert_flat(source, block);
                if let Some(grid) = exact_grid {
                    let base = dimensions.height_mm10(edge.level());
                    // Door sections are the two jambs and then the lintel.
                    let lower = base
                        + if i == 2 {
                            i64::from(dimensions.door_height_mm) * 10
                        } else {
                            0
                        };
                    let upper = base + i64::from(dimensions.wall_height_mm) * 10;
                    exact_solids.push((source, grid.block(block, lower, upper, 1)));
                }
            }
            boundaries.push(PlanBoundary {
                edge,
                boundary,
                blocks: blocks.into_iter().map(Block::meters).collect(),
            });
        }
        for (&from, &cell) in self.floors().iter() {
            for side in Side::ALL {
                let edge = cell.edge(side);
                let boundary = self.boundaries().get(&edge);
                let adjacent = cell.neighbor(side);
                let mut candidates = adjacent
                    .into_iter()
                    .flat_map(|n| self.within_step(n, ordinary_step_mm))
                    .peekable();
                // A neighboring column with only out-of-range heights is
                // distinct from empty space. Record that before face rules,
                // marked-flight precedence, or physical checks filter links.
                if candidates.peek().is_none() && adjacent.is_some_and(|n| self.has_floor_column(n))
                {
                    over_limit_steps.insert((from, side.heading().index()));
                }
                let mut joined = false;
                let mut authored = boundary.is_some();
                for (next, to) in candidates {
                    if marked_pairs.contains(&(from, to))
                        && !dimensions.allows_step(cell.level, next.level)
                    {
                        continue;
                    }
                    if next.level > cell.level && self.closes_gap(cell, next, ordinary_step_mm) {
                        stepped_faces.push((from, to, side));
                    }
                    // Each face of a step keeps its own record; a level edge has one.
                    let other = self.boundaries().get(&next.edge(side.opposite()));
                    authored |= other.is_some();
                    let faces = if cell.level <= next.level {
                        [boundary, other]
                    } else {
                        [other, boundary]
                    };
                    let mut faces = faces.into_iter().flatten();
                    if faces.clone().any(|b| b.kind == BoundaryKind::Wall) {
                        continue;
                    }
                    let travel = faces
                        .find(|b| b.kind == BoundaryKind::Door)
                        .map_or(Travel::Walk, |door| Travel::Door(door.id));
                    links.insert(LinkId::Neighbor(from, to), Link { from, to, travel });
                    joined = true;
                }
                if self.exterior_walls() && !joined && !authored {
                    let block = boundary_blocks(edge, BoundaryKind::Wall, dimensions)[0];
                    generated_walls.insert(edge, block.meters());
                    let source = Obstruction::GeneratedWall(edge);
                    solids.insert_flat(source, block);
                    if let Some(grid) = exact_grid {
                        let base = dimensions.height_mm10(edge.level());
                        exact_solids.push((
                            source,
                            grid.block(
                                block,
                                base,
                                base + i64::from(dimensions.wall_height_mm) * 10,
                                1,
                            ),
                        ));
                    }
                }
            }
        }
        let layout = self.layout();
        let scale = f64::from(dimensions.cell_mm) / f64::from(layout.subdivisions());
        let density = i128::from(layout.subdivisions());
        let twice_cell_mm = 2 * i128::from(dimensions.cell_mm);
        let custom_axis_mm = |index: i64, old: f64| {
            let n = i128::from(index);
            let twice_mm = n * twice_cell_mm;
            // Only off-cell corners that share the body's exact half-mm lattice.
            // Keep aligned corners bit-identical to their cardinal floor counterparts.
            if n % density != 0 && twice_mm % density == 0 {
                (twice_mm / density) as f64 / 2.0
            } else {
                old
            }
        };
        let surface_owners = || {
            self.floors().keys().copied().map(SurfaceRef::Floor).chain(
                layout
                    .custom_surfaces()
                    .keys()
                    .copied()
                    .map(SurfaceRef::Custom),
            )
        };
        for owner in surface_owners() {
            let surface = layout
                .surface(owner, self.floors())
                .expect("enumerated surface exists");
            let y = dimensions.height_mm10(surface.level) as f64 / 10.0;
            let [x0, z0] = surface.min.map(|n| n as f64 * scale);
            let [x1, z1] = surface.max.map(|n| n as f64 * scale);
            let source = Obstruction::Surface(owner);
            let legacy = Block {
                min: [x0, y, z0],
                max: [x1, y, z1],
            };
            if matches!(owner, SurfaceRef::Custom(_)) {
                let corner = |[x, z]: [i64; 2], [old_x, y, old_z]: [f64; 3]| {
                    [custom_axis_mm(x, old_x), y, custom_axis_mm(z, old_z)]
                };
                let ordinary = Block {
                    min: corner(surface.min, legacy.min),
                    max: corner(surface.max, legacy.max),
                };
                solids.insert_flat_with_stair_legacy(source, ordinary, legacy);
            } else {
                solids.insert_flat(source, legacy);
            }
        }
        let legacy = if stepped_faces.is_empty() && self.smooth_uphill_tiles().next().is_none() {
            Default::default()
        } else {
            grade::legacy_faces(self)
        };
        let mut grades = grade::infer(self, &links, &legacy);
        let candidate_ramps = exact_grid
            .filter(|_| !grades.ramps.is_empty() && !self.stair_runs().is_empty())
            .map(|grid| exact::Scene::new(grid, profile::changed_surfaces(self, &grades, grid)));
        let mut exact_treads = Vec::new();
        let mut conflicted_ramps = BTreeSet::new();
        let mut stair_flights = BTreeMap::new();
        let mut refused_runs = BTreeMap::new();
        for t in self.transitions().values() {
            links.insert(
                LinkId::Transition(t.id),
                Link {
                    from: t.from,
                    to: t.to,
                    travel: Travel::Transition(t.kind),
                },
            );
            if self.stair_runs().contains(&t.id) {
                match stair_plan(self.floors()[&t.from], self.floors()[&t.to], dimensions) {
                    Err(cause) => {
                        refused_runs.insert(t.id, cause);
                    }
                    Ok(plan) => {
                        let (risers, descending, base, rise) =
                            (plan.count, plan.descending, plan.low_y10, plan.rise10);
                        let (flight, route) = plan.build(candidate_ramps.as_ref().and(exact_grid));
                        if let Some(ramps) = &candidate_ramps {
                            // An old flight must not gain or lose an intersecting floor.
                            // A truly separated floor below the flight can still be profiled.
                            ramps.all_contacts(&route, risers, |cause| {
                                if let Obstruction::Surface(SurfaceRef::Floor(owner)) = cause {
                                    conflicted_ramps.insert(owner);
                                }
                            });
                        }
                        for (i, &block) in flight.treads.iter().enumerate() {
                            let source = Obstruction::StairTread(t.id);
                            solids.insert_tread(source, block, risers);
                            if let Some(grid) = exact_grid {
                                let step = if descending { risers - i } else { i + 1 };
                                let y = base * risers as i64 + rise * step as i64;
                                exact_treads.push((source, grid.block(block, y, y, risers)));
                            }
                        }
                        stair_flights.insert(t.id, flight);
                    }
                }
            }
        }
        drop(candidate_ramps);
        for owner in &conflicted_ramps {
            grades.ramps.remove(owner);
            grades
                .statuses
                .insert(*owner, SmoothUphillStatus::LegacyFlight);
        }
        profile::remove_junctions(&mut grades);
        let (collision, legacy_flight_collision) =
            solids.index_with_stair_legacy(!stair_flights.is_empty());
        let profiles = exact_grid.map_or_else(profile::Profiles::default, |grid| {
            profile::Profiles::new(self, &grades, grid)
        });
        let precise = exact_grid.filter(|_| !grades.ramps.is_empty()).map(|grid| {
            let mut inclines = Vec::new();
            for owner in surface_owners() {
                let source = Obstruction::Surface(owner);
                if let SurfaceRef::Floor(id) = owner {
                    if let Some(halves) = profiles.solids(grid, id, self.floors()[&id]) {
                        for shape in halves {
                            if shape.is_inclined() {
                                inclines.push((source, shape));
                            } else {
                                exact_solids.push((source, shape));
                            }
                        }
                        continue;
                    }
                }
                let surface = layout
                    .surface(owner, self.floors())
                    .expect("enumerated surface exists");
                exact_solids.push((source, grid.surface(surface)));
            }
            exact_solids.extend(inclines);
            exact_solids.extend(exact_treads);
            let changes = exact::Scene::new(grid, profile::changed_surfaces(self, &grades, grid));
            (grid, exact::Scene::new(grid, exact_solids), changes)
        });
        let standing_obstructions = |collision: &collision::Collision| {
            self.floors()
                .iter()
                .filter_map(|(&id, &cell)| {
                    let at = || collision.at(dimensions.center_mm(cell));
                    let obstruction = if let Some((grid, scene, changes)) = &precise {
                        if let Some(point) = profiles.standing(*grid, dimensions, id, cell) {
                            scene.segment(point, point, profile::Profiles::den(dimensions))
                        } else {
                            let point = grid.center(cell);
                            if changes.segment(point, point, 1).is_some() {
                                scene.segment(point, point, 1)
                            } else {
                                at()
                            }
                        }
                    } else {
                        at()
                    };
                    obstruction.map(|cause| (id, cause))
                })
                .collect::<BTreeMap<_, _>>()
        };
        let mut occupancy = standing_obstructions(&collision);
        // A flight's landing fallback must use the same pre-seam occupancy as its old sweep.
        // If those inputs agree, closing the seam again would yield the same result.
        let legacy_flight_seam = legacy_flight_collision
            .as_ref()
            .zip(precise.as_ref())
            .and_then(|(legacy, exact)| {
                let mut old_occupancy = standing_obstructions(legacy);
                (old_occupancy != occupancy)
                    .then(|| seam::Seam::close(self, &links, &profiles, exact, &mut old_occupancy))
            });
        let seam = precise.as_ref().map_or_else(seam::Seam::default, |exact| {
            seam::Seam::close(self, &links, &profiles, exact, &mut occupancy)
        });
        let flight_collision = legacy_flight_collision.as_ref().unwrap_or(&collision);
        let flight_seam = legacy_flight_seam.as_ref().unwrap_or(&seam);
        let traversal = links
            .iter()
            .map(|(&id, link)| {
                let result = match (id, link.travel) {
                    (_, Travel::Walk | Travel::Door(_)) => {
                        let from = self.floors()[&link.from];
                        let to = self.floors()[&link.to];
                        let ordinary = || {
                            #[cfg(test)]
                            let _walk = flat_support_trace::walk(id, *link);
                            collision.sweep(
                                grade::walk_route(from, to, dimensions, layout.subdivisions())
                                    .points(),
                            )
                        };
                        let obstruction = if let Some((grid, scene, _)) = &precise {
                            if let Some(route) =
                                profiles.walk(*grid, dimensions, [(link.from, from), (link.to, to)])
                            {
                                #[cfg(test)]
                                let _walk = profile_sweep_trace::walk(id, *link);
                                route.obstruction(scene)
                            } else if seam.walk(link.from, link.to) {
                                let route = grid.walk(from, to);
                                scene.sweep(route.points(), 1)
                            } else {
                                ordinary()
                            }
                        } else {
                            ordinary()
                        };
                        obstruction.map_or(Traversal::Walk, Traversal::Blocked)
                    }
                    (_, Travel::Transition(TransitionKind::Portal)) => occupancy
                        .get(&link.from)
                        .or_else(|| occupancy.get(&link.to))
                        .map_or(Traversal::Portal, |&cause| Traversal::Blocked(cause)),
                    (LinkId::Transition(id), Travel::Transition(TransitionKind::Stair)) => {
                        if let Some(flight) = stair_flights.get(&id) {
                            // Keep the old flight sweep and its first hit. Only a newly
                            // obstructed exact landing can refuse a formerly clear flight.
                            flight_collision
                                .sweep(&flight.route)
                                .or_else(|| flight_seam.blocked_landing(link.from))
                                .or_else(|| flight_seam.blocked_landing(link.to))
                                .map_or(Traversal::Stair, Traversal::Blocked)
                        } else if let Some(&cause) = refused_runs.get(&id) {
                            Traversal::Blocked(cause)
                        } else {
                            Traversal::AbstractStair
                        }
                    }
                    _ => unreachable!("neighbor links use cardinal travel"),
                };
                (id, result)
            })
            .collect();
        let step_risers =
            grade::step_risers(self, &grades.ramps, &legacy, &profiles, stepped_faces);
        let beside_ramps =
            grade::beside_ramps(self, &grades.ramps, ordinary_step_mm, |from, to| {
                let (near, far) = (self.floors()[&from], self.floors()[&to]);
                // Only a safeguard: a marked stair's landings never get a ramp.
                (!marked_pairs.contains(&(from, to))
                    || dimensions.allows_step(near.level, far.level))
                    && self.closes_gap(near, far, ordinary_step_mm)
            });
        for flight in stair_flights.values_mut() {
            for point in &mut flight.route {
                *point = point.map(|n| n / 1000.0);
            }
            for tread in &mut flight.treads {
                *tread = tread.meters();
            }
        }
        CompiledMap {
            floors: self.floors().clone(),
            dimensions,
            ordinary_step_mm,
            over_limit_steps,
            beside_ramps,
            subdivisions: layout.subdivisions(),
            ramps: grades.ramps,
            profiles,
            step_risers,
            smooth_statuses: grades.statuses,
            boundaries,
            generated_walls,
            links,
            traversal,
            stair_flights,
            occupancy,
            start: self.start(),
        }
    }
}

impl CompiledMap {
    pub fn floors(&self) -> &Chunked<NodeId, Cell> {
        &self.floors
    }

    pub fn dimensions(&self) -> Dimensions {
        self.dimensions
    }

    /// The compiled nominal rise limit, before face or physical-route checks.
    pub fn allows_ordinary_step(&self, a: Elevation, b: Elevation) -> bool {
        self.dimensions
            .height_mm10(a)
            .abs_diff(self.dimensions.height_mm10(b))
            <= u64::from(self.ordinary_step_mm) * 10
    }

    /// The adjacent painted column exists, but no floor there is within the
    /// nominal ordinary graph admission limit. This is not a physical verdict
    /// and does not rule out authored transitions or report authored walls.
    pub fn ordinary_rise_exceeded(&self, from: NodeId, side: Side) -> bool {
        self.over_limit_steps
            .contains(&(from, side.heading().index()))
    }

    /// Every authored boundary in edge order. An opening has no blocks.
    pub fn boundaries(&self) -> &[PlanBoundary] {
        &self.boundaries
    }

    pub fn generated_walls(&self) -> &BTreeMap<Edge, Block> {
        &self.generated_walls
    }

    pub fn links(&self) -> &BTreeMap<LinkId, Link> {
        &self.links
    }

    pub fn ramps(&self) -> &BTreeMap<NodeId, Ramp> {
        &self.ramps
    }

    /// Maximal equal-pitch runs for drawing a single continuous plane.
    pub fn smooth_runs(&self) -> &[Ramp] {
        self.profiles.runs()
    }

    /// Horizontal pieces left on a profiled floor, or None for an unchanged slab.
    pub fn graded_floor_flats(&self, id: NodeId) -> Option<&[Block]> {
        self.profiles.flats(id)
    }

    /// Body base in meters at this authored center; clearance is checked separately.
    pub fn standing_center(&self, id: NodeId) -> Option<[f64; 3]> {
        let cell = *self.floors.get(&id)?;
        let grid = exact::Grid::new(self.dimensions, self.subdivisions);
        Some(
            self.profiles
                .standing(grid, self.dimensions, id, cell)
                .map_or_else(
                    || self.dimensions.center(cell),
                    |point| grid.meters(point, profile::Profiles::den(self.dimensions)),
                ),
        )
    }

    /// The floor that an upright face joins to the open side of a ramp's tile, if
    /// any. For display: there may be a wall between them, and no link.
    pub fn floor_beside_ramp(&self, id: NodeId, side: Side) -> Option<NodeId> {
        self.beside_ramps
            .get(&(id, side.heading().index()))
            .copied()
    }

    /// Faces for displaying steps between two floors, in meters, whatever stands
    /// on them or blocks the climb. Not extra collision solids.
    pub fn step_risers(&self) -> &[Block] {
        &self.step_risers
    }

    pub fn smooth_uphill_status(&self, id: NodeId) -> Option<SmoothUphillStatus> {
        self.floors.contains_key(&id).then(|| {
            self.smooth_statuses
                .get(&id)
                .copied()
                .unwrap_or(SmoothUphillStatus::Off)
        })
    }

    /// The physical path for a walk or doorway. The traversal verdict still decides clearance.
    pub fn walk_route(&self, id: LinkId) -> Option<WalkRoute> {
        let &link = self.links.get(&id)?;
        if !matches!(link.travel, Travel::Walk | Travel::Door(_)) {
            return None;
        }
        let from = self.floors[&link.from];
        let to = self.floors[&link.to];
        let grid = exact::Grid::new(self.dimensions, self.subdivisions);
        Some(
            self.profiles
                .walk(grid, self.dimensions, [(link.from, from), (link.to, to)])
                .map_or_else(
                    || grade::walk_route(from, to, self.dimensions, self.subdivisions).meters(),
                    |route| route.route(),
                ),
        )
    }

    pub fn traversals(&self) -> &BTreeMap<LinkId, Traversal> {
        &self.traversal
    }

    pub fn traversal(&self, id: LinkId) -> Option<&Traversal> {
        self.traversal.get(&id)
    }

    /// What blocks a standing body on each obstructed floor, even one with no links.
    pub fn obstructed_floors(&self) -> &BTreeMap<NodeId, Obstruction> {
        &self.occupancy
    }

    pub fn stair_flight(&self, id: TransitionId) -> Option<&StairFlight> {
        self.stair_flights.get(&id)
    }

    pub fn preview(&self) -> Option<Preview<'_>> {
        self.try_preview().ok()
    }

    pub fn try_preview(&self) -> Result<Preview<'_>, FollowError> {
        self.try_preview_at(self.start.ok_or(FollowError::MissingStart)?)
    }

    /// Start on a chosen floor without requiring or changing the map's start.
    pub fn try_preview_at(&self, current: NodeId) -> Result<Preview<'_>, FollowError> {
        if !self.floors.contains_key(&current) {
            return Err(FollowError::MissingStart);
        }
        if let Some(&cause) = self.occupancy.get(&current) {
            return Err(FollowError::Blocked(cause));
        }
        Ok(Preview {
            revision: self,
            current,
        })
    }
}

pub struct Preview<'a> {
    revision: &'a CompiledMap,
    current: NodeId,
}

impl Preview<'_> {
    pub fn current(&self) -> NodeId {
        self.current
    }

    pub fn follow(&mut self, id: LinkId) -> bool {
        self.try_follow(id, |_| true).is_ok()
    }

    pub fn try_follow(
        &mut self,
        id: LinkId,
        permit: impl FnOnce(&Link) -> bool,
    ) -> Result<(), FollowError> {
        let link = self
            .revision
            .links
            .get(&id)
            .ok_or(FollowError::MissingLink(id))?;
        if link.from != self.current {
            return Err(FollowError::WrongOrigin);
        }
        match self.revision.traversal[&id] {
            Traversal::Blocked(cause) => return Err(FollowError::Blocked(cause)),
            Traversal::AbstractStair => return Err(FollowError::AbstractStair),
            _ => {}
        }
        if !permit(link) {
            return Err(FollowError::Denied);
        }
        self.current = link.to;
        Ok(())
    }
}
