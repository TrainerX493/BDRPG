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
pub use profile::Facet;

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

/// The lowest qualifying ordinary floor in either incident column, capped at the
/// nominal wall top. A column with a floor at the boundary's base supports the
/// boundary; the other column's ordinary nearby steps are not ceilings.
/// This physical rule is independent of a caller's graph admission limit.
fn boundary_top_mm10(dungeon: &Dungeon, edge: Edge) -> i64 {
    let dimensions = dungeon.dimensions();
    let base = edge.level();
    let nominal = dimensions.height_mm10(base) + i64::from(dimensions.wall_height_mm) * 10;
    let [[x, z], [end_x, _]] = edge.endpoints();
    // An edge can lie one coordinate beyond the representable Cell range.
    let other = if x != end_x { (x, z - 1) } else { (x - 1, z) };
    [(x, z), other]
        .into_iter()
        .filter_map(|(x, z)| {
            let at = Cell {
                x: i32::try_from(x).ok()?,
                z: i32::try_from(z).ok()?,
                level: base,
            };
            let skip = if dungeon.at(at).is_some() {
                0
            } else {
                DEFAULT_ORDINARY_STEP_TICKS as i32
            };
            let ceiling = dungeon
                .floors_within_ticks(at, u32::MAX)
                .find(|(cell, _)| cell.level.tenths() > base.tenths() + skip)?
                .0
                .level;
            Some(dimensions.height_mm10(ceiling))
        })
        .fold(nominal, i64::min)
}

/// A door's opening counts from the highest floor joined through it (owner decision,
/// 2026-12-28). That moves only the bottom of the lintel; jambs start at the
/// painted floor. The wall or door frame ends at the same compiled ceiling cap.
fn boundary_blocks(
    edge: Edge,
    kind: BoundaryKind,
    dimensions: Dimensions,
    highest_joined: Elevation,
    top: i64,
) -> Vec<Block> {
    let [[x, z], [end_x, _]] = edge.endpoints();
    let along_x = x != end_x;
    let cell = f64::from(dimensions.cell_mm);
    let half = f64::from(dimensions.wall_thickness_mm) / 2.0;
    let (x, z) = (x as f64 * cell, z as f64 * cell);
    let bottom = dimensions.height_mm10(edge.level());
    let section = |from: f64, to: f64, low: i64| {
        let low = low as f64 / 10.0;
        let high = top as f64 / 10.0;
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
        BoundaryKind::Wall => vec![section(0.0, cell, bottom)],
        BoundaryKind::Door => {
            let jamb = (cell - f64::from(dimensions.door_width_mm)) / 2.0;
            let mut blocks = vec![
                section(0.0, jamb, bottom),
                section(cell - jamb, cell, bottom),
            ];
            let lintel =
                dimensions.height_mm10(highest_joined) + i64::from(dimensions.door_height_mm) * 10;
            if lintel < top {
                blocks.push(section(jamb, cell - jamb, lintel));
            }
            blocks
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Obstruction {
    AuthoredBoundary(Edge, BoundaryId),
    Surface(SurfaceRef),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Traversal {
    Walk,
    Portal,
    Blocked(Obstruction),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FollowError {
    MissingStart,
    MissingLink(LinkId),
    WrongOrigin,
    Blocked(Obstruction),
    Denied,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompiledMap {
    floors: Chunked<NodeId, Cell>,
    dimensions: Dimensions,
    ordinary_step_mm: u32,
    over_limit_steps: BTreeSet<(NodeId, u8)>,
    beside_ramps: BTreeMap<(NodeId, u8), NodeId>,
    subdivisions: u16,
    ramps: BTreeMap<(NodeId, NodeId), Ramp>,
    profiles: profile::Profiles,
    step_risers: Vec<Block>,
    smooth_statuses: BTreeMap<NodeId, SmoothUphillStatus>,
    boundaries: Vec<PlanBoundary>,
    links: BTreeMap<LinkId, Link>,
    traversal: BTreeMap<LinkId, Traversal>,
    occupancy: BTreeMap<NodeId, Obstruction>,
    start: Option<NodeId>,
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
    /// This does not alter authored Dimensions or the subsequent physical
    /// clearance verdict.
    pub fn compile_with_ordinary_step_mm(&self, ordinary_step_mm: u32) -> CompiledMap {
        let dimensions = self.dimensions();
        let mut links = BTreeMap::new();
        let mut over_limit_steps = BTreeSet::new();
        let mut boundaries = Vec::new();
        let mut stepped_faces = Vec::new();
        // For each door that joins floors.
        let mut highest_joined = BTreeMap::new();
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
                // or physical checks filter links.
                if candidates.peek().is_none() && adjacent.is_some_and(|n| self.has_floor_column(n))
                {
                    over_limit_steps.insert((from, side.heading().index()));
                }
                for (next, to) in candidates {
                    if next.level > cell.level && self.closes_gap(cell, next, ordinary_step_mm) {
                        stepped_faces.push((from, to, side));
                    }
                    // Each face of a step keeps its own record; a level edge has one.
                    let other = self.boundaries().get(&next.edge(side.opposite()));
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
                    if boundary.is_some_and(|b| b.kind == BoundaryKind::Door) {
                        let highest = highest_joined.entry(edge).or_insert(cell.level);
                        *highest = next.level.max(*highest);
                    }
                }
            }
        }
        let mut solids = Solids::new(dimensions);
        let exact_grid = (self.smooth_uphill_tiles().next().is_some()
            || self
                .finishes()
                .any(|(_, _, f)| f == crate::dungeon::Finish::Ramp))
        .then(|| exact::Grid::new(dimensions, self.layout().subdivisions()));
        let mut exact_solids = Vec::new();
        let mut insert = |source, block: Block| {
            solids.insert_flat(source, block);
            if let Some(grid) = exact_grid {
                // Whole tenths of a millimeter, so this gives back the exact heights.
                let [low, high] = [block.min[1], block.max[1]].map(|y| (y * 10.0).round() as i64);
                exact_solids.push((source, grid.block(block, low, high)));
            }
        };
        // The links decide how high each door opens, but the order here is the contract:
        // all boundaries in canonical edge order, then surfaces and ramps. Auto Wall
        // is an editor placement preference; compilation uses only persisted records.
        for (&edge, &boundary) in self.boundaries().iter() {
            let highest = highest_joined.get(&edge).copied();
            let highest = highest.unwrap_or(edge.level());
            let top = boundary_top_mm10(self, edge);
            let blocks = boundary_blocks(edge, boundary.kind, dimensions, highest, top);
            for &block in &blocks {
                insert(Obstruction::AuthoredBoundary(edge, boundary.id), block);
            }
            boundaries.push(PlanBoundary {
                edge,
                boundary,
                blocks: blocks.into_iter().map(Block::meters).collect(),
            });
        }
        let layout = self.layout();
        let scale = f64::from(dimensions.cell_mm) / f64::from(layout.subdivisions());
        let density = i128::from(layout.subdivisions());
        let twice_cell_mm = 2 * i128::from(dimensions.cell_mm);
        let axis_mm = |index: i64| {
            let n = i128::from(index);
            let twice_mm = n * twice_cell_mm;
            // Exact on the body's half-mm lattice, so also at every edge of a Tile Space, as
            // in the walls. Only a corner between two half millimeters uses the rounded size.
            if twice_mm % density == 0 {
                (twice_mm / density) as f64 / 2.0
            } else {
                index as f64 * scale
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
            let [x0, z0] = surface.min.map(axis_mm);
            let [x1, z1] = surface.max.map(axis_mm);
            let slab = Block {
                min: [x0, y, z0],
                max: [x1, y, z1],
            };
            solids.insert_flat(Obstruction::Surface(owner), slab);
        }
        let grades = grade::infer(self, &links);
        for t in self.transitions().values() {
            links.insert(
                LinkId::Transition(t.id),
                Link {
                    from: t.from,
                    to: t.to,
                    travel: Travel::Transition(t.kind),
                },
            );
        }
        let collision = solids.index();
        let profiles = exact_grid.map_or_else(profile::Profiles::default, |grid| {
            profile::Profiles::new(self, &grades, grid)
        });
        let precise = exact_grid.filter(|_| !grades.ramps.is_empty()).map(|grid| {
            let mut inclines = Vec::new();
            let mut changed = Vec::new();
            for owner in surface_owners() {
                let source = Obstruction::Surface(owner);
                if let SurfaceRef::Floor(id) = owner {
                    if let Some(shapes) =
                        profiles.solids(grid, id, self.floors()[&id], &mut changed)
                    {
                        for shape in shapes {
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
            let changes = exact::Scene::new(grid, changed);
            (grid, exact::Scene::new(grid, exact_solids), changes)
        });
        let mut occupancy = self
            .floors()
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
            .collect::<BTreeMap<_, _>>();
        let seam = precise.as_ref().map_or_else(seam::Seam::default, |exact| {
            seam::Seam::close(self, &links, &profiles, exact, &mut occupancy)
        });
        let traversal = links
            .iter()
            .map(|(&id, link)| {
                let result = match link.travel {
                    Travel::Walk | Travel::Door(_) => {
                        let from = self.floors()[&link.from];
                        let to = self.floors()[&link.to];
                        let ordinary = || {
                            #[cfg(test)]
                            let _walk = flat_support_trace::walk(id, *link);
                            collision.sweep(grade::walk_route(from, to, dimensions).points())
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
                    Travel::Transition(TransitionKind::Portal) => occupancy
                        .get(&link.from)
                        .or_else(|| occupancy.get(&link.to))
                        .map_or(Traversal::Portal, |&cause| Traversal::Blocked(cause)),
                };
                (id, result)
            })
            .collect();
        let step_risers = grade::step_risers(self, &grades.ramps, &profiles, stepped_faces);
        let beside_ramps = grade::beside_ramps(self, &profiles, ordinary_step_mm);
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
            links,
            traversal,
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

    /// Every authored boundary in edge order. An opening has no blocks. A door has its two
    /// jambs, then the lintel unless the doorway reaches the top of the frame.
    pub fn boundaries(&self) -> &[PlanBoundary] {
        &self.boundaries
    }

    pub fn links(&self) -> &BTreeMap<LinkId, Link> {
        &self.links
    }

    /// Compiled slopes keyed by (lower floor, upper floor).
    pub fn ramps(&self) -> &BTreeMap<(NodeId, NodeId), Ramp> {
        &self.ramps
    }

    /// Maximal equal-pitch runs for drawing a single continuous plane.
    pub fn smooth_runs(&self) -> &[Ramp] {
        self.profiles.runs()
    }

    /// Junctions and their adjoining floors use these triangles instead of full-width planes.
    pub fn floor_facets(&self) -> &[Facet] {
        self.profiles.facets()
    }

    /// Heights above the floor at the two ends of a sloping side, in increasing coordinate order.
    pub fn side_rises(&self, id: NodeId, side: Side) -> Option<[f64; 2]> {
        self.profiles.edge(id, side)
    }

    /// Rises from the floor center to the first corner, midpoint and last corner in coordinate order.
    pub fn side_profile(&self, id: NodeId, side: Side) -> [f64; 3] {
        self.profiles.side_profile(id, side)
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
                    || grade::walk_route(from, to, self.dimensions).meters(),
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
        if let Traversal::Blocked(cause) = self.revision.traversal[&id] {
            return Err(FollowError::Blocked(cause));
        }
        if !permit(link) {
            return Err(FollowError::Denied);
        }
        self.current = link.to;
        Ok(())
    }
}
