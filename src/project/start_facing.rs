use super::Metadata;
use crate::dungeon::NodeId;
use crate::spatial::Side;
use serde::de::{Error as _, IntoDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;
use std::fmt::{self, Formatter};
use std::ops::Range;

const KEY: &str = "bdrpg:start_facing";

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Facing {
    tile: NodeId,
    #[serde(deserialize_with = "side_name")]
    facing: Side,
}

fn side_name<'de, D: Deserializer<'de>>(de: D) -> Result<Side, D::Error> {
    let name = String::deserialize(de)?;
    Side::deserialize(name.into_deserializer())
}

struct FindFacing;

impl<'de> Visitor<'de> for FindFacing {
    type Value = Option<&'de RawValue>;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("map metadata as a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Self::Value, A::Error> {
        let mut facing = None;
        while let Some((key, value)) = entries.next_entry::<String, &'de RawValue>()? {
            if key == KEY && facing.replace(value).is_some() {
                return Err(A::Error::custom("duplicate Start facing metadata"));
            }
        }
        Ok(facing)
    }
}

#[derive(Debug)]
enum Slot {
    Null,
    Vacant {
        close: usize,
        empty: bool,
    },
    Present {
        span: Range<usize>,
        value: Option<Facing>,
    },
    Opaque,
}

impl Slot {
    fn read(metadata: &RawValue) -> Self {
        let text = metadata.get();
        if text.trim() == "null" {
            return Self::Null;
        }
        let mut input = serde_json::Deserializer::from_str(text);
        match input.deserialize_map(FindFacing) {
            Ok(Some(value)) => {
                let raw = value.get();
                let Some(start) = raw.as_ptr().addr().checked_sub(text.as_ptr().addr()) else {
                    return Self::Opaque;
                };
                let Some(end) = start.checked_add(raw.len()) else {
                    return Self::Opaque;
                };
                let span = start..end;
                // Derived structs also accept sequences. Only recognize what we write.
                let parsed = match raw.trim() {
                    "null" => Ok(None),
                    named if named.starts_with('{') => serde_json::from_str(named).map(Some),
                    _ => return Self::Opaque,
                };
                match parsed {
                    Ok(value) if text.get(span.clone()) == Some(raw) => {
                        Self::Present { span, value }
                    }
                    _ => Self::Opaque,
                }
            }
            Ok(None) => {
                let close = text.trim_end().len() - 1;
                let body = text.trim_start();
                Self::Vacant {
                    close,
                    empty: body[1..body.len() - 1].trim().is_empty(),
                }
            }
            Err(_) => Self::Opaque,
        }
    }

    fn value(&self) -> Option<Facing> {
        match self {
            Self::Present { value, .. } => *value,
            _ => None,
        }
    }
}

#[derive(Debug)]
pub(super) struct MapMetadata {
    original: Metadata,
    start_at_open: Option<NodeId>,
    slot: Slot,
}

impl MapMetadata {
    pub(super) fn new(original: Metadata, start_at_open: Option<NodeId>) -> Self {
        let slot = Slot::read(&original);
        Self {
            original,
            start_at_open,
            slot,
        }
    }

    pub(super) fn start_facing_editable(&self) -> bool {
        !matches!(self.slot, Slot::Opaque)
    }

    pub(super) fn facing(&self, start: NodeId) -> Side {
        self.slot
            .value()
            .filter(|entry| entry.tile == start)
            .map_or(Side::North, |entry| entry.facing)
    }

    pub(super) fn encoded(&self, start: Option<(NodeId, Side)>) -> serde_json::Result<Metadata> {
        let before = self.start_at_open.map(|tile| (tile, self.facing(tile)));
        if before == start {
            return Ok(self.original.clone());
        }
        let desired = start
            .filter(|&(_, side)| side != Side::North)
            .map(|(tile, facing)| Facing { tile, facing });
        if self.slot.value() == desired {
            return Ok(self.original.clone());
        }
        let source = self.original.get();
        // Copy the untouched bytes rather than interpreting or re-encoding unknown JSON.
        let text = match &self.slot {
            Slot::Opaque => return Ok(self.original.clone()),
            Slot::Null => format!(r#"{{"{KEY}":{}}}"#, serde_json::to_string(&desired)?),
            Slot::Vacant { close, empty } => format!(
                r#"{}{}"{KEY}":{}{}"#,
                &source[..*close],
                if *empty { "" } else { "," },
                serde_json::to_string(&desired)?,
                &source[*close..],
            ),
            Slot::Present { span, .. } => format!(
                "{}{}{}",
                &source[..span.start],
                serde_json::to_string(&desired)?,
                &source[span.end..],
            ),
        };
        RawValue::from_string(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::Edit;
    use crate::project::{MapEditError, MapId, Project};

    const MAP: MapId = MapId(1);
    const START: NodeId = NodeId(1);
    const OTHER: NodeId = NodeId(2);

    fn metadata(json: &str, start: Option<NodeId>) -> MapMetadata {
        MapMetadata::new(RawValue::from_string(json.into()).unwrap(), start)
    }

    #[test]
    fn adding_and_updating_a_heading_keeps_unrelated_metadata_bytes() {
        let old = r#"{  "huge" : 1e10000, "extension" : ["a", 24] }"#;
        let before = metadata(old, Some(START));
        let chosen = before.encoded(Some((START, Side::West))).unwrap();
        assert_eq!(
            chosen.get(),
            r#"{  "huge" : 1e10000, "extension" : ["a", 24] ,"bdrpg:start_facing":{"tile":1,"facing":"west"}}"#
        );
        let opened = metadata(chosen.get(), Some(START));
        assert_eq!(opened.facing(START), Side::West);
        assert_eq!(opened.facing(OTHER), Side::North);
        let next = opened.encoded(Some((START, Side::South))).unwrap();
        assert_eq!(
            next.get(),
            chosen
                .get()
                .replace(r#""facing":"west""#, r#""facing":"south""#)
        );
        let reassigned = opened.encoded(Some((OTHER, Side::North))).unwrap();
        let opened = metadata(reassigned.get(), Some(OTHER));
        assert_eq!(opened.facing(START), Side::North);
        assert_eq!(opened.facing(OTHER), Side::North);
        assert!(reassigned.get().contains(r#""huge" : 1e10000"#));
        assert_eq!(
            before.encoded(Some((START, Side::North))).unwrap().get(),
            old
        );
    }

    #[test]
    fn stale_or_opaque_metadata_is_not_rewritten() {
        let stale = r#"{ "bdrpg:start_facing": {"tile":2,"facing":"east"}, "mod":1 }"#;
        let opened = metadata(stale, Some(START));
        assert_eq!(opened.facing(START), Side::North);
        assert_eq!(
            opened.encoded(Some((START, Side::North))).unwrap().get(),
            stale
        );

        for json in [
            r#"[1e10000]"#,
            r#""plugin""#,
            r#"{ "bdrpg:start_facing" : [1, "east"], "huge" : 1e10000 }"#,
            r#"{"bdrpg:start_facing":{"facing":"east"}}"#,
            r#"{"bdrpg:start_facing":{"tile":1}}"#,
            r#"{"bdrpg:start_facing":{"tile":1,"facing":{"east":null}}}"#,
            r#"{"bdrpg:start_facing":{"tile":1,"facing":"northeast"}}"#,
            r#"{"bdrpg:start_facing":{"tile":1,"facing":"east","future":0}}"#,
            r#"{"bdrpg:start_facing":null,"bdrpg:start_facing":null}"#,
        ] {
            let opaque = metadata(json, Some(START));
            assert!(!opaque.start_facing_editable());
            assert_eq!(opaque.facing(START), Side::North);
            assert_eq!(
                opaque.encoded(Some((START, Side::East))).unwrap().get(),
                json
            );
        }

        let empty = metadata("null", Some(START));
        assert!(empty.start_facing_editable());
        let encoded = empty.encoded(Some((START, Side::East))).unwrap();
        assert_eq!(
            metadata(encoded.get(), Some(START)).facing(START),
            Side::East
        );
        assert_eq!(
            empty.encoded(Some((START, Side::North))).unwrap().get(),
            "null"
        );
    }

    fn decode(metadata: &RawValue) -> Project {
        let bytes = format!(
            r#"{{"format":"bendy-dungeon-project","project_version":1,"last_map_id":1,"maps":[{{"id":1,"name":"Heading","cardinal_version":1,"records":{{"floors":[[1,{{"x":0,"z":0,"level":0}}],[2,{{"x":1,"z":0,"level":0}}]],"boundaries":[],"transitions":[],"start":1}},"metadata":{}}}]}}"#,
            metadata.get()
        );
        Project::decode(bytes.as_bytes()).unwrap().0
    }

    #[test]
    fn a_decoded_heading_is_clean_and_the_wire_state_follows_undo() {
        let mut project = decode(&raw("null"));
        assert_eq!(
            project.maps()[&MAP].dungeon().start_facing(),
            Some(Side::North)
        );
        assert!(!project.maps()[&MAP].can_undo());
        project
            .edit_map(MAP, &[Edit::SetStartFacing(START, Side::East)])
            .unwrap();
        let saved = project.maps()[&MAP].metadata_for_save().unwrap();
        let reopened = decode(&saved);
        assert_eq!(
            reopened.maps()[&MAP].dungeon().start_facing(),
            Some(Side::East)
        );
        assert!(!reopened.maps()[&MAP].can_undo());
        assert!(project.undo_map(MAP));
        assert_eq!(
            project.maps()[&MAP].metadata_for_save().unwrap().get(),
            "null"
        );
        assert!(project.redo_map(MAP));
        assert_eq!(
            project.maps()[&MAP].metadata_for_save().unwrap().get(),
            saved.get()
        );

        let legacy = raw(r#"{"bdrpg:start_facing":{"tile":2,"facing":"east"}}"#);
        assert_eq!(
            decode(&legacy).maps()[&MAP].dungeon().start_facing(),
            Some(Side::North)
        );
    }

    #[test]
    fn opaque_metadata_refuses_only_heading_edits() {
        let source = raw("[1e10000]");
        let mut project = decode(&source);
        assert!(!project.maps()[&MAP].start_facing_editable());
        assert_eq!(
            project.edit_map(MAP, &[Edit::SetStartFacing(START, Side::East)]),
            Err(MapEditError::StartFacingUnavailable)
        );
        assert!(!project.maps()[&MAP].can_undo());
        project
            .edit_map(MAP, &[Edit::SetStart(Some(OTHER))])
            .unwrap();
        let map = &project.maps()[&MAP];
        assert_eq!(map.dungeon().start(), Some(OTHER));
        assert_eq!(map.dungeon().start_facing(), Some(Side::North));
        assert_eq!(map.metadata_for_save().unwrap().get(), source.get());
    }

    fn raw(json: &str) -> Metadata {
        RawValue::from_string(json.into()).unwrap()
    }
}
