//! Sparse, authored cardinal structures. Only a successful transaction replaces the map.
use crate::spatial::{Cell, Edge, Side};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct NodeId(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct BoundaryId(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct TransitionId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoundaryKind {
    Wall,
    Door,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Boundary {
    pub id: BoundaryId,
    pub kind: BoundaryKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransitionKind {
    Stair,
    Portal,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Transition {
    pub id: TransitionId,
    pub from: NodeId,
    pub to: NodeId,
    pub kind: TransitionKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Edit {
    Paint(NodeId, Cell),
    Erase(NodeId),
    Move(NodeId, Cell),
    SetBoundary(NodeId, Side, Boundary),
    Open(NodeId, Side),
    AddTransition(Transition),
    RemoveTransition(TransitionId),
    SetStart(Option<NodeId>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EditError {
    DuplicateNode(NodeId),
    Occupied(Cell),
    MissingNode(NodeId),
    DuplicateBoundary(BoundaryId),
    EdgeOccupied(Edge),
    DuplicateTransition(TransitionId),
    MissingTransition(TransitionId),
    InvalidStair(TransitionId),
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Dungeon {
    floors: BTreeMap<NodeId, Cell>,
    occupants: BTreeMap<Cell, NodeId>,
    boundaries: BTreeMap<Edge, Boundary>,
    boundary_ids: BTreeSet<BoundaryId>,
    transitions: BTreeMap<TransitionId, Transition>,
    start: Option<NodeId>,
}

impl Dungeon {
    pub fn floors(&self) -> &BTreeMap<NodeId, Cell> {
        &self.floors
    }

    pub fn boundaries(&self) -> &BTreeMap<Edge, Boundary> {
        &self.boundaries
    }

    pub fn transitions(&self) -> &BTreeMap<TransitionId, Transition> {
        &self.transitions
    }

    pub fn start(&self) -> Option<NodeId> {
        self.start
    }

    pub fn at(&self, cell: Cell) -> Option<NodeId> {
        self.occupants.get(&cell).copied()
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

    fn apply(&mut self, edit: &Edit) -> Result<(), EditError> {
        match *edit {
            Edit::Paint(id, cell) => {
                if self.floors.contains_key(&id) {
                    return Err(EditError::DuplicateNode(id));
                }
                if self.at(cell).is_some() {
                    return Err(EditError::Occupied(cell));
                }
                self.floors.insert(id, cell);
                self.occupants.insert(cell, id);
            }
            Edit::Erase(id) => {
                let cell = self.cell(id)?;
                self.floors.remove(&id);
                self.vacate(cell);
                self.transitions.retain(|_, t| t.from != id && t.to != id);
                if self.start == Some(id) {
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
                // Install the destination first: a boundary touching both locations survives.
                self.occupants.insert(to, id);
                self.floors.insert(id, to);
                self.vacate(old);
            }
            Edit::SetBoundary(id, side, boundary) => {
                let edge = self.cell(id)?.edge(side);
                if let Some(previous) = self.boundaries.get(&edge) {
                    if previous.id != boundary.id {
                        return Err(EditError::EdgeOccupied(edge));
                    }
                } else if !self.boundary_ids.insert(boundary.id) {
                    return Err(EditError::DuplicateBoundary(boundary.id));
                }
                self.boundaries.insert(edge, boundary);
            }
            Edit::Open(id, side) => {
                let edge = self.cell(id)?.edge(side);
                self.remove_boundary(edge);
            }
            Edit::AddTransition(t) => {
                if self.transitions.contains_key(&t.id) {
                    return Err(EditError::DuplicateTransition(t.id));
                }
                self.cell(t.from)?;
                self.cell(t.to)?;
                self.transitions.insert(t.id, t);
            }
            Edit::RemoveTransition(id) => {
                self.transitions
                    .remove(&id)
                    .ok_or(EditError::MissingTransition(id))?;
            }
            Edit::SetStart(start) => {
                if let Some(id) = start {
                    self.cell(id)?;
                }
                self.start = start;
            }
        }
        Ok(())
    }

    /// Commands are ordered. Check cross-record elevation rules against the final candidate.
    pub fn edited(&self, edits: &[Edit]) -> Result<Self, EditError> {
        let mut candidate = self.clone();
        for edit in edits {
            candidate.apply(edit)?;
        }
        for t in candidate.transitions.values() {
            if t.kind == TransitionKind::Stair
                && candidate.cell(t.from)?.level == candidate.cell(t.to)?.level
            {
                return Err(EditError::InvalidStair(t.id));
            }
        }
        Ok(candidate)
    }
}

pub struct History {
    current: Dungeon,
    past: VecDeque<Dungeon>,
    future: Vec<Dungeon>,
}

impl History {
    pub fn new(current: Dungeon) -> Self {
        Self {
            current,
            past: VecDeque::new(),
            future: Vec::new(),
        }
    }

    pub fn map(&self) -> &Dungeon {
        &self.current
    }

    pub fn commit(&mut self, edits: &[Edit]) -> Result<(), EditError> {
        let candidate = self.current.edited(edits)?;
        if candidate != self.current {
            if self.past.len() == 50 {
                self.past.pop_front();
            }
            self.past
                .push_back(std::mem::replace(&mut self.current, candidate));
            self.future.clear();
        }
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        if let Some(previous) = self.past.pop_back() {
            self.future
                .push(std::mem::replace(&mut self.current, previous));
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.future.pop() {
            self.past
                .push_back(std::mem::replace(&mut self.current, next));
            true
        } else {
            false
        }
    }
}
