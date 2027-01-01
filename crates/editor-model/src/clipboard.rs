//! Rectangle selection and the structural clipboard (S6, #46).
//!
//! A [`Clipboard`] holds floors and authored boundaries, and the directed portals and painted
//! finishes whose two endpoint floors are both copied. Connections with an endpoint outside the copy,
//! custom layout surfaces, anchors and the map's Start are left out. Its coordinates are relative
//! to the copied frame's north-west corner, and heights are relative to the lowest copied floor
//! or side, so the same value can be placed on any map at any height.

use crate::editable_elevation;
use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Finish, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::SurfaceRef;
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use std::collections::{BTreeMap, BTreeSet};

/// An inclusive rectangle of cells.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CellRect {
    pub min: (i32, i32),
    pub max: (i32, i32),
}

impl CellRect {
    /// The rectangle between two cells, in any order.
    pub fn spanning(a: (i32, i32), b: (i32, i32)) -> Self {
        Self {
            min: (a.0.min(b.0), a.1.min(b.1)),
            max: (a.0.max(b.0), a.1.max(b.1)),
        }
    }

    pub fn width(self) -> u64 {
        (i64::from(self.max.0) - i64::from(self.min.0) + 1) as u64
    }

    pub fn depth(self) -> u64 {
        (i64::from(self.max.1) - i64::from(self.min.1) + 1) as u64
    }

    pub fn contains(self, (x, z): (i32, i32)) -> bool {
        (self.min.0..=self.max.0).contains(&x) && (self.min.1..=self.max.1).contains(&z)
    }

    /// Whether the side lies inside the rectangle or on its perimeter.
    pub fn contains_edge(self, edge: Edge) -> bool {
        let x = i64::from(self.min.0)..=i64::from(self.max.0) + 1;
        let z = i64::from(self.min.1)..=i64::from(self.max.1) + 1;
        edge.endpoints()
            .iter()
            .all(|[px, pz]| x.contains(px) && z.contains(pz))
    }
}

/// Which heights a selection takes. Several floors can share a horizontal cell.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Levels {
    /// The exact elevation that is active when the selection is used.
    #[default]
    Active,
    /// Every exact elevation from the first to the second, inclusive.
    Range(Elevation, Elevation),
}

impl Levels {
    pub fn contains(self, active: Elevation, level: Elevation) -> bool {
        match self {
            Self::Active => level == active,
            Self::Range(a, b) => (a.min(b)..=a.max(b)).contains(&level),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Filter {
    pub floors: bool,
    pub boundaries: bool,
}

impl Default for Filter {
    fn default() -> Self {
        Self {
            floors: true,
            boundaries: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Selection {
    pub area: CellRect,
    pub levels: Levels,
    pub filter: Filter,
}

/// The authored records a selection covers on one revision.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Contents {
    pub floors: Vec<NodeId>,
    pub boundaries: Vec<Edge>,
}

impl Contents {
    pub fn is_empty(&self) -> bool {
        self.floors.is_empty() && self.boundaries.is_empty()
    }
}

impl Selection {
    /// Floors whose cell is inside the area, and painted sides inside it or on its perimeter,
    /// at the selected heights. All saved boundaries use the same selection rule.
    pub fn contents(&self, map: &Dungeon, active: Elevation) -> Contents {
        let level = |level| self.levels.contains(active, level);
        let floors = if self.filter.floors {
            map.floors()
                .iter()
                .filter(|(_, cell)| level(cell.level) && self.area.contains((cell.x, cell.z)))
                .map(|(&id, _)| id)
                .collect()
        } else {
            Vec::new()
        };
        let boundaries = if self.filter.boundaries {
            map.boundaries()
                .keys()
                .filter(|edge| level(edge.level()) && self.area.contains_edge(**edge))
                .copied()
                .collect()
        } else {
            Vec::new()
        };
        Contents { floors, boundaries }
    }
}

/// Records a copy did not take with it. The editor names them.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LeftOut {
    /// Painted finishes with exactly one endpoint in the copy.
    pub steps: usize,
    pub ramps: usize,
    pub portals: usize,
    pub surfaces: usize,
    pub anchors: usize,
    pub start: bool,
}

impl LeftOut {
    pub fn any(&self) -> bool {
        *self != Self::default()
    }

    /// "2 portals and the Start", or None when nothing was left out.
    pub fn describe(&self) -> Option<String> {
        let mut parts = Vec::new();
        let mut count = |n: usize, one: &str, many: &str| {
            if n > 0 {
                parts.push(format!("{n} {}", if n == 1 { one } else { many }));
            }
        };
        count(self.steps, "Step", "Steps");
        count(self.ramps, "Ramp", "Ramps");
        count(self.portals, "portal", "portals");
        count(self.surfaces, "custom surface", "custom surfaces");
        count(self.anchors, "anchor", "anchors");
        if self.start {
            parts.push("the Start".into());
        }
        join(parts)
    }
}

fn join(mut parts: Vec<String>) -> Option<String> {
    let last = parts.pop()?;
    Some(if parts.is_empty() {
        last
    } else {
        format!("{} and {last}", parts.join(", "))
    })
}

/// One floor, `x` and `z` in cells from the frame's north-west corner.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct ClipFloor {
    pub x: i64,
    pub z: i64,
    /// Tenths of a level above the lowest copied floor or side.
    pub rise: i32,
    pub smooth_uphill: bool,
}

impl ClipFloor {
    fn endpoint(self) -> ClipEndpoint {
        ClipEndpoint {
            x: self.x,
            z: self.z,
            rise: self.rise,
        }
    }
}

// A clipboard-local floor key, never an identity from the source map.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct ClipEndpoint {
    x: i64,
    z: i64,
    rise: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct ClipPortal {
    from: ClipEndpoint,
    to: ClipEndpoint,
}

/// One painted side between two grid corners, ordered west to east or north to south.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClipBoundary {
    pub a: (i64, i64),
    pub b: (i64, i64),
    pub rise: i32,
    pub kind: BoundaryKind,
}

impl ClipBoundary {
    fn key(&self) -> ((i64, i64), (i64, i64), i32) {
        (self.a, self.b, self.rise)
    }
}

/// Copied architecture. Values are canonical: equal content compares equal, whatever map,
/// position or IDs it came from.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Clipboard {
    /// The frame's size in cells. Contents touch every side of the frame.
    width: i64,
    depth: i64,
    floors: Vec<ClipFloor>,
    boundaries: Vec<ClipBoundary>,
    portals: Vec<ClipPortal>,
    finishes: Vec<([ClipEndpoint; 2], Finish)>,
    left_out: LeftOut,
}

impl Clipboard {
    /// Copy what `selection` covers. Heights are kept relative to the lowest copied floor or
    /// side, which is the height a paste places at. None when it covers no floor or painted
    /// side.
    pub fn copy(map: &Dungeon, selection: &Selection, active: Elevation) -> Option<Self> {
        let contents = selection.contents(map, active);
        if contents.is_empty() {
            return None;
        }
        let cells: Vec<_> = contents.floors.iter().map(|id| map.floors()[id]).collect();
        let corners = cells
            .iter()
            .flat_map(|c| {
                let (x, z) = (i64::from(c.x), i64::from(c.z));
                [(x, z), (x + 1, z + 1)]
            })
            .chain(
                contents
                    .boundaries
                    .iter()
                    .flat_map(|edge| edge.endpoints().map(|[x, z]| (x, z))),
            );
        let (mut min, mut max) = ((i64::MAX, i64::MAX), (i64::MIN, i64::MIN));
        for (x, z) in corners {
            min = (min.0.min(x), min.1.min(z));
            max = (max.0.max(x), max.1.max(z));
        }
        let reference = cells
            .iter()
            .map(|cell| cell.level)
            .chain(contents.boundaries.iter().map(|edge| edge.level()))
            .min()
            .expect("the copy is not empty");
        let rise = |level: Elevation| level.tenths() - reference.tenths();
        let floors: Vec<_> = contents
            .floors
            .iter()
            .zip(&cells)
            .map(|(&id, cell)| ClipFloor {
                x: i64::from(cell.x) - min.0,
                z: i64::from(cell.z) - min.1,
                rise: rise(cell.level),
                smooth_uphill: map.smooth_uphill(id),
            })
            .collect();
        let boundaries = contents
            .boundaries
            .iter()
            .map(|&edge| {
                let [[ax, az], [bx, bz]] = edge.endpoints();
                ClipBoundary {
                    a: (ax - min.0, az - min.1),
                    b: (bx - min.0, bz - min.1),
                    rise: rise(edge.level()),
                    kind: map.boundaries()[&edge].kind,
                }
            })
            .collect();
        let endpoints: BTreeMap<_, _> = contents
            .floors
            .iter()
            .copied()
            .zip(floors.iter().map(|floor| floor.endpoint()))
            .collect();
        let finishes = map
            .finishes()
            .filter_map(|(a, b, f)| Some(([*endpoints.get(&a)?, *endpoints.get(&b)?], f)))
            .collect();
        let portals: Vec<_> = map
            .transitions()
            .values()
            .filter(|t| t.kind == TransitionKind::Portal)
            .filter_map(|t| {
                Some(ClipPortal {
                    from: *endpoints.get(&t.from)?,
                    to: *endpoints.get(&t.to)?,
                })
            })
            .collect();
        let mut omitted = left_out(map, selection, active, &contents.floors);
        // Every copied portal was among the incident portals counted by left_out.
        omitted.portals -= portals.len();
        let mut copy = Self {
            width: max.0 - min.0,
            depth: max.1 - min.1,
            floors,
            boundaries,
            portals,
            finishes,
            left_out: omitted,
        };
        copy.normalize();
        Some(copy)
    }

    fn normalize(&mut self) {
        self.floors.sort_unstable();
        self.boundaries.sort_unstable_by_key(ClipBoundary::key);
        self.portals.sort_unstable();
        for (pair, _) in &mut self.finishes {
            pair.sort_unstable();
        }
        self.finishes.sort_unstable();
    }

    pub fn width(&self) -> i64 {
        self.width
    }

    pub fn depth(&self) -> i64 {
        self.depth
    }

    pub fn floors(&self) -> &[ClipFloor] {
        &self.floors
    }

    pub fn boundaries(&self) -> &[ClipBoundary] {
        &self.boundaries
    }

    /// Number of internal directed portals this clipboard carries.
    pub fn portal_count(&self) -> usize {
        self.portals.len()
    }

    /// What the copy did not take with it.
    pub fn left_out(&self) -> LeftOut {
        self.left_out
    }

    /// Turn a quarter clockwise as seen on the Map View (north up), about the frame's centre.
    pub fn rotated_clockwise(&self) -> Self {
        let depth = self.depth;
        self.mapped(
            depth,
            self.width,
            |x, z| (depth - z, x),
            |x, z| (depth - 1 - z, x),
        )
    }

    /// Reflect east to west about the frame's vertical centre line.
    pub fn mirrored(&self) -> Self {
        let width = self.width;
        self.mapped(
            width,
            self.depth,
            |x, z| (width - x, z),
            |x, z| (width - 1 - x, z),
        )
    }

    fn mapped(
        &self,
        width: i64,
        depth: i64,
        corner: impl Fn(i64, i64) -> (i64, i64),
        cell: impl Fn(i64, i64) -> (i64, i64),
    ) -> Self {
        let floors = self
            .floors
            .iter()
            .map(|f| {
                let (x, z) = cell(f.x, f.z);
                ClipFloor { x, z, ..*f }
            })
            .collect();
        let boundaries = self
            .boundaries
            .iter()
            .map(|b| {
                let (a, b2) = (corner(b.a.0, b.a.1), corner(b.b.0, b.b.1));
                ClipBoundary {
                    a: a.min(b2),
                    b: a.max(b2),
                    ..*b
                }
            })
            .collect();
        let endpoint = |point: ClipEndpoint| {
            let (x, z) = cell(point.x, point.z);
            ClipEndpoint { x, z, ..point }
        };
        let portals = self
            .portals
            .iter()
            .map(|portal| ClipPortal {
                from: endpoint(portal.from),
                to: endpoint(portal.to),
            })
            .collect();
        let mut copy = Self {
            width,
            depth,
            floors,
            boundaries,
            portals,
            finishes: self
                .finishes
                .iter()
                .map(|(ends, f)| (ends.map(endpoint), *f))
                .collect(),
            left_out: self.left_out,
        };
        copy.normalize();
        copy
    }

    /// The frame's north-west corner that centres the copy on `point` (cell units, x east,
    /// z south), snapped to the grid. The centre is the anchor, so turning and mirroring keep
    /// the copy in place.
    pub fn origin_for(&self, (px, pz): (f32, f32)) -> (i64, i64) {
        let snap = |p: f32, size: i64| {
            let corner = (f64::from(p) - size as f64 / 2.0 + 0.5).floor();
            corner.clamp(i64::MIN as f64 / 4.0, i64::MAX as f64 / 4.0) as i64
        };
        (snap(px, self.width), snap(pz, self.depth))
    }

    /// The frame's centre in cell units for a frame placed at `origin`.
    pub fn anchor(&self, origin: (i64, i64)) -> (f64, f64) {
        (
            origin.0 as f64 + self.width as f64 / 2.0,
            origin.1 as f64 + self.depth as f64 / 2.0,
        )
    }

    /// Lay the copy on `map` with its frame's north-west corner at `origin` and its lowest
    /// floor or side at `level`. Nothing changes until the placement is committed, and a placement
    /// with a problem cannot be committed.
    pub fn place(&self, map: &Dungeon, origin: (i64, i64), level: Elevation) -> Placement {
        let mut problems = Vec::new();
        let mut floors = Vec::with_capacity(self.floors.len());
        let mut edits = Vec::new();
        let mut placed: BTreeMap<Cell, NodeId> = BTreeMap::new();
        let mut next_node = map.next_node_id().map(|id| id.0);
        for floor in &self.floors {
            let cell = cell_at(origin, (floor.x, floor.z), level, floor.rise);
            let Some(cell) = cell else {
                problems.push(Problem::OutOfRange);
                continue;
            };
            let ok = if !editable_elevation(cell.level) {
                problems.push(Problem::NotEditable(cell));
                false
            } else if map.at(cell).is_some() {
                problems.push(Problem::Occupied(cell));
                false
            } else {
                true
            };
            floors.push((cell, ok));
            if !ok {
                continue;
            }
            let Some(id) = next_node else {
                problems.push(Problem::IdExhausted);
                continue;
            };
            next_node = id.checked_add(1);
            placed.insert(cell, NodeId(id));
            edits.push(Edit::Paint(NodeId(id), cell));
            if floor.smooth_uphill {
                edits.push(Edit::SetSmoothUphill(NodeId(id), true));
            }
        }
        let mut boundaries = Vec::with_capacity(self.boundaries.len());
        let mut next_boundary = map.next_boundary_id().map(|id| id.0);
        for boundary in &self.boundaries {
            let Some((cells, edge)) = boundary_at(origin, boundary, level) else {
                problems.push(Problem::OutOfRange);
                continue;
            };
            let owner = cells
                .iter()
                .find_map(|(cell, side)| placed.get(cell).map(|&id| (id, *side)))
                .or_else(|| {
                    cells
                        .iter()
                        .find_map(|(cell, side)| map.at(*cell).map(|id| (id, *side)))
                });
            let existing = map.boundaries().get(&edge).map(|b| b.kind);
            let state = if !editable_elevation(edge.level()) {
                problems.push(Problem::NotEditable(cells[0].0));
                SideState::Blocked
            } else if existing == Some(boundary.kind)
                || (boundary.kind == BoundaryKind::Wall
                    && matches!(existing, Some(BoundaryKind::Door | BoundaryKind::Opening)))
            {
                SideState::Kept
            } else if existing.is_some() {
                problems.push(Problem::EdgeOccupied(edge));
                SideState::Blocked
            } else if owner.is_none() {
                problems.push(Problem::NoFloor(edge));
                SideState::Blocked
            } else {
                SideState::New
            };
            // A kept side is the existing authored object, not a ghost of the
            // copied kind. In particular, a skipped Wall must show the Door or
            // Opening which will remain on the map.
            let kind = if state == SideState::Kept {
                existing.expect("a kept side exists")
            } else {
                boundary.kind
            };
            boundaries.push((edge, kind, state));
            let (Some((node, side)), SideState::New) = (owner, state) else {
                continue;
            };
            let Some(id) = next_boundary else {
                problems.push(Problem::IdExhausted);
                continue;
            };
            next_boundary = id.checked_add(1);
            edits.push(Edit::SetBoundary(
                node,
                side,
                Boundary {
                    id: BoundaryId(id),
                    kind: boundary.kind,
                },
            ));
        }
        // Finishes and portals travel only with both endpoints.
        if problems.is_empty() {
            let resolve = |end: ClipEndpoint| {
                cell_at(origin, (end.x, end.z), level, end.rise)
                    .and_then(|cell| placed.get(&cell).copied())
                    .expect("copied endpoints belong to copied floors")
            };
            for &([a, b], finish) in &self.finishes {
                edits.push(Edit::SetFinish(resolve(a), resolve(b), finish));
            }
            let mut next_transition = map.next_transition_id().map(|id| id.0);
            for portal in &self.portals {
                let Some(id) = next_transition else {
                    problems.push(Problem::IdExhausted);
                    break;
                };
                next_transition = id.checked_add(1);
                edits.push(Edit::AddTransition(Transition {
                    id: TransitionId(id),
                    from: resolve(portal.from),
                    to: resolve(portal.to),
                    kind: TransitionKind::Portal,
                }));
            }
        }
        Placement {
            origin,
            level,
            floors,
            boundaries,
            problems,
            edits,
        }
    }
}

fn cell_at(origin: (i64, i64), (x, z): (i64, i64), level: Elevation, rise: i32) -> Option<Cell> {
    Some(Cell {
        x: i32::try_from(origin.0.checked_add(x)?).ok()?,
        z: i32::try_from(origin.1.checked_add(z)?).ok()?,
        level: Elevation::from_tenths(level.tenths().checked_add(rise)?)?,
    })
}

/// The cells on both sides of a placed side, each with its side facing the edge, and the edge.
fn boundary_at(
    origin: (i64, i64),
    b: &ClipBoundary,
    level: Elevation,
) -> Option<(Vec<(Cell, Side)>, Edge)> {
    let vertical = b.a.0 == b.b.0;
    // The cell east or south of the side, and the cell west or north of it.
    let (after, after_side, before, before_side) = if vertical {
        ((b.a.0, b.a.1), Side::West, (b.a.0 - 1, b.a.1), Side::East)
    } else {
        ((b.a.0, b.a.1), Side::North, (b.a.0, b.a.1 - 1), Side::South)
    };
    let cells: Vec<_> = [(after, after_side), (before, before_side)]
        .into_iter()
        .filter_map(|(at, side)| Some((cell_at(origin, at, level, b.rise)?, side)))
        .collect();
    let edge = cells.first().map(|&(cell, side)| cell.edge(side))?;
    Some((cells, edge))
}

/// How a copied side lands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SideState {
    /// A new painted side with a fresh ID.
    New,
    /// A matching side, or a Door or Opening protected from a copied Wall,
    /// already exists and stays as it is.
    Kept,
    Blocked,
}

/// Why a placement cannot be committed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Problem {
    Occupied(Cell),
    /// A different painted side is already there. Paste never replaces one.
    EdgeOccupied(Edge),
    /// A copied side with no floor on either side at its height.
    NoFloor(Edge),
    NotEditable(Cell),
    OutOfRange,
    IdExhausted,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Occupied(cell) => write!(
                f,
                "a floor is already at {}, {} elevation {}",
                cell.x, cell.z, cell.level
            ),
            Self::EdgeOccupied(_) => f.write_str("a different wall, door or opening is in the way"),
            Self::NoFloor(_) => f.write_str("a copied side would have no floor next to it"),
            Self::NotEditable(cell) => write!(
                f,
                "elevation {} is outside the editable elevations",
                cell.level
            ),
            Self::OutOfRange => f.write_str("it would go past the edge of the map's coordinates"),
            Self::IdExhausted => f.write_str("the map has no free IDs left"),
        }
    }
}

/// A clipboard laid on one map revision.
#[derive(Clone, Debug)]
pub struct Placement {
    pub origin: (i64, i64),
    pub level: Elevation,
    /// Each destination cell, and whether it is free.
    pub floors: Vec<(Cell, bool)>,
    /// Destination sides and their preview kinds. For Kept, the kind is the
    /// existing authored side's kind, which can differ from the copied Wall.
    pub boundaries: Vec<(Edge, BoundaryKind, SideState)>,
    pub problems: Vec<Problem>,
    edits: Vec<Edit>,
}

impl Placement {
    pub fn valid(&self) -> bool {
        self.problems.is_empty()
    }

    pub fn edits(&self) -> &[Edit] {
        &self.edits
    }
}

/// Only stored finishes across the selection's boundary are omitted or lost.
/// A pair wholly inside or wholly outside is not a dependent loss.
fn crossing_finishes(map: &Dungeon, floors: &BTreeSet<NodeId>) -> (usize, usize) {
    let (mut steps, mut ramps) = (0, 0);
    if !floors.is_empty() {
        for (a, b, finish) in map.finishes() {
            if floors.contains(&a) == floors.contains(&b) {
                continue;
            }
            match finish {
                Finish::Step => steps += 1,
                Finish::Ramp => ramps += 1,
            }
        }
    }
    (steps, ramps)
}

fn left_out(map: &Dungeon, selection: &Selection, active: Elevation, floors: &[NodeId]) -> LeftOut {
    let floors: BTreeSet<NodeId> = floors.iter().copied().collect();
    let mut out = LeftOut {
        start: map.start().is_some_and(|id| floors.contains(&id)),
        ..LeftOut::default()
    };
    if floors.is_empty() {
        return out;
    }
    (out.steps, out.ramps) = crossing_finishes(map, &floors);
    for t in map.transitions().values() {
        if floors.contains(&t.from) || floors.contains(&t.to) {
            match t.kind {
                TransitionKind::Portal => out.portals += 1,
            }
        }
    }
    let layout = map.layout();
    let width = i64::from(layout.subdivisions());
    let area = selection.area;
    let (min, max) = (
        [i64::from(area.min.0) * width, i64::from(area.min.1) * width],
        [
            (i64::from(area.max.0) + 1) * width,
            (i64::from(area.max.1) + 1) * width,
        ],
    );
    let surfaces: BTreeSet<_> = layout
        .custom_surfaces()
        .iter()
        .filter(|(_, s)| {
            selection.levels.contains(active, s.level)
                && s.min[0] < max[0]
                && min[0] < s.max[0]
                && s.min[1] < max[1]
                && min[1] < s.max[1]
        })
        .map(|(&id, _)| id)
        .collect();
    out.surfaces = surfaces.len();
    out.anchors = layout
        .records()
        .anchors
        .iter()
        .filter(|(_, a)| match a.owner {
            SurfaceRef::Floor(id) => floors.contains(&id),
            SurfaceRef::Custom(id) => surfaces.contains(&id),
        })
        .count();
    out
}

/// Records that removing a selection takes with it, beyond what was selected.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Dependents {
    pub boundaries: usize,
    /// Selected walls, doors and openings beside a floor that stays, when floors were selected
    /// too: they belong to a floor the person didn't pick.
    pub kept_floor_sides: usize,
    /// Painted finishes with one erased floor and one floor that stays.
    pub steps: usize,
    pub ramps: usize,
    pub portals: usize,
    pub anchors: usize,
    pub start: bool,
}

impl Dependents {
    pub fn any(&self) -> bool {
        *self != Self::default()
    }

    pub fn describe(&self) -> Option<String> {
        let mut parts = Vec::new();
        let mut count = |n: usize, one: &str, many: &str| {
            if n > 0 {
                parts.push(format!("{n} {}", if n == 1 { one } else { many }));
            }
        };
        count(
            self.boundaries,
            "unselected wall, door or opening",
            "unselected walls, doors or openings",
        );
        count(
            self.kept_floor_sides,
            "wall, door or opening of a floor you keep",
            "walls, doors or openings of floors you keep",
        );
        count(self.steps, "Step", "Steps");
        count(self.ramps, "Ramp", "Ramps");
        count(self.portals, "portal", "portals");
        count(self.anchors, "anchor", "anchors");
        if self.start {
            parts.push("the Start".into());
        }
        join(parts)
    }
}

/// Removing a selection from one revision: painted sides first, then floors, as one transaction.
#[derive(Clone, Debug)]
pub struct Removal {
    pub floors: usize,
    pub boundaries: usize,
    pub dependents: Dependents,
    /// The `dependents` portals that join two removed floors. A cut's copy carries them.
    inner_portals: usize,
    pub(crate) edits: Vec<Edit>,
    /// The map and revision it was planned on.
    pub(crate) at: Option<(bdrpg::project::MapId, u64)>,
    /// Every selected record is at an editable elevation.
    pub(crate) editable: bool,
}

impl Removal {
    /// None when the selection covers nothing. `floors` says whether the selection takes floors:
    /// a side picked alone is what was asked for, but one taken along with floors may belong to
    /// a floor outside the selection.
    pub fn plan(map: &Dungeon, contents: &Contents, floors: bool) -> Option<Self> {
        if contents.is_empty() {
            return None;
        }
        let mut edits = Vec::with_capacity(contents.boundaries.len() + contents.floors.len());
        // The two cells either side of a painted side, at its elevation.
        let beside = |edge: Edge| {
            let [[ax, az], [bx, _]] = edge.endpoints();
            let vertical = ax == bx;
            [
                (ax, az, if vertical { Side::West } else { Side::North }),
                if vertical {
                    (ax - 1, az, Side::East)
                } else {
                    (ax, az - 1, Side::South)
                },
            ]
            .into_iter()
            .filter_map(move |(x, z, side)| {
                let cell = Cell {
                    x: i32::try_from(x).ok()?,
                    z: i32::try_from(z).ok()?,
                    level: edge.level(),
                };
                Some((cell, side))
            })
        };
        for &edge in &contents.boundaries {
            let owner = beside(edge)
                .find_map(|(cell, side)| Some((map.at(cell)?, side)))
                .expect("a painted side has a floor beside it");
            edits.push(Edit::ClearBoundary(owner.0, owner.1));
        }
        edits.extend(contents.floors.iter().map(|&id| Edit::Erase(id)));
        let after = map
            .edited(&edits)
            .expect("erasing and clearing existing records is always valid");
        let selected: BTreeSet<_> = contents.boundaries.iter().copied().collect();
        let erased: BTreeSet<_> = contents.floors.iter().copied().collect();
        let (steps, ramps) = crossing_finishes(map, &erased);
        let mut dependents = Dependents {
            steps,
            ramps,
            boundaries: map
                .boundaries()
                .keys()
                .filter(|edge| !selected.contains(edge) && !after.boundaries().contains_key(edge))
                .count(),
            kept_floor_sides: if floors {
                contents
                    .boundaries
                    .iter()
                    .filter(|&&edge| beside(edge).any(|(cell, _)| after.at(cell).is_some()))
                    .count()
            } else {
                0
            },
            start: map.start().is_some_and(|id| erased.contains(&id)),
            anchors: map
                .layout()
                .records()
                .anchors
                .iter()
                .filter(|(_, a)| matches!(a.owner, SurfaceRef::Floor(id) if erased.contains(&id)))
                .count(),
            ..Dependents::default()
        };
        let mut inner_portals = 0;
        for (id, t) in map.transitions() {
            if !after.transitions().contains_key(id) {
                match t.kind {
                    TransitionKind::Portal => {
                        dependents.portals += 1;
                        if erased.contains(&t.from) && erased.contains(&t.to) {
                            inner_portals += 1;
                        }
                    }
                }
            }
        }
        Some(Self {
            floors: contents.floors.len(),
            boundaries: contents.boundaries.len(),
            dependents,
            inner_portals,
            edits,
            at: None,
            editable: true,
        })
    }

    pub fn edits(&self) -> &[Edit] {
        &self.edits
    }

    /// What a cut or a delete loses beyond the selection. A cut keeps the portals its copy
    /// carries. A finish between two selected floors is already part of the selection.
    pub fn losses(&self, cut: bool) -> Dependents {
        let kept = if cut { self.inner_portals } else { 0 };
        Dependents {
            portals: self.dependents.portals - kept,
            ..self.dependents
        }
    }

    /// Whether every selected record is at an editable elevation.
    pub fn editable(&self) -> bool {
        self.editable
    }
}

/// The paste preview's turn and reflection, for display. Mirroring is applied first.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Orientation {
    /// Clockwise quarter turns, 0 to 3.
    pub turns: u8,
    pub mirrored: bool,
}

impl Orientation {
    pub fn rotated_clockwise(self) -> Self {
        Self {
            turns: (self.turns + 1) % 4,
            ..self
        }
    }

    /// M·R^k = R^(4-k)·M, so mirroring after a turn reverses the turn.
    pub fn mirrored(self) -> Self {
        Self {
            turns: (4 - self.turns) % 4,
            mirrored: !self.mirrored,
        }
    }

    pub fn degrees(self) -> u16 {
        u16::from(self.turns) * 90
    }
}
