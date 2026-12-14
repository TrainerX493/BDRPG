//! Authored interchange records for one cardinal map. File encoding belongs to the project layer.
use crate::dungeon::{
    Allocations, Boundary, BoundaryKind, Dungeon, Edit, EditError, NodeId, Transition,
    TransitionId, TransitionKind,
};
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

#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct SpatialRecords {
    pub allocations: Allocations,
    pub dimensions: Dimensions,
    pub exterior_walls: bool,
    pub stair_runs: Vec<TransitionId>,
    pub layout: LayoutRecords,
    #[cfg_attr(
        not(target_family = "wasm"),
        serde(
            default,
            skip_serializing_if = "Vec::is_empty",
            serialize_with = "legacy_smooth_serialize",
            deserialize_with = "legacy_smooth_deserialize"
        )
    )]
    pub smooth_uphill: Vec<NodeId>,
}

#[cfg(not(target_family = "wasm"))]
fn legacy_smooth_serialize<S: serde::Serializer>(_: &[NodeId], _: S) -> Result<S::Ok, S::Error> {
    Err(serde::ser::Error::custom("Smooth uphill needs cardinal v3"))
}

#[cfg(not(target_family = "wasm"))]
fn legacy_smooth_deserialize<'de, D: serde::Deserializer<'de>>(
    _: D,
) -> Result<Vec<NodeId>, D::Error> {
    Err(serde::de::Error::custom("Smooth uphill needs cardinal v3"))
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct MapRecords {
    pub floors: Vec<(NodeId, Cell)>,
    pub boundaries: Vec<BoundaryRecord>,
    pub transitions: Vec<Transition>,
    pub start: Option<NodeId>,
    /// Absent in cardinal v1, including four-element positional v1 rows.
    #[cfg_attr(not(target_family = "wasm"), serde(default))]
    pub spatial: Option<SpatialRecords>,
}

impl Dungeon {
    pub fn requires_v3(&self) -> bool {
        self.smooth_uphill_tiles().next().is_some()
            || self
                .floors()
                .values()
                .any(|c| c.level.whole_level().is_none())
            || self
                .layout()
                .custom_surfaces()
                .values()
                .any(|s| s.level.whole_level().is_none())
    }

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
            floors: self
                .floors()
                .iter()
                .map(|(&id, &cell)| (id, cell))
                .collect(),
            boundaries,
            transitions: self.transitions().values().copied().collect(),
            start: self.start(),
            spatial: Some(SpatialRecords {
                allocations: self.allocations,
                dimensions: self.dimensions,
                exterior_walls: self.exterior_walls,
                stair_runs: self.stair_runs.iter().copied().collect(),
                layout: self.layout.records(),
                smooth_uphill: self.smooth_uphill_tiles().collect(),
            }),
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
        if let Some(spatial) = &records.spatial {
            let mut seen = BTreeSet::new();
            for &id in &spatial.smooth_uphill {
                if !seen.insert(id) {
                    return Err(EditError::DuplicateSmoothUphill(id));
                }
                edits.push(Edit::SetSmoothUphill(id, true));
            }
        }
        edits.extend(records.transitions.iter().copied().map(Edit::AddTransition));
        edits.push(Edit::SetStart(records.start));
        let mut map = Self::default().edited(&edits)?;
        if let Some(spatial) = &records.spatial {
            if spatial.allocations.union(map.allocations) != spatial.allocations {
                return Err(EditError::InvalidAllocation);
            }
            map.allocations = spatial.allocations;
            spatial
                .dimensions
                .validate()
                .map_err(EditError::InvalidDimensions)?;
            map.dimensions = spatial.dimensions;
            map.exterior_walls = spatial.exterior_walls;
            map.layout = Layout::from_records(&spatial.layout, map.floors())
                .map_err(EditError::InvalidLayout)?;
            for &id in &spatial.stair_runs {
                if !map
                    .transitions()
                    .get(&id)
                    .is_some_and(|t| t.kind == TransitionKind::Stair)
                    || !map.stair_runs.insert(id)
                {
                    return Err(EditError::InvalidStair(id));
                }
            }
        } else if records
            .boundaries
            .iter()
            .any(|row| row.boundary.kind == BoundaryKind::Opening)
        {
            return Err(EditError::InvalidMapVersion);
        }
        Ok(map)
    }
}
