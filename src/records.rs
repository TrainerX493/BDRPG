//! Authored interchange records for one cardinal map. File encoding belongs to the project layer.
use crate::dungeon::{Allocations, Boundary, Dungeon, Edit, EditError, Finish, NodeId, Transition};
use crate::layout::{Layout, LayoutRecords};
use crate::metrics::Dimensions;
use crate::spatial::{Cell, Side};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct BoundaryRecord {
    pub floor: NodeId,
    pub side: Side,
    pub boundary: Boundary,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct StartRecord {
    pub floor: NodeId,
    pub facing: Side,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct MapRecords {
    pub dimensions: Dimensions,
    /// Future authoring preference; it does not synthesize any missing boundary on load.
    pub exterior_walls: bool,
    pub allocations: Allocations,
    pub floors: Vec<(NodeId, Cell)>,
    pub smooth_uphill: Vec<NodeId>,
    pub boundaries: Vec<BoundaryRecord>,
    pub transitions: Vec<Transition>,
    /// Null without a start. The field itself is required.
    #[cfg_attr(
        not(target_family = "wasm"),
        serde(deserialize_with = "serde::Deserialize::deserialize")
    )]
    pub start: Option<StartRecord>,
    pub layout: LayoutRecords,
    #[cfg_attr(
        not(target_family = "wasm"),
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub finishes: Vec<(NodeId, NodeId, Finish)>,
}

impl Dungeon {
    /// Choose the lowest adjacent floor ID as the representative for each shared boundary.
    pub fn records(&self) -> MapRecords {
        let mut seen = BTreeSet::new();
        let mut boundaries = Vec::with_capacity(self.boundaries().len());
        for (&floor, &cell) in self.floors().iter() {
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
            dimensions: self.dimensions,
            exterior_walls: self.exterior_walls,
            allocations: self.allocations,
            floors: self
                .floors()
                .iter()
                .map(|(&id, &cell)| (id, cell))
                .collect(),
            smooth_uphill: self.smooth_uphill_tiles().collect(),
            boundaries,
            transitions: self.transitions().values().copied().collect(),
            start: self
                .start()
                .zip(self.start_facing())
                .map(|(floor, facing)| StartRecord { floor, facing }),
            layout: self.layout.records(),
            finishes: self.finishes().collect(),
        }
    }

    pub fn from_records(records: &MapRecords) -> Result<Self, EditError> {
        let mut edits = vec![
            Edit::SetDimensions(records.dimensions),
            Edit::SetExteriorWalls(records.exterior_walls),
        ];
        for &(id, cell) in &records.floors {
            edits.push(Edit::Paint(id, cell));
        }
        let mut pairs = BTreeSet::new();
        for &(a, b, finish) in &records.finishes {
            if a >= b || !pairs.insert((a, b)) {
                return Err(EditError::InvalidFinish(a, b));
            }
            edits.push(Edit::SetFinish(a, b, finish));
        }
        let mut smooth = BTreeSet::new();
        for &id in &records.smooth_uphill {
            if !smooth.insert(id) {
                return Err(EditError::DuplicateSmoothUphill(id));
            }
            edits.push(Edit::SetSmoothUphill(id, true));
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
        if let Some(start) = records.start {
            edits.push(Edit::SetStart(Some(start.floor)));
            edits.push(Edit::SetStartFacing(start.floor, start.facing));
        }
        let mut map = Self::default().edited(&edits)?;
        if records.allocations.union(map.allocations) != records.allocations {
            return Err(EditError::InvalidAllocation);
        }
        map.allocations = records.allocations;
        map.layout = Layout::from_records(&records.layout, map.floors())
            .map_err(EditError::InvalidLayout)?;
        Ok(map)
    }
}
