//! Exact horizontal placement for cardinal surfaces and independently owned rectangles.
//! All positions use subgrid units. A cardinal floor keeps its original node ID in both
//! the surface and anchor namespaces. Equal positions never imply equal identities.
use crate::chunked::Chunked;
use crate::dungeon::NodeId;
use crate::metrics::Dimensions;
use crate::spatial::{Cell, Elevation};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct SurfaceId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct AnchorId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum SurfaceRef {
    Floor(NodeId),
    Custom(SurfaceId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum AnchorRef {
    Floor(NodeId),
    Custom(AnchorId),
}

/// An ordered, nonempty horizontal rectangle. Its perimeter can own a connector anchor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Surface {
    pub min: [i64; 2],
    pub max: [i64; 2],
    pub level: Elevation,
}

impl Surface {
    fn from_cell(cell: Cell, subdivisions: u16) -> Self {
        let width = i64::from(subdivisions);
        let min = [i64::from(cell.x) * width, i64::from(cell.z) * width];
        Self {
            min,
            max: [min[0] + width, min[1] + width],
            level: cell.level,
        }
    }

    fn validate(self, subdivisions: u16) -> Result<(), LayoutError> {
        let width = i64::from(subdivisions);
        let lower = i64::from(i32::MIN) * width;
        let upper = (i64::from(i32::MAX) + 1) * width;
        for (min, max) in self.min.into_iter().zip(self.max) {
            if min < lower || max > upper || min >= max {
                return Err(LayoutError::InvalidRectangle);
            }
        }
        Ok(())
    }

    pub fn contains(self, point: [i64; 2]) -> bool {
        self.min[0] <= point[0]
            && point[0] <= self.max[0]
            && self.min[1] <= point[1]
            && point[1] <= self.max[1]
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Anchor {
    pub owner: SurfaceRef,
    /// X/Z offsets from the owning surface's minimum corner. Moving a floor carries its anchors.
    pub offset: [i64; 2],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocatedAnchor {
    pub owner: SurfaceRef,
    pub position: [i64; 2],
    pub level: Elevation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutEdit {
    SetSubdivisions(u16),
    AddSurface(SurfaceId, Surface),
    RemoveSurface(SurfaceId),
    AddAnchor(AnchorId, Anchor),
    RemoveAnchor(AnchorId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutError {
    InvalidSubdivisions,
    UnrepresentableRescale,
    InvalidRectangle,
    MissingSurface(SurfaceRef),
    MissingAnchor(AnchorId),
    UnavailableSurfaceId(SurfaceId),
    UnavailableAnchorId(AnchorId),
    OutsideOwner(SurfaceRef),
}

/// V1 cardinal maps supply the default empty layout during migration. The new payload
/// stores independent ID high-water marks even after every custom object is deleted.
/// Arrays retain duplicate input rows until validation.
#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct LayoutRecords {
    pub subdivisions: u16,
    pub last_surface_id: u64,
    pub last_anchor_id: u64,
    pub surfaces: Vec<(SurfaceId, Surface)>,
    pub anchors: Vec<(AnchorId, Anchor)>,
}

/// The surface and anchor IDs one transaction creates, checked against the marks
/// committed before it.
pub(crate) struct LayoutClaims {
    last_surface_id: u64,
    last_anchor_id: u64,
    surfaces: BTreeSet<SurfaceId>,
    anchors: BTreeSet<AnchorId>,
}

impl LayoutClaims {
    pub(crate) fn after(committed: &Layout) -> Self {
        Self {
            last_surface_id: committed.last_surface_id,
            last_anchor_id: committed.last_anchor_id,
            surfaces: BTreeSet::new(),
            anchors: BTreeSet::new(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Layout {
    subdivisions: u16,
    last_surface_id: u64,
    last_anchor_id: u64,
    surfaces: BTreeMap<SurfaceId, Surface>,
    anchors: BTreeMap<AnchorId, Anchor>,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            subdivisions: 4,
            last_surface_id: 0,
            last_anchor_id: 0,
            surfaces: BTreeMap::new(),
            anchors: BTreeMap::new(),
        }
    }
}

impl Layout {
    pub fn subdivisions(&self) -> u16 {
        self.subdivisions
    }

    pub fn subgrid_meters(&self, dimensions: Dimensions) -> f64 {
        dimensions.cell_meters() / f64::from(self.subdivisions)
    }

    pub fn custom_surfaces(&self) -> &BTreeMap<SurfaceId, Surface> {
        &self.surfaces
    }

    pub fn next_surface_id(&self) -> Option<SurfaceId> {
        self.last_surface_id.checked_add(1).map(SurfaceId)
    }
    pub fn next_anchor_id(&self) -> Option<AnchorId> {
        self.last_anchor_id.checked_add(1).map(AnchorId)
    }

    pub fn surface(
        &self,
        reference: SurfaceRef,
        floors: &Chunked<NodeId, Cell>,
    ) -> Option<Surface> {
        match reference {
            SurfaceRef::Floor(id) => floors
                .get(&id)
                .map(|&cell| Surface::from_cell(cell, self.subdivisions)),
            SurfaceRef::Custom(id) => self.surfaces.get(&id).copied(),
        }
    }

    fn locate(
        &self,
        anchor: Anchor,
        floors: &Chunked<NodeId, Cell>,
    ) -> Result<LocatedAnchor, LayoutError> {
        let surface = self
            .surface(anchor.owner, floors)
            .ok_or(LayoutError::MissingSurface(anchor.owner))?;
        let [dx, dz] = anchor.offset;
        // Subtract validated corners before adding the untrusted offset. Every
        // validated span fits i64 across the full i32-cell and u16-density domains.
        if dx < 0
            || dz < 0
            || dx > surface.max[0] - surface.min[0]
            || dz > surface.max[1] - surface.min[1]
        {
            return Err(LayoutError::OutsideOwner(anchor.owner));
        }
        Ok(LocatedAnchor {
            owner: anchor.owner,
            position: [surface.min[0] + dx, surface.min[1] + dz],
            level: surface.level,
        })
    }

    pub fn anchor(
        &self,
        reference: AnchorRef,
        floors: &Chunked<NodeId, Cell>,
    ) -> Option<LocatedAnchor> {
        let anchor = match reference {
            AnchorRef::Floor(id) => Anchor {
                owner: SurfaceRef::Floor(id),
                offset: [i64::from(self.subdivisions / 2); 2],
            },
            AnchorRef::Custom(id) => *self.anchors.get(&id)?,
        };
        self.locate(anchor, floors).ok()
    }

    /// Return every owner containing this exact point, including both sides of a shared perimeter.
    pub fn surfaces_at(
        &self,
        point: [i64; 2],
        level: Elevation,
        floors: &Chunked<NodeId, Cell>,
    ) -> Vec<SurfaceRef> {
        let cardinal = floors.iter().map(|(&id, &cell)| {
            (
                SurfaceRef::Floor(id),
                Surface::from_cell(cell, self.subdivisions),
            )
        });
        let custom = self
            .surfaces
            .iter()
            .map(|(&id, &s)| (SurfaceRef::Custom(id), s));
        cardinal
            .chain(custom)
            .filter_map(|(owner, s)| (s.level == level && s.contains(point)).then_some(owner))
            .collect()
    }

    pub fn anchors_at(
        &self,
        point: [i64; 2],
        level: Elevation,
        floors: &Chunked<NodeId, Cell>,
    ) -> Vec<AnchorRef> {
        floors
            .keys()
            .copied()
            .map(AnchorRef::Floor)
            .chain(self.anchors.keys().copied().map(AnchorRef::Custom))
            .filter(|&id| {
                self.anchor(id, floors)
                    .is_some_and(|a| a.level == level && a.position == point)
            })
            .collect()
    }

    /// Each call is its own transaction, so IDs created across calls must increase.
    pub fn apply(
        &mut self,
        edit: LayoutEdit,
        floors: &Chunked<NodeId, Cell>,
    ) -> Result<(), LayoutError> {
        let mut claims = LayoutClaims::after(self);
        self.apply_claimed(edit, floors, &mut claims)
    }

    pub(crate) fn apply_claimed(
        &mut self,
        edit: LayoutEdit,
        floors: &Chunked<NodeId, Cell>,
        claims: &mut LayoutClaims,
    ) -> Result<(), LayoutError> {
        match edit {
            LayoutEdit::SetSubdivisions(n) => self.rescale(n)?,
            LayoutEdit::AddSurface(id, surface) => {
                if id.0 <= claims.last_surface_id || !claims.surfaces.insert(id) {
                    return Err(LayoutError::UnavailableSurfaceId(id));
                }
                surface.validate(self.subdivisions)?;
                self.surfaces.insert(id, surface);
                self.last_surface_id = self.last_surface_id.max(id.0);
            }
            LayoutEdit::RemoveSurface(id) => {
                let owner = SurfaceRef::Custom(id);
                self.surfaces
                    .remove(&id)
                    .ok_or(LayoutError::MissingSurface(owner))?;
                self.anchors.retain(|_, a| a.owner != owner);
            }
            LayoutEdit::AddAnchor(id, anchor) => {
                if id.0 <= claims.last_anchor_id || !claims.anchors.insert(id) {
                    return Err(LayoutError::UnavailableAnchorId(id));
                }
                self.locate(anchor, floors)?;
                self.anchors.insert(id, anchor);
                self.last_anchor_id = self.last_anchor_id.max(id.0);
            }
            LayoutEdit::RemoveAnchor(id) => {
                self.anchors
                    .remove(&id)
                    .ok_or(LayoutError::MissingAnchor(id))?;
            }
        }
        Ok(())
    }

    /// A floor's implicit geometry is derived on demand. Remove its authored dependents.
    pub(crate) fn remove_floor_anchors(&mut self, floor: NodeId) {
        self.anchors
            .retain(|_, a| a.owner != SurfaceRef::Floor(floor));
    }

    /// Undo and redo restore geometry but may not reissue identities from another branch.
    pub(crate) fn preserve_allocations(&mut self, other: &Self) {
        self.last_surface_id = self.last_surface_id.max(other.last_surface_id);
        self.last_anchor_id = self.last_anchor_id.max(other.last_anchor_id);
    }

    fn validate_subdivisions(n: u16) -> Result<(), LayoutError> {
        // Cardinal centers must lie exactly on the same integer lattice as authored anchors.
        if n == 0 || !n.is_multiple_of(2) {
            Err(LayoutError::InvalidSubdivisions)
        } else {
            Ok(())
        }
    }

    fn rescale(&mut self, next: u16) -> Result<(), LayoutError> {
        Self::validate_subdivisions(next)?;
        if next == self.subdivisions {
            return Ok(());
        }
        let old = i128::from(self.subdivisions);
        let convert = |point: &mut [i64; 2]| -> Result<(), LayoutError> {
            for coordinate in point {
                let scaled = i128::from(*coordinate) * i128::from(next);
                if scaled % old != 0 {
                    return Err(LayoutError::UnrepresentableRescale);
                }
                // Coordinates are bounded by the i32 cell domain at both densities.
                *coordinate = (scaled / old) as i64;
            }
            Ok(())
        };
        let mut converted = self.clone();
        for s in converted.surfaces.values_mut() {
            convert(&mut s.min)?;
            convert(&mut s.max)?;
        }
        for a in converted.anchors.values_mut() {
            convert(&mut a.offset)?;
        }
        converted.subdivisions = next;
        *self = converted;
        Ok(())
    }

    pub fn records(&self) -> LayoutRecords {
        LayoutRecords {
            subdivisions: self.subdivisions,
            last_surface_id: self.last_surface_id,
            last_anchor_id: self.last_anchor_id,
            surfaces: self.surfaces.iter().map(|(&id, &s)| (id, s)).collect(),
            anchors: self.anchors.iter().map(|(&id, &a)| (id, a)).collect(),
        }
    }

    pub fn from_records(
        records: &LayoutRecords,
        floors: &Chunked<NodeId, Cell>,
    ) -> Result<Self, LayoutError> {
        Self::validate_subdivisions(records.subdivisions)?;
        let mut layout = Self {
            subdivisions: records.subdivisions,
            last_surface_id: records.last_surface_id,
            last_anchor_id: records.last_anchor_id,
            ..Self::default()
        };
        for &(id, s) in &records.surfaces {
            s.validate(layout.subdivisions)?;
            if id.0 == 0 || id.0 > layout.last_surface_id || layout.surfaces.insert(id, s).is_some()
            {
                return Err(LayoutError::UnavailableSurfaceId(id));
            }
        }
        for &(id, a) in &records.anchors {
            layout.locate(a, floors)?;
            if id.0 == 0 || id.0 > layout.last_anchor_id || layout.anchors.insert(id, a).is_some() {
                return Err(LayoutError::UnavailableAnchorId(id));
            }
        }
        Ok(layout)
    }
}
