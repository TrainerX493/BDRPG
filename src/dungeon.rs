//! Sparse, authored cardinal structures. Only a successful transaction replaces the map.
use crate::chunked::Chunked;
use crate::layout::{Layout, LayoutClaims, LayoutEdit, LayoutError};
use crate::metrics::Dimensions;
use crate::spatial::{Cell, Edge, Elevation, Side};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct NodeId(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct BoundaryId(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct TransitionId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum BoundaryKind {
    Wall,
    Door,
    Opening,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Boundary {
    pub id: BoundaryId,
    pub kind: BoundaryKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TransitionKind {
    Portal,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Transition {
    pub id: TransitionId,
    pub from: NodeId,
    pub to: NodeId,
    pub kind: TransitionKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Finish {
    Step,
    Ramp,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Edit {
    Paint(NodeId, Cell),
    Erase(NodeId),
    Move(NodeId, Cell),
    /// Move selected floors vertically as one group, carrying authored sides
    /// only when all of their original supporters move with the group (#124).
    MoveFloorElevations(Vec<NodeId>, Elevation),
    SetBoundary(NodeId, Side, Boundary),
    Open(NodeId, Side),
    ClearBoundary(NodeId, Side),
    SetExteriorWalls(bool),
    SetDimensions(Dimensions),
    SetSmoothUphill(NodeId, bool),
    SetFinish(NodeId, NodeId, Finish),
    PaintFinish(NodeId, Finish),
    Layout(LayoutEdit),
    AddTransition(Transition),
    RemoveTransition(TransitionId),
    SetStart(Option<NodeId>),
    SetStartFacing(NodeId, Side),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EditError {
    DuplicateNode(NodeId),
    Occupied(Cell),
    AmbiguousFloorReplacement(Cell),
    MissingNode(NodeId),
    NotStart(NodeId),
    DuplicateBoundary(BoundaryId),
    EdgeOccupied(Edge),
    DuplicateTransition(TransitionId),
    DuplicateSmoothUphill(NodeId),
    InvalidFinish(NodeId, NodeId),
    MissingTransition(TransitionId),
    RetiredNode(NodeId),
    RetiredBoundary(BoundaryId),
    RetiredTransition(TransitionId),
    IdExhausted,
    InvalidAllocation,
    InvalidDimensions(&'static str),
    InvalidLayout(LayoutError),
}

/// Whether a validated edit batch changed the document and added an undo step.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EditOutcome {
    Changed,
    Unchanged,
}

/// IDs up to each committed maximum are unavailable to subsequent create commands.
/// None means that no ID was used yet. New IDs start at 1; a record may still hold 0.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Allocations {
    #[cfg_attr(
        not(target_family = "wasm"),
        serde(deserialize_with = "serde::Deserialize::deserialize")
    )]
    pub nodes: Option<u64>,
    #[cfg_attr(
        not(target_family = "wasm"),
        serde(deserialize_with = "serde::Deserialize::deserialize")
    )]
    pub boundaries: Option<u64>,
    #[cfg_attr(
        not(target_family = "wasm"),
        serde(deserialize_with = "serde::Deserialize::deserialize")
    )]
    pub transitions: Option<u64>,
}

impl Allocations {
    pub(crate) fn union(self, other: Self) -> Self {
        Self {
            nodes: self.nodes.max(other.nodes),
            boundaries: self.boundaries.max(other.boundaries),
            transitions: self.transitions.max(other.transitions),
        }
    }
}

fn next_id(last: Option<u64>) -> Option<u64> {
    last.map_or(Some(1), |id| id.checked_add(1))
}

// A transaction may create fresh IDs in any order.
// Remember its claims through erasures; only commit the maxima on success.
struct Claims {
    nodes: BTreeSet<NodeId>,
    boundaries: BTreeSet<BoundaryId>,
    transitions: BTreeSet<TransitionId>,
    layout: LayoutClaims,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Dungeon {
    pub(crate) allocations: Allocations,
    pub(crate) layout: Layout,
    pub(crate) dimensions: Dimensions,
    pub(crate) exterior_walls: bool,
    floors: Chunked<NodeId, Cell>,
    smooth_uphill: Chunked<NodeId, ()>,
    finishes: Chunked<(NodeId, NodeId), Finish>,
    occupants: Chunked<Cell, NodeId>,
    boundaries: Chunked<Edge, Boundary>,
    boundary_ids: Chunked<BoundaryId, ()>,
    transitions: BTreeMap<TransitionId, Transition>,
    start: Option<(NodeId, Side)>,
}

impl Dungeon {
    pub fn layout(&self) -> &Layout {
        &self.layout
    }
    pub fn dimensions(&self) -> Dimensions {
        self.dimensions
    }
    pub fn smooth_uphill(&self, id: NodeId) -> bool {
        self.smooth_uphill.contains_key(&id)
    }
    pub fn smooth_uphill_tiles(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.smooth_uphill.keys().copied()
    }
    pub fn finish(&self, a: NodeId, b: NodeId) -> Option<Finish> {
        self.finishes.get(&(a.min(b), a.max(b))).copied()
    }

    pub fn finishes(&self) -> impl Iterator<Item = (NodeId, NodeId, Finish)> + '_ {
        self.finishes
            .iter()
            .map(|(&(a, b), &finish)| (a, b, finish))
    }

    fn forget_finishes(&mut self, id: NodeId, cell: Cell) {
        if self.finishes.is_empty() {
            return;
        }
        for column in Side::ALL.into_iter().filter_map(|side| cell.neighbor(side)) {
            let others: Vec<_> = self
                .floors_within_ticks(column, u32::MAX)
                .map(|(_, other)| other)
                .collect();
            for other in others {
                self.finishes.remove(&(id.min(other), id.max(other)));
            }
        }
    }

    /// Match both faces before walls and clearance. A stack must never pick a winner by ID.
    pub fn finish_neighbor(&self, id: NodeId, side: Side) -> Option<NodeId> {
        let unique = |at: Cell| {
            let mut floors =
                self.floors_within_ticks(at, crate::navigation::DEFAULT_ORDINARY_STEP_TICKS);
            let first = floors.next()?;
            floors.next().is_none().then_some(first)
        };
        let (other, to) = unique(self.floors.get(&id)?.neighbor(side)?)?;
        unique(other.neighbor(side.opposite())?).map(|_| to)
    }

    pub fn exterior_walls(&self) -> bool {
        self.exterior_walls
    }
    pub fn next_node_id(&self) -> Option<NodeId> {
        next_id(self.allocations.nodes).map(NodeId)
    }
    pub fn next_boundary_id(&self) -> Option<BoundaryId> {
        next_id(self.allocations.boundaries).map(BoundaryId)
    }
    pub fn next_transition_id(&self) -> Option<TransitionId> {
        next_id(self.allocations.transitions).map(TransitionId)
    }
    pub fn floors(&self) -> &Chunked<NodeId, Cell> {
        &self.floors
    }

    pub fn boundaries(&self) -> &Chunked<Edge, Boundary> {
        &self.boundaries
    }

    pub fn transitions(&self) -> &BTreeMap<TransitionId, Transition> {
        &self.transitions
    }

    pub fn start(&self) -> Option<NodeId> {
        self.start.map(|(id, _)| id)
    }

    pub fn start_facing(&self) -> Option<Side> {
        self.start.map(|(_, facing)| facing)
    }

    pub fn at(&self, cell: Cell) -> Option<NodeId> {
        self.occupants.get(&cell).copied()
    }

    /// Is there any painted floor at these horizontal coordinates?
    pub(crate) fn has_floor_column(&self, around: Cell) -> bool {
        let low = Cell {
            level: Elevation::from_level(i16::MIN),
            ..around
        };
        let high = Cell {
            level: Elevation::from_level(i16::MAX),
            ..around
        };
        self.occupants.range(low..=high).next().is_some()
    }

    /// Floors in `around`'s column within the selected ordinary graph admission limit.
    pub(crate) fn within_step(
        &self,
        around: Cell,
        ordinary_step_mm: u32,
    ) -> impl Iterator<Item = (Cell, NodeId)> + '_ {
        // Clamp before converting and adding to the existing elevation.
        let reach = (i64::from(ordinary_step_mm) * 10 / i64::from(self.dimensions.elevation_mm))
            .min(i64::from(Elevation::MAX_TENTHS - Elevation::MIN_TENTHS))
            as u32;
        self.floors_within_ticks(around, reach)
    }

    /// All floors in this exact horizontal column within an inclusive elevation difference.
    pub fn floors_within_ticks(
        &self,
        around: Cell,
        reach: u32,
    ) -> impl Iterator<Item = (Cell, NodeId)> + '_ {
        let reach = reach.min((Elevation::MAX_TENTHS - Elevation::MIN_TENTHS) as u32) as i32;
        let bound = |offset: i32| Cell {
            level: Elevation::from_tenths(
                (around.level.tenths() + offset)
                    .clamp(Elevation::MIN_TENTHS, Elevation::MAX_TENTHS),
            )
            .expect("clamped elevation"),
            ..around
        };
        self.occupants
            .range(bound(-reach)..=bound(reach))
            .map(|(&cell, &id)| (cell, id))
    }

    /// Whether an upright face can close the gap between two neighboring floors:
    /// neither has another floor in its own column that is close enough to step
    /// to from the other one and lower than the higher of the two. Such a floor
    /// would be the nearer one, or leave open space below the higher one.
    pub(crate) fn closes_gap(&self, a: Cell, b: Cell, ordinary_step_mm: u32) -> bool {
        let top = a.level.max(b.level);
        [(a, b), (b, a)].into_iter().all(|(own, other)| {
            let around = Cell {
                level: other.level,
                ..own
            };
            self.within_step(around, ordinary_step_mm)
                .all(|(cell, _)| cell == own || cell.level >= top)
        })
    }

    fn cell(&self, id: NodeId) -> Result<Cell, EditError> {
        self.floors
            .get(&id)
            .copied()
            .ok_or(EditError::MissingNode(id))
    }

    fn remove_boundary(&mut self, edge: Edge) {
        if let Some(boundary) = self.boundaries.remove(&edge) {
            self.boundary_ids.remove(&boundary.id);
        }
    }

    fn vacate(&mut self, cell: Cell) {
        self.occupants.remove(&cell);
        for side in Side::ALL {
            if cell.neighbor(side).and_then(|n| self.at(n)).is_none() {
                self.remove_boundary(cell.edge(side));
            }
        }
    }

    /// Preflight a simultaneous vertical move against the original supporters.
    /// No boundary is retired/recreated: transfer the existing record, keeping
    /// its live ID, only if every original supporter moves to the same new level.
    fn move_floor_elevations(
        &mut self,
        ids: &[NodeId],
        elevation: Elevation,
    ) -> Result<(), EditError> {
        let mut seen = BTreeSet::new();
        let mut moves = BTreeMap::new();
        let mut destinations = BTreeSet::new();
        for &id in ids {
            if !seen.insert(id) {
                return Err(EditError::DuplicateNode(id));
            }
            let old = self.cell(id)?;
            if old.level == elevation {
                continue;
            }
            let to = Cell {
                level: elevation,
                ..old
            };
            if self.at(to).is_some() || !destinations.insert(to) {
                return Err(EditError::Occupied(to));
            }
            moves.insert(id, (old, to));
        }

        let mut carried = BTreeSet::new();
        let mut new_edges = BTreeSet::new();
        let mut transfers = Vec::new();
        for &(old, to) in moves.values() {
            for side in Side::ALL {
                let from = old.edge(side);
                let Some(&boundary) = self.boundaries.get(&from) else {
                    continue;
                };
                if old
                    .neighbor(side)
                    .and_then(|c| self.at(c))
                    .is_some_and(|neighbor| !moves.contains_key(&neighbor))
                    || !carried.insert(from)
                {
                    continue;
                }
                let target = to.edge(side);
                if self.boundaries.contains_key(&target) || !new_edges.insert(target) {
                    return Err(EditError::EdgeOccupied(target));
                }
                transfers.push((from, target, boundary));
            }
        }

        // The preflight is complete. Unlike vacate(), which implements ordinary
        // Move's former behavior, this group retains or transfers every affected
        // boundary. The boundary ID index and all allocation marks stay intact.
        for (&id, &(old, to)) in &moves {
            self.occupants.remove(&old);
            self.occupants.insert(to, id);
            self.floors.insert(id, to);
        }
        for (from, target, boundary) in transfers {
            self.boundaries.remove(&from);
            self.boundaries.insert(target, boundary);
        }
        Ok(())
    }

    fn apply(
        &mut self,
        edit: &Edit,
        prior: Allocations,
        claims: &mut Claims,
    ) -> Result<(), EditError> {
        match *edit {
            Edit::Paint(id, cell) => {
                if self.floors.contains_key(&id) {
                    return Err(EditError::DuplicateNode(id));
                }
                if self.at(cell).is_some() {
                    return Err(EditError::Occupied(cell));
                }
                if Some(id.0) <= prior.nodes || !claims.nodes.insert(id) {
                    return Err(EditError::RetiredNode(id));
                }
                self.allocations.nodes = self.allocations.nodes.max(Some(id.0));
                self.floors.insert(id, cell);
                self.occupants.insert(cell, id);
            }
            Edit::Erase(id) => {
                let cell = self.cell(id)?;
                self.forget_finishes(id, cell);
                self.floors.remove(&id);
                self.smooth_uphill.remove(&id);
                self.vacate(cell);
                self.layout.remove_floor_anchors(id);
                self.transitions.retain(|_, t| t.from != id && t.to != id);
                if self.start() == Some(id) {
                    self.start = None;
                }
            }
            Edit::Move(id, to) => {
                let old = self.cell(id)?;
                if old == to {
                    return Ok(());
                }
                if self.at(to).is_some() {
                    return Err(EditError::Occupied(to));
                }
                if (old.x, old.z) != (to.x, to.z) {
                    self.forget_finishes(id, old);
                }
                // Install the destination first: a boundary touching both locations survives.
                self.occupants.insert(to, id);
                self.floors.insert(id, to);
                self.vacate(old);
            }
            Edit::MoveFloorElevations(ref ids, elevation) => {
                self.move_floor_elevations(ids, elevation)?;
            }
            Edit::SetBoundary(id, side, boundary) => {
                let edge = self.cell(id)?.edge(side);
                if let Some(previous) = self.boundaries.get(&edge) {
                    if previous.id != boundary.id {
                        return Err(EditError::EdgeOccupied(edge));
                    }
                } else {
                    if self.boundary_ids.insert(boundary.id, ()).is_some() {
                        return Err(EditError::DuplicateBoundary(boundary.id));
                    }
                    if Some(boundary.id.0) <= prior.boundaries
                        || !claims.boundaries.insert(boundary.id)
                    {
                        return Err(EditError::RetiredBoundary(boundary.id));
                    }
                    self.allocations.boundaries =
                        self.allocations.boundaries.max(Some(boundary.id.0));
                }
                self.boundaries.insert(edge, boundary);
            }
            Edit::Open(id, side) => {
                let edge = self.cell(id)?.edge(side);
                let boundary_id = match self.boundaries.get(&edge) {
                    Some(boundary) => boundary.id,
                    None => self.next_boundary_id().ok_or(EditError::IdExhausted)?,
                };
                self.apply(
                    &Edit::SetBoundary(
                        id,
                        side,
                        Boundary {
                            id: boundary_id,
                            kind: BoundaryKind::Opening,
                        },
                    ),
                    prior,
                    claims,
                )?;
            }
            Edit::SetDimensions(dims) => {
                dims.validate().map_err(EditError::InvalidDimensions)?;
                self.dimensions = dims;
            }
            Edit::SetExteriorWalls(enabled) => self.exterior_walls = enabled,
            Edit::SetFinish(a, b, finish) => {
                let (from, to) = (self.cell(a)?, self.cell(b)?);
                if !Side::ALL.into_iter().any(|side| {
                    from.neighbor(side)
                        .is_some_and(|cell| (cell.x, cell.z) == (to.x, to.z))
                }) {
                    return Err(EditError::InvalidFinish(a, b));
                }
                self.finishes.insert((a.min(b), a.max(b)), finish);
            }
            Edit::PaintFinish(id, finish) => {
                self.cell(id)?;
                for side in Side::ALL {
                    if let Some(to) = self.finish_neighbor(id, side) {
                        self.finishes.insert((id.min(to), id.max(to)), finish);
                    }
                }
            }
            Edit::SetSmoothUphill(id, enabled) => {
                self.cell(id)?;
                if enabled {
                    self.smooth_uphill.insert(id, ());
                } else {
                    self.smooth_uphill.remove(&id);
                }
            }
            Edit::Layout(command) => self
                .layout
                .apply_claimed(command, &self.floors, &mut claims.layout)
                .map_err(EditError::InvalidLayout)?,
            Edit::ClearBoundary(id, side) => {
                let edge = self.cell(id)?.edge(side);
                self.remove_boundary(edge);
            }
            Edit::AddTransition(t) => {
                if self.transitions.contains_key(&t.id) {
                    return Err(EditError::DuplicateTransition(t.id));
                }
                self.cell(t.from)?;
                self.cell(t.to)?;
                if Some(t.id.0) <= prior.transitions || !claims.transitions.insert(t.id) {
                    return Err(EditError::RetiredTransition(t.id));
                }
                self.allocations.transitions = self.allocations.transitions.max(Some(t.id.0));
                self.transitions.insert(t.id, t);
            }
            Edit::RemoveTransition(id) => {
                self.transitions
                    .remove(&id)
                    .ok_or(EditError::MissingTransition(id))?;
            }
            Edit::SetStart(start) => {
                if start != self.start() {
                    self.start = if let Some(id) = start {
                        self.cell(id)?;
                        Some((id, Side::North))
                    } else {
                        None
                    };
                }
            }
            Edit::SetStartFacing(id, facing) => {
                if self.start() != Some(id) {
                    return Err(EditError::NotStart(id));
                }
                self.start = Some((id, facing));
            }
        }
        Ok(())
    }

    /// Commands are ordered, and one that fails leaves this map unchanged.
    pub fn edited(&self, edits: &[Edit]) -> Result<Self, EditError> {
        let mut candidate = self.clone();
        let mut claims = Claims {
            nodes: BTreeSet::new(),
            boundaries: BTreeSet::new(),
            transitions: BTreeSet::new(),
            layout: LayoutClaims::after(&self.layout),
        };
        for edit in edits {
            candidate.apply(edit, self.allocations, &mut claims)?;
        }
        Ok(candidate)
    }
}

/// Each document owns its revision stacks; allocation cursors always advance with the document.
#[derive(Debug, Default)]
pub(crate) struct UndoLog {
    past: VecDeque<Dungeon>,
    future: Vec<Dungeon>,
}

impl Dungeon {
    fn restore(&mut self, mut snapshot: Dungeon) -> Dungeon {
        snapshot.allocations = snapshot.allocations.union(self.allocations);
        snapshot.layout.preserve_allocations(&self.layout);
        std::mem::replace(self, snapshot)
    }
}

impl UndoLog {
    pub(crate) fn commit(
        &mut self,
        current: &mut Dungeon,
        edits: &[Edit],
    ) -> Result<EditOutcome, EditError> {
        let candidate = current.edited(edits)?;
        // Full Dungeon equality includes allocation cursors, even after a record is erased.
        if candidate == *current {
            return Ok(EditOutcome::Unchanged);
        }
        if self.past.len() == 50 {
            self.past.pop_front();
        }
        self.past.push_back(std::mem::replace(current, candidate));
        self.future.clear();
        Ok(EditOutcome::Changed)
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn retained_undo_depth(&self) -> usize {
        self.past.len()
    }

    #[cfg(all(
        not(target_family = "wasm"),
        feature = "retained-history-test-observer"
    ))]
    pub(crate) fn retained_snapshots_for_test(
        &self,
    ) -> (
        impl ExactSizeIterator<Item = &Dungeon> + '_,
        impl ExactSizeIterator<Item = &Dungeon> + '_,
    ) {
        (self.past.iter(), self.future.iter().rev())
    }

    pub(crate) fn undo(&mut self, current: &mut Dungeon) -> bool {
        if let Some(previous) = self.past.pop_back() {
            self.future.push(current.restore(previous));
            true
        } else {
            false
        }
    }

    pub(crate) fn redo(&mut self, current: &mut Dungeon) -> bool {
        if let Some(next) = self.future.pop() {
            self.past.push_back(current.restore(next));
            true
        } else {
            false
        }
    }
}

#[derive(Debug)]
pub struct History {
    current: Dungeon,
    log: UndoLog,
}

impl History {
    pub fn new(current: Dungeon) -> Self {
        Self {
            current,
            log: UndoLog::default(),
        }
    }
    pub fn map(&self) -> &Dungeon {
        &self.current
    }
    pub fn commit(&mut self, edits: &[Edit]) -> Result<(), EditError> {
        self.log.commit(&mut self.current, edits).map(|_| ())
    }
    pub fn undo(&mut self) -> bool {
        self.log.undo(&mut self.current)
    }
    pub fn redo(&mut self) -> bool {
        self.log.redo(&mut self.current)
    }
}

#[cfg(test)]
mod retained_payload_tests;
