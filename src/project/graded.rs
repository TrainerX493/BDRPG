use crate::dungeon::{Allocations, NodeId, Transition, TransitionId};
use crate::layout::{Anchor, AnchorId, LayoutRecords, Surface, SurfaceId};
use crate::metrics::Dimensions;
use crate::records::{BoundaryRecord, MapRecords, SpatialRecords};
use crate::spatial::{Cell, Elevation};
use serde::de::{value::MapAccessDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::marker::PhantomData;

// Positional rows could silently change units or omit the Smooth field name.
struct Named<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Named<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Object<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Object<T> {
            type Value = Named<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a named cardinal v3 record")
            }
            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Named)
            }
        }
        d.deserialize_map(Object(PhantomData))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub(super) struct Records(#[serde(with = "Fields")] pub(super) MapRecords);

#[derive(Serialize, Deserialize)]
#[serde(remote = "MapRecords", deny_unknown_fields)]
struct Fields {
    #[serde(serialize_with = "write_floors", deserialize_with = "read_floors")]
    floors: Vec<(NodeId, Cell)>,
    boundaries: Vec<BoundaryRecord>,
    transitions: Vec<Transition>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    start: Option<NodeId>,
    #[serde(serialize_with = "write_spatial", deserialize_with = "read_spatial")]
    spatial: Option<SpatialRecords>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "SpatialRecords", deny_unknown_fields)]
struct Spatial {
    allocations: Allocations,
    dimensions: Dimensions,
    exterior_walls: bool,
    stair_runs: Vec<TransitionId>,
    #[serde(with = "Layout")]
    layout: LayoutRecords,
    smooth_uphill: Vec<NodeId>,
}

fn write_spatial<S: Serializer>(
    spatial: &Option<SpatialRecords>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let spatial = spatial
        .as_ref()
        .ok_or_else(|| serde::ser::Error::custom("missing v3 spatial records"))?;
    Spatial::serialize(spatial, serializer)
}

fn read_spatial<'de, D: Deserializer<'de>>(d: D) -> Result<Option<SpatialRecords>, D::Error> {
    #[derive(Deserialize)]
    #[serde(transparent)]
    struct Row(#[serde(with = "Spatial")] SpatialRecords);
    let Named(Row(spatial)) = Named::deserialize(d)?;
    Ok(Some(spatial))
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "LayoutRecords", deny_unknown_fields)]
struct Layout {
    subdivisions: u16,
    last_surface_id: u64,
    last_anchor_id: u64,
    #[serde(serialize_with = "write_surfaces", deserialize_with = "read_surfaces")]
    surfaces: Vec<(SurfaceId, Surface)>,
    anchors: Vec<(AnchorId, Anchor)>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct GradedCell {
    x: i32,
    z: i32,
    level_tenths: i32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct GradedSurface {
    min: [i64; 2],
    max: [i64; 2],
    level_tenths: i32,
}

fn elevation<E: serde::de::Error>(tenths: i32) -> Result<Elevation, E> {
    Elevation::from_tenths(tenths).ok_or_else(|| E::custom("level_tenths outside elevation range"))
}

fn write_floors<S: Serializer>(rows: &[(NodeId, Cell)], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(rows.iter().map(|(id, cell)| {
        (
            id,
            GradedCell {
                x: cell.x,
                z: cell.z,
                level_tenths: cell.level.tenths(),
            },
        )
    }))
}

fn read_floors<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<(NodeId, Cell)>, D::Error> {
    Vec::<(NodeId, Named<GradedCell>)>::deserialize(d)?
        .into_iter()
        .map(|(id, Named(cell))| {
            Ok((
                id,
                Cell {
                    x: cell.x,
                    z: cell.z,
                    level: elevation(cell.level_tenths)?,
                },
            ))
        })
        .collect()
}

fn write_surfaces<S: Serializer>(rows: &[(SurfaceId, Surface)], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(rows.iter().map(|(id, surface)| {
        (
            id,
            GradedSurface {
                min: surface.min,
                max: surface.max,
                level_tenths: surface.level.tenths(),
            },
        )
    }))
}

fn read_surfaces<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<(SurfaceId, Surface)>, D::Error> {
    Vec::<(SurfaceId, Named<GradedSurface>)>::deserialize(d)?
        .into_iter()
        .map(|(id, Named(surface))| {
            Ok((
                id,
                Surface {
                    min: surface.min,
                    max: surface.max,
                    level: elevation(surface.level_tenths)?,
                },
            ))
        })
        .collect()
}
