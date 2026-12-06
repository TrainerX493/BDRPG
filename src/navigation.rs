//! Derived structures for one revision. Graph links and physical traversal are independent.
use crate::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, NodeId, TransitionId, TransitionKind,
};
use crate::layout::SurfaceRef;
use crate::metrics::Dimensions;
use crate::spatial::{Cell, Edge, Side};
use std::collections::BTreeMap;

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

    /// Intersect a moving foot point with the open box expanded by the body's
    /// square horizontal footprint and by its height above the foot point.
    fn obstructs(self, from: Point, to: Point, dimensions: Dimensions) -> bool {
        let half = f64::from(dimensions.body_width_mm) / 2.0;
        let height = f64::from(dimensions.body_height_mm);
        let low = [self.min[0] - half, self.min[1] - height, self.min[2] - half];
        let high = [self.max[0] + half, self.max[1], self.max[2] + half];
        let mut enter: f64 = 0.0;
        let mut exit: f64 = 1.0;
        for axis in 0..3 {
            let delta = to[axis] - from[axis];
            if delta == 0.0 {
                if from[axis] <= low[axis] || from[axis] >= high[axis] {
                    return false;
                }
            } else {
                let a = (low[axis] - from[axis]) / delta;
                let b = (high[axis] - from[axis]) / delta;
                enter = enter.max(a.min(b));
                exit = exit.min(a.max(b));
                if enter >= exit {
                    return false;
                }
            }
        }
        true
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
    let height = f64::from(dimensions.wall_height_mm);
    let half = f64::from(dimensions.wall_thickness_mm) / 2.0;
    let (x, y, z) = (
        x as f64 * cell,
        f64::from(edge.level().0) * f64::from(dimensions.elevation_mm),
        z as f64 * cell,
    );
    let section = |from: f64, to: f64, low: f64| {
        if along_x {
            Block {
                min: [x + from, y + low, z - half],
                max: [x + to, y + height, z + half],
            }
        } else {
            Block {
                min: [x - half, y + low, z + from],
                max: [x + half, y + height, z + to],
            }
        }
    };
    match kind {
        BoundaryKind::Opening => Vec::new(),
        BoundaryKind::Wall => vec![section(0.0, cell, 0.0)],
        BoundaryKind::Door => {
            let jamb = (cell - f64::from(dimensions.door_width_mm)) / 2.0;
            vec![
                section(0.0, jamb, 0.0),
                section(cell - jamb, cell, 0.0),
                section(jamb, cell - jamb, f64::from(dimensions.door_height_mm)),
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
    /// The run is valid but the map's derived-riser budget was already spent.
    StairBudgetExceeded,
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
    floors: BTreeMap<NodeId, Cell>,
    dimensions: Dimensions,
    boundaries: Vec<PlanBoundary>,
    generated_walls: BTreeMap<Edge, Block>,
    links: BTreeMap<LinkId, Link>,
    traversal: BTreeMap<LinkId, Traversal>,
    stair_flights: BTreeMap<TransitionId, StairFlight>,
    occupancy: BTreeMap<NodeId, Obstruction>,
    start: Option<NodeId>,
}

struct Collision {
    solids: Vec<(Obstruction, Block)>,
    dimensions: Dimensions,
}

impl Collision {
    fn obstruction(&self, from: Point, to: Point) -> Option<Obstruction> {
        self.solids.iter().find_map(|&(source, block)| {
            block.obstructs(from, to, self.dimensions).then_some(source)
        })
    }
}

/// Longer flights report `InvalidStairRun`, bounding allocation and sweep cost per flight.
pub const MAX_STAIR_RISERS: usize = 1024;

/// Total risers derived per map. Each flight's route is swept against every solid,
/// so cost grows with the square of this total. Enabled runs are taken in
/// transition-ID order; the first valid run that would exceed the budget and every
/// later valid run report `StairBudgetExceeded` (a prefix rule). Invalid runs keep
/// `InvalidStairRun` and spend nothing. Capacity at
/// default dimensions is 341 one-storey (3 m, 12-riser) flights.
pub const MAX_MAP_STAIR_RISERS: usize = 4 * MAX_STAIR_RISERS;

/// An explicitly enabled stair derives one cardinal flight between its nodes.
/// Every riser fits the step allowance and each new tread has a minimum run.
/// The upper flight reaches landing height before the body enters that floor.
fn stair_flight(
    from: Cell,
    to: Cell,
    dimensions: Dimensions,
    budget: usize,
) -> Result<StairFlight, Obstruction> {
    stair_plan(from, to, dimensions).and_then(|plan| plan.build(budget))
}

struct StairPlan {
    axis: usize,
    sign: f64,
    descending: bool,
    low: Point,
    high: Point,
    rise: f64,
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
    let rise = high[1] - low[1];
    let allowance = f64::from(dimensions.step_mm);
    if rise <= 0.0 || allowance == 0.0 {
        return Err(invalid);
    }
    let count = (rise / allowance).ceil();
    if count > MAX_STAIR_RISERS as f64 {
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
        rise,
        count,
        stride,
        landing,
        body_half,
        cell_half,
    })
}

impl StairPlan {
    fn build(self, budget: usize) -> Result<StairFlight, Obstruction> {
        if self.count > budget {
            return Err(Obstruction::StairBudgetExceeded);
        }
        let StairPlan {
            axis,
            sign,
            descending,
            low,
            high,
            rise,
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
        for step in 0..count {
            let distance = stride * step as f64;
            // Lift at front-edge contact with the next tread, before its higher
            // surface would enter the body. During that step the body stays
            // alongside the previous support surface.
            let before = point(distance, current_y);
            current_y = if step + 1 == count {
                high[1]
            } else {
                low[1] + rise * (step + 1) as f64 / count as f64
            };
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
            }
            route.push(after);
        }
        route.push(high);
        if descending {
            route.reverse();
            treads.reverse();
        }
        Ok(StairFlight { route, treads })
    }
}

impl Dungeon {
    pub fn compile(&self) -> CompiledMap {
        let dimensions = self.dimensions();
        let mut links = BTreeMap::new();
        let mut boundaries = Vec::new();
        let mut generated_walls = BTreeMap::new();
        let mut collision = Collision {
            solids: Vec::new(),
            dimensions,
        };
        for (&edge, &boundary) in self.boundaries() {
            let blocks = boundary_blocks(edge, boundary.kind, dimensions);
            if !blocks.is_empty() {
                collision.solids.extend(
                    blocks
                        .iter()
                        .map(|&block| (Obstruction::AuthoredBoundary(edge, boundary.id), block)),
                );
                boundaries.push(PlanBoundary {
                    edge,
                    boundary,
                    blocks: blocks.into_iter().map(Block::meters).collect(),
                });
            }
        }
        for (&from, &cell) in self.floors() {
            for side in Side::ALL {
                let edge = cell.edge(side);
                let boundary = self.boundaries().get(&edge);
                let Some(to) = cell.neighbor(side).and_then(|n| self.at(n)) else {
                    if self.exterior_walls() && boundary.is_none() {
                        let block = boundary_blocks(edge, BoundaryKind::Wall, dimensions)[0];
                        generated_walls.insert(edge, block.meters());
                        collision
                            .solids
                            .push((Obstruction::GeneratedWall(edge), block));
                    }
                    continue;
                };
                let travel = match boundary.map(|b| b.kind) {
                    Some(BoundaryKind::Wall) => continue,
                    Some(BoundaryKind::Door) => Travel::Door(boundary.unwrap().id),
                    _ => Travel::Walk,
                };
                links.insert(LinkId::Neighbor(from, to), Link { from, to, travel });
            }
        }
        let layout = self.layout();
        let scale = f64::from(dimensions.cell_mm) / f64::from(layout.subdivisions());
        let surfaces = self.floors().keys().copied().map(SurfaceRef::Floor).chain(
            layout
                .custom_surfaces()
                .keys()
                .copied()
                .map(SurfaceRef::Custom),
        );
        for owner in surfaces {
            let surface = layout
                .surface(owner, self.floors())
                .expect("enumerated surface exists");
            let y = f64::from(surface.level.0) * f64::from(dimensions.elevation_mm);
            let [x0, z0] = surface.min.map(|n| n as f64 * scale);
            let [x1, z1] = surface.max.map(|n| n as f64 * scale);
            collision.solids.push((
                Obstruction::Surface(owner),
                Block {
                    min: [x0, y, z0],
                    max: [x1, y, z1],
                },
            ));
        }
        let mut stair_flights = BTreeMap::new();
        let mut derived_risers = 0;
        let mut budget_spent = false;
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
                // Prefix rule: once a valid run exceeds the budget, later runs are refused too.
                let budget = if budget_spent {
                    0
                } else {
                    MAX_MAP_STAIR_RISERS - derived_risers
                };
                let flight = stair_flight(
                    self.floors()[&t.from],
                    self.floors()[&t.to],
                    dimensions,
                    budget,
                );
                if flight == Err(Obstruction::StairBudgetExceeded) {
                    budget_spent = true;
                }
                match flight {
                    Err(cause) => {
                        refused_runs.insert(t.id, cause);
                    }
                    Ok(flight) => {
                        derived_risers += flight.treads.len();
                        collision.solids.extend(
                            flight
                                .treads
                                .iter()
                                .map(|&block| (Obstruction::StairTread(t.id), block)),
                        );
                        stair_flights.insert(t.id, flight);
                    }
                }
            }
        }
        let occupancy = self
            .floors()
            .iter()
            .filter_map(|(&id, &cell)| {
                let point = dimensions.center_mm(cell);
                collision.obstruction(point, point).map(|cause| (id, cause))
            })
            .collect::<BTreeMap<_, _>>();
        let traversal = links
            .iter()
            .map(|(&id, link)| {
                let from = dimensions.center_mm(self.floors()[&link.from]);
                let to = dimensions.center_mm(self.floors()[&link.to]);
                let result = match (id, link.travel) {
                    (_, Travel::Walk | Travel::Door(_)) => collision
                        .obstruction(from, to)
                        .map_or(Traversal::Walk, Traversal::Blocked),
                    (_, Travel::Transition(TransitionKind::Portal)) => occupancy
                        .get(&link.from)
                        .or_else(|| occupancy.get(&link.to))
                        .map_or(Traversal::Portal, |&cause| Traversal::Blocked(cause)),
                    (LinkId::Transition(id), Travel::Transition(TransitionKind::Stair)) => {
                        if let Some(flight) = stair_flights.get(&id) {
                            flight
                                .route
                                .windows(2)
                                .find_map(|pair| collision.obstruction(pair[0], pair[1]))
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
    pub fn floors(&self) -> &BTreeMap<NodeId, Cell> {
        &self.floors
    }

    pub fn dimensions(&self) -> Dimensions {
        self.dimensions
    }

    pub fn boundaries(&self) -> &[PlanBoundary] {
        &self.boundaries
    }

    pub fn generated_walls(&self) -> &BTreeMap<Edge, Block> {
        &self.generated_walls
    }

    pub fn links(&self) -> &BTreeMap<LinkId, Link> {
        &self.links
    }

    pub fn traversal(&self, id: LinkId) -> Option<&Traversal> {
        self.traversal.get(&id)
    }

    pub fn stair_flight(&self, id: TransitionId) -> Option<&StairFlight> {
        self.stair_flights.get(&id)
    }

    pub fn preview(&self) -> Option<Preview<'_>> {
        self.try_preview().ok()
    }

    pub fn try_preview(&self) -> Result<Preview<'_>, FollowError> {
        let current = self.start.ok_or(FollowError::MissingStart)?;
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
