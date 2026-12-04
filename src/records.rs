//! Authored interchange records for one cardinal map. File encoding belongs to the project layer.
use crate::dungeon::{Boundary, Dungeon, Edit, EditError, NodeId, Transition};
use crate::spatial::{Cell, Side};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BoundaryRecord {
    pub floor: NodeId,
    pub side: Side,
    pub boundary: Boundary,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MapRecords {
    pub floors: Vec<(NodeId, Cell)>,
    pub boundaries: Vec<BoundaryRecord>,
    pub transitions: Vec<Transition>,
    pub start: Option<NodeId>,
}

impl Dungeon {
    /// Choose the lowest adjacent floor ID as the representative for each shared boundary.
    pub fn records(&self) -> MapRecords {
        let mut seen = BTreeSet::new();
        let mut boundaries = Vec::with_capacity(self.boundaries().len());
        for (&floor, &cell) in self.floors() {
            for side in Side::ALL {
                if let Some(&boundary) = self.boundaries().get(&cell.edge(side)) {
                    if seen.insert(boundary.id) {
                        boundaries.push(BoundaryRecord {
                            floor,
                            side,
                            boundary,
                        });
                    }
                }
            }
        }
        MapRecords {
            floors: self
                .floors()
                .iter()
                .map(|(&id, &cell)| (id, cell))
                .collect(),
            boundaries,
            transitions: self.transitions().values().copied().collect(),
            start: self.start(),
        }
    }

    pub fn from_records(records: &MapRecords) -> Result<Self, EditError> {
        let mut edits = Vec::new();
        for &(id, cell) in &records.floors {
            edits.push(Edit::Paint(id, cell));
        }
        // Setting a boundary is an upsert during editing. Imports require unique records.
        let mut ids = BTreeSet::new();
        for record in &records.boundaries {
            if !ids.insert(record.boundary.id) {
                return Err(EditError::DuplicateBoundary(record.boundary.id));
            }
            edits.push(Edit::SetBoundary(
                record.floor,
                record.side,
                record.boundary,
            ));
        }
        edits.extend(records.transitions.iter().copied().map(Edit::AddTransition));
        edits.push(Edit::SetStart(records.start));
        Self::default().edited(&edits)
    }
}
