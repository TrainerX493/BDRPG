#![cfg(not(target_family = "wasm"))]
#[path = "../fixtures/door_and_shortcut.rs"]
mod archive;
#[path = "../fixtures/cardinal.rs"]
mod cardinal;
mod common;

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::{Anchor, AnchorId, LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::project::{ManifestProblem, MapId, Project};
use bdrpg::spatial::{Cell, Elevation, Side};
use bdrpg::storage::SaveError;
use common::TestDir;
use serde_json::{json, Value};
use std::fs;
use std::io::ErrorKind;

fn sample() -> Project {
    let mut p = Project::default();
    p.add_map("Cardinal".into(), cardinal::map()).unwrap();
    p.add_map("Archive".into(), archive::map()).unwrap();
    p
}

#[test]
fn both_fixtures_reopen_recompile_and_resave_deterministically() {
    let dir = TestDir::new();
    sample().save(&dir.0).unwrap();
    let path = dir.0.join("project.json");
    let bytes = fs::read(&path).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    assert_eq!(reopened.maps().len(), 2);
    for (id, name, map) in [
        (MapId(1), "Cardinal", cardinal::map()),
        (MapId(2), "Archive", archive::map()),
    ] {
        let saved = &reopened.maps()[&id];
        assert_eq!(saved.name, name);
        assert_eq!(saved.dungeon().records(), map.records());
        assert_eq!(saved.dungeon().compile(), map.compile());
    }
    reopened.save(&dir.0).unwrap();
    assert_eq!(bytes, fs::read(path).unwrap());
}

#[test]
fn map_allocation_survives_deletion_edit_and_reopen() {
    let dir = TestDir::new();
    let mut project = sample();
    project.remove_map(MapId(2)).unwrap();
    project.save(&dir.0).unwrap();
    let mut project = Project::open(&dir.0).unwrap();
    assert_eq!(
        project.add_map("Next".into(), Dungeon::default()).unwrap(),
        MapId(3)
    );
    let original = project.maps()[&MapId(1)].dungeon().clone();
    assert!(project
        .edit_map(
            MapId(1),
            &[Edit::SetStart(Some(NodeId(20))), Edit::Erase(NodeId(999))]
        )
        .is_err());
    assert_eq!(project.maps()[&MapId(1)].dungeon(), &original);
    project
        .edit_map(MapId(1), &[Edit::SetStart(Some(NodeId(20)))])
        .unwrap();
    project.save(&dir.0).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    assert_eq!(
        reopened.maps()[&MapId(1)].dungeon().start(),
        Some(NodeId(20))
    );
    assert!(reopened.maps().contains_key(&MapId(3)));
    assert!(!reopened.maps().contains_key(&MapId(2)));
}

#[test]
fn opaque_optional_metadata_survives_an_edit() {
    let dir = TestDir::new();
    sample().save(&dir.0).unwrap();
    let path = dir.0.join("project.json");
    let mut data: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    data["metadata"] = json!("PROJECT_PAYLOAD");
    data["maps"][0]["metadata"] = json!("MAP_PAYLOAD");
    let project_payload = r#"{"example/version": 123456789012345678901234567890}"#;
    let map_payload = r#"[null, {"opaque":1e9999}]"#;
    let bytes = data
        .to_string()
        .replace("\"PROJECT_PAYLOAD\"", project_payload)
        .replace("\"MAP_PAYLOAD\"", map_payload);
    fs::write(&path, bytes).unwrap();
    let mut project = Project::open(&dir.0).unwrap();
    project.edit_map(MapId(1), &[Edit::SetStart(None)]).unwrap();
    project.save(&dir.0).unwrap();
    let saved = fs::read_to_string(path).unwrap();
    assert!(saved.contains(project_payload));
    assert!(saved.contains(map_payload));
    assert_eq!(
        Project::open(&dir.0).unwrap().maps()[&MapId(1)]
            .dungeon()
            .start(),
        None
    );
}

#[test]
fn invalid_second_map_future_schema_and_malformed_files_are_rejected() {
    let dir = TestDir::new();
    sample().save(&dir.0).unwrap();
    let path = dir.0.join("project.json");
    let valid: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for (pointer, value) in [
        ("/format", json!("workshop")),
        ("/project_version", json!(2)),
        ("/maps/1/cardinal_version", json!(4)),
        ("/last_map_id", json!(1)),
        ("/maps/1/id", json!(1)),
        ("/maps/1/id", json!(0)),
        ("/maps/1/records/start", json!(9999)),
        ("/maps/1/records/transitions/0/to", json!(9999)),
    ] {
        let mut bad = valid.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        let bytes = serde_json::to_vec(&bad).unwrap();
        fs::write(&path, &bytes).unwrap();
        assert!(Project::open(&dir.0).is_err(), "accepted {pointer}");
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    let mut bad = valid;
    bad["maps"][1]["records"]["new_required_behavior"] = json!(true);
    fs::write(&path, bad.to_string()).unwrap();
    assert!(Project::open(&dir.0).is_err());
    fs::write(&path, b"{").unwrap();
    assert!(Project::open(&dir.0).is_err());
}

#[test]
fn exhausted_allocator_and_save_failure_preserve_state() {
    let dir = TestDir::new();
    let path = dir.0.join("project.json");
    let p = sample();
    fs::create_dir(&path).unwrap();
    assert!(matches!(p.save(&dir.0), Err(SaveError::BeforeReplace(_))));
    assert!(path.is_dir());
    fs::remove_dir(&path).unwrap();
    p.save(&dir.0).unwrap();
    let mut data: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    data["last_map_id"] = json!(u64::MAX);
    fs::write(&path, data.to_string()).unwrap();
    let mut reopened = Project::open(&dir.0).unwrap();
    assert!(reopened.add_map("Full".into(), Dungeon::default()).is_err());
    assert_eq!(reopened.maps().len(), 2);
    reopened.save(&dir.0).unwrap();
    let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved, data);
}

#[test]
fn literal_v1_preserves_topology_and_backs_up_before_migration() {
    use bdrpg::dungeon::{BoundaryId, TransitionId, TransitionKind};
    use bdrpg::navigation::{LinkId, Travel};
    use bdrpg::spatial::Cell;
    let dir = TestDir::new();
    fs::write(
        dir.0.join("project.json"),
        include_bytes!("../fixtures/cardinal-project-v1.json"),
    )
    .unwrap();
    let mut project = Project::open(&dir.0).unwrap();
    let map = &project.maps()[&MapId(9)];
    assert_eq!(map.name, "Two landings");
    assert_eq!(map.dungeon().at(Cell::new(1, -1, 4)), Some(NodeId(23)));
    // Preserve the v1 fixture's original physical admission for this migration
    // check; the current native default deliberately admits larger rises.
    let compiled = map.dungeon().compile_with_ordinary_step_mm(250);
    let current_compiled = map.dungeon().compile();
    assert_eq!(compiled.boundaries().len(), 2);
    assert_eq!(compiled.links().len(), 4);
    let mut player = compiled.preview().unwrap();
    assert!(!player.follow(LinkId::Neighbor(NodeId(21), NodeId(22))));
    assert_eq!(player.current(), NodeId(21));
    for (id, travel, to) in [
        (
            LinkId::Neighbor(NodeId(21), NodeId(22)),
            Travel::Door(BoundaryId(31)),
            22,
        ),
        (
            LinkId::Transition(TransitionId(41)),
            Travel::Transition(TransitionKind::Stair),
            23,
        ),
        (
            LinkId::Transition(TransitionId(42)),
            Travel::Transition(TransitionKind::Portal),
            21,
        ),
    ] {
        assert_eq!(compiled.links()[&id].travel, travel);
        assert_eq!(compiled.links()[&id].to, NodeId(to));
    }
    assert_eq!(
        project.add_map("Fresh".into(), Dungeon::default()).unwrap(),
        MapId(11)
    );
    let backup = dir.0.join("project.pre-v2.json");
    let legacy = include_bytes!("../fixtures/cardinal-project-v1.json");
    fs::write(&backup, b"prior backup").unwrap();
    assert!(matches!(
        project.save(&dir.0),
        Err(SaveError::BeforeReplace(_))
    ));
    assert_eq!(fs::read(&backup).unwrap(), b"prior backup");
    assert_eq!(fs::read(dir.0.join("project.json")).unwrap(), legacy);
    fs::remove_file(&backup).unwrap();
    project.save(&dir.0).unwrap();
    assert_eq!(fs::read(&backup).unwrap(), legacy);
    // A retry after restoring the original file must accept the matching backup.
    fs::write(dir.0.join("project.json"), legacy).unwrap();
    project.save(&dir.0).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    let reopened_dungeon = reopened.maps()[&MapId(9)].dungeon();
    assert_eq!(
        reopened_dungeon.compile_with_ordinary_step_mm(250),
        compiled
    );
    assert_eq!(reopened_dungeon.compile(), current_compiled);
}

#[cfg(unix)]
#[test]
fn symlink_and_fifo_manifests_are_rejected_without_waiting_for_a_writer() {
    use std::os::unix::fs::symlink;
    use std::process::Command;
    use std::sync::mpsc;
    use std::time::Duration;

    let dir = TestDir::new();
    let path = dir.0.join("project.json");
    sample().save(&dir.0).unwrap();
    fs::rename(&path, dir.0.join("original")).unwrap();
    symlink("original", &path).unwrap();
    assert_eq!(
        Project::open(&dir.0).unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
    fs::remove_file(&path).unwrap();
    assert!(Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap()
        .success());
    let directory = dir.0.clone();
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(Project::open(&directory));
    });
    let result = receiver
        .recv_timeout(Duration::from_secs(3))
        .expect("FIFO blocked manifest open");
    assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidData);
}

/// The positional spelling of fixtures/cardinal-project-v1.json (R1 M3).
const POSITIONAL_V1: &str = r#"["bendy-dungeon-project", 1, 10, [
  [9, "Two landings", 1, [
    [[21, [0, -1, 0]], [22, [1, -1, 0]], [23, [1, -1, 4]]],
    [[22, "west", [31, "door"]], [21, "north", [32, "wall"]]],
    [[41, 22, 23, "stair"], [42, 23, 21, "portal"]],
    21
  ]]
]]"#;

#[test]
fn positional_v1_opens_backs_up_and_saves_in_named_form() {
    let named = TestDir::new();
    fs::write(
        named.0.join("project.json"),
        include_bytes!("../fixtures/cardinal-project-v1.json"),
    )
    .unwrap();
    let expected = Project::open(&named.0).unwrap();

    let dir = TestDir::new();
    let manifest = dir.0.join("project.json");
    fs::write(&manifest, POSITIONAL_V1).unwrap();
    let project = Project::open(&dir.0).unwrap();
    assert_eq!(
        project.maps()[&MapId(9)].dungeon(),
        expected.maps()[&MapId(9)].dungeon()
    );
    project.save(&dir.0).unwrap();
    assert_eq!(
        fs::read_to_string(dir.0.join("project.pre-v2.json")).unwrap(),
        POSITIONAL_V1
    );
    let saved: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    assert_eq!(saved["maps"][0]["cardinal_version"], json!(2));
    assert_eq!(
        Project::open(&dir.0).unwrap().maps()[&MapId(9)].dungeon(),
        expected.maps()[&MapId(9)].dungeon()
    );
}

#[test]
fn positional_v2_manifest_is_replaced_without_a_backup() {
    let dir = TestDir::new();
    fs::write(
        dir.0.join("project.json"),
        r#"["bendy-dungeon-project",1,0,[]]"#,
    )
    .unwrap();
    let project = Project::open(&dir.0).unwrap();
    assert!(project.maps().is_empty());
    project.save(&dir.0).unwrap();
    assert!(!dir.0.join("project.pre-v2.json").exists());
    let saved: Value =
        serde_json::from_slice(&fs::read(dir.0.join("project.json")).unwrap()).unwrap();
    assert_eq!(saved["format"], json!("bendy-dungeon-project"));
}

/// Populates every `spatial` record, including a stair run beside a portal.
fn spatial_sample() -> Project {
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(2), Cell::new(1, 0, 0)),
            Edit::Paint(NodeId(3), Cell::new(2, 0, 1)),
            Edit::SetBoundary(
                NodeId(1),
                Side::North,
                Boundary {
                    id: BoundaryId(4),
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::Open(NodeId(1), Side::East),
            Edit::AddTransition(Transition {
                id: TransitionId(6),
                from: NodeId(2),
                to: NodeId(3),
                kind: TransitionKind::Stair,
            }),
            Edit::AddTransition(Transition {
                id: TransitionId(7),
                from: NodeId(3),
                to: NodeId(1),
                kind: TransitionKind::Portal,
            }),
            Edit::SetStairRun(TransitionId(6), true),
            Edit::SetExteriorWalls(true),
            Edit::Layout(LayoutEdit::SetSubdivisions(8)),
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(1),
                Surface {
                    min: [0, 0],
                    max: [8, 8],
                    level: Elevation::from_level(0),
                },
            )),
            Edit::Layout(LayoutEdit::AddAnchor(
                AnchorId(1),
                Anchor {
                    owner: SurfaceRef::Custom(SurfaceId(1)),
                    offset: [2, 2],
                },
            )),
            Edit::Layout(LayoutEdit::AddAnchor(
                AnchorId(2),
                Anchor {
                    owner: SurfaceRef::Floor(NodeId(1)),
                    offset: [4, 4],
                },
            )),
            Edit::SetStart(Some(NodeId(1))),
        ])
        .unwrap();
    let mut p = Project::default();
    p.add_map("Spatial".into(), map).unwrap();
    p
}

#[test]
fn malformed_spatial_payloads_are_rejected_on_open() {
    let dir = TestDir::new();
    spatial_sample().save(&dir.0).unwrap();
    let path = dir.0.join("project.json");
    let good: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    // Assert the specific reason so an unrelated rejection cannot mask a lost guard.
    let spatial = "/maps/0/records/spatial";
    let dimensions = "InvalidDimensions";
    let subdivisions = "InvalidLayout(InvalidSubdivisions)";
    let allocation = "InvalidAllocation";
    let no_spatial = "map 1: cardinal version 2 is missing its `spatial` records";
    for (pointer, value, reason) in [
        ("/dimensions/elevation_mm", json!(100_001), dimensions),
        ("/dimensions/step_mm", json!(0), dimensions),
        (
            "/stair_runs",
            json!([6, 7]),
            "InvalidStair(TransitionId(7))",
        ),
        (
            "/stair_runs",
            json!([6, 6]),
            "InvalidStair(TransitionId(6))",
        ),
        (
            "/stair_runs",
            json!([6, 99]),
            "InvalidStair(TransitionId(99))",
        ),
        ("/layout/subdivisions", json!(7), subdivisions),
        ("/layout/subdivisions", json!(0), subdivisions),
        (
            "/layout/surfaces/0/0",
            json!(0),
            "UnavailableSurfaceId(SurfaceId(0))",
        ),
        (
            "/layout/surfaces/0/0",
            json!(2),
            "UnavailableSurfaceId(SurfaceId(2))",
        ),
        (
            "/layout/surfaces/0/1",
            json!({"min": [8, 8], "max": [0, 0], "level": 0}),
            "InvalidLayout(InvalidRectangle)",
        ),
        ("/allocations/nodes", json!(2), allocation),
        ("/allocations/boundaries", json!(4), allocation),
        ("/allocations/transitions", json!(6), allocation),
        ("", Value::Null, no_spatial),
    ] {
        let pointer = format!("{spatial}{pointer}");
        let mut bad = good.clone();
        *bad.pointer_mut(&pointer).unwrap() = value;
        fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
        let err = Project::open(&dir.0).expect_err(&pointer).to_string();
        assert!(err.contains(reason), "{pointer}: {err}");
    }
    for (object, key, reason) in [
        ("/maps/0/records", "spatial", no_spatial),
        (spatial, "stair_runs", "missing field `stair_runs`"),
    ] {
        let mut missing = good.clone();
        missing
            .pointer_mut(object)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove(key);
        fs::write(&path, serde_json::to_vec(&missing).unwrap()).unwrap();
        let err = Project::open(&dir.0).expect_err(key).to_string();
        assert!(err.contains(reason), "{key}: {err}");
    }
    let mut v1 = good.clone();
    v1["maps"][0]["cardinal_version"] = json!(1);
    fs::write(&path, serde_json::to_vec(&v1).unwrap()).unwrap();
    let err = Project::open(&dir.0).unwrap_err().to_string();
    assert!(
        err.contains("map 1: cardinal version 1 does not allow `spatial` records"),
        "{err}"
    );
    for object in structural_objects(&good, String::new()) {
        let mut unknown = good.clone();
        unknown.pointer_mut(&object).unwrap()["unexpected"] = json!(true);
        fs::write(&path, serde_json::to_vec(&unknown).unwrap()).unwrap();
        let err = Project::open(&dir.0).expect_err(&object).to_string();
        assert!(
            err.contains("unknown field `unexpected`"),
            "{object}: {err}"
        );
    }
}

/// Pointers to every record object; single-key objects are enum variants and `metadata` is open.
fn structural_objects(value: &Value, pointer: String) -> Vec<String> {
    let mut found = Vec::new();
    match value {
        Value::Object(fields) => {
            if fields.len() > 1 {
                found.push(pointer.clone());
            }
            for (key, child) in fields.iter().filter(|(key, _)| *key != "metadata") {
                found.extend(structural_objects(child, format!("{pointer}/{key}")));
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                found.extend(structural_objects(child, format!("{pointer}/{index}")));
            }
        }
        _ => {}
    }
    found
}

#[test]
fn positional_v2_with_four_element_records_is_rejected() {
    let dir = TestDir::new();
    let v2 = POSITIONAL_V1.replacen("\"Two landings\", 1,", "\"Two landings\", 2,", 1);
    assert_ne!(v2, POSITIONAL_V1);
    fs::write(dir.0.join("project.json"), v2).unwrap();
    let err = Project::open(&dir.0).unwrap_err().to_string();
    assert!(
        err.contains("map 9: cardinal version 2 is missing its `spatial` records"),
        "{err}"
    );
}

/// Rewrites every JSON object as an array of its values in document order. Single-key
/// objects stay named because they encode enum variants such as `{"custom": 1}`.
struct Positional(Value);

impl<'de> serde::Deserialize<'de> for Positional {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Positional;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("JSON")
            }
            fn visit_unit<E>(self) -> Result<Positional, E> {
                Ok(Positional(Value::Null))
            }
            fn visit_bool<E>(self, v: bool) -> Result<Positional, E> {
                Ok(Positional(v.into()))
            }
            fn visit_i64<E>(self, v: i64) -> Result<Positional, E> {
                Ok(Positional(v.into()))
            }
            fn visit_u64<E>(self, v: u64) -> Result<Positional, E> {
                Ok(Positional(v.into()))
            }
            fn visit_str<E>(self, v: &str) -> Result<Positional, E> {
                Ok(Positional(v.into()))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Positional, A::Error> {
                let mut items = Vec::new();
                while let Some(Positional(item)) = seq.next_element()? {
                    items.push(item);
                }
                Ok(Positional(Value::Array(items)))
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Positional, A::Error> {
                let mut entries = Vec::new();
                while let Some((key, Positional(value))) = map.next_entry::<String, _>()? {
                    entries.push((key, value));
                }
                Ok(Positional(if entries.len() == 1 {
                    Value::Object(entries.into_iter().collect())
                } else {
                    Value::Array(entries.into_iter().map(|(_, value)| value).collect())
                }))
            }
        }
        input.deserialize_any(Visitor)
    }
}

#[test]
fn writer_output_round_trips_in_positional_form() {
    let named = TestDir::new();
    let project = spatial_sample();
    project.save(&named.0).unwrap();
    let written = fs::read(named.0.join("project.json")).unwrap();
    let Positional(positional) = serde_json::from_slice(&written).unwrap();
    let mut named_keys = Vec::new();
    collect_keys(&positional, &mut named_keys);
    named_keys.sort();
    named_keys.dedup();
    assert_eq!(
        named_keys,
        ["custom", "floor"],
        "only enum variants stay named"
    );

    let dir = TestDir::new();
    let manifest = dir.0.join("project.json");
    fs::write(&manifest, serde_json::to_vec(&positional).unwrap()).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    assert_eq!(
        reopened.maps()[&MapId(1)].dungeon(),
        project.maps()[&MapId(1)].dungeon()
    );
    reopened.save(&dir.0).unwrap();
    assert!(!dir.0.join("project.pre-v2.json").exists());
    assert_eq!(fs::read(&manifest).unwrap(), written);
}

#[cfg(unix)]
#[test]
fn read_only_directory_refuses_save_and_keeps_the_manifest() {
    use std::os::unix::fs::PermissionsExt;
    // Root bypasses directory permissions, so the save would succeed.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipped: running as root ignores the read-only directory");
        return;
    }
    let dir = TestDir::new();
    let project = sample();
    project.save(&dir.0).unwrap();
    let manifest = dir.0.join("project.json");
    let before = fs::read(&manifest).unwrap();
    fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o555)).unwrap();
    let result = project.save(&dir.0);
    fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o755)).unwrap();
    let Err(SaveError::BeforeReplace(err)) = result else {
        panic!("saved into a read-only directory: {result:?}");
    };
    assert_eq!(err.kind(), ErrorKind::PermissionDenied);
    assert_eq!(fs::read(&manifest).unwrap(), before);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn migration_backup_path_that_is_a_directory_or_symlink_aborts_the_save() {
    use std::os::unix::fs::symlink;
    let legacy = include_bytes!("../fixtures/cardinal-project-v1.json");
    for occupant in ["directory", "symlink"] {
        let dir = TestDir::new();
        let manifest = dir.0.join("project.json");
        let backup = dir.0.join("project.pre-v2.json");
        let target = dir.0.join("target.json");
        fs::write(&manifest, legacy).unwrap();
        if occupant == "directory" {
            fs::create_dir(&backup).unwrap();
        } else {
            fs::write(&target, legacy).unwrap();
            symlink(&target, &backup).unwrap();
        }
        let project = Project::open(&dir.0).unwrap();
        let Err(SaveError::BeforeReplace(err)) = project.save(&dir.0) else {
            panic!("{occupant}: save was not refused before replacement");
        };
        assert_eq!(err.kind(), ErrorKind::InvalidInput, "{occupant}: {err}");
        assert!(err.to_string().contains("regular project file"), "{err}");
        assert_eq!(fs::read(&manifest).unwrap(), legacy);
        if occupant == "directory" {
            assert!(backup.is_dir());
        } else {
            assert_eq!(fs::read_link(&backup).unwrap(), target);
            assert_eq!(fs::read(&target).unwrap(), legacy);
        }
    }
}

/// A truncated manifest, invalid JSON and a newer project version.
fn unreadable_manifests() -> [Vec<u8>; 3] {
    let dir = TestDir::new();
    sample().save(&dir.0).unwrap();
    let valid = fs::read(dir.0.join("project.json")).unwrap();
    let newer = br#"{"format": "bendy-dungeon-project", "project_version": 2, "regions": []}"#;
    [
        valid[..valid.len() / 2].to_vec(),
        br#"{"format": "bendy-dungeon-project", "project_version": 1,,}"#.to_vec(),
        newer.to_vec(),
    ]
}

/// Saves over `bytes` and returns the refusal and its message after checking that
/// nothing on disk changed.
fn refusal(bytes: &[u8]) -> (ManifestProblem, String) {
    let dir = TestDir::new();
    let manifest = dir.0.join("project.json");
    fs::write(&manifest, bytes).unwrap();
    let err = match sample().save(&dir.0) {
        Err(SaveError::Unreadable(err)) => err,
        other => panic!("save was not refused as unreadable: {other:?}"),
    };
    assert_eq!(err.path, manifest);
    let message = err.to_string();
    assert!(
        message.starts_with(&manifest.display().to_string()),
        "{message}"
    );
    assert_eq!(fs::read(&manifest).unwrap(), bytes);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    (err.problem, message)
}

#[test]
fn save_over_an_unreadable_manifest_names_the_file_and_the_problem() {
    let [truncated, invalid, newer] = unreadable_manifests();
    let (problem, message) = refusal(&truncated);
    assert!(matches!(problem, ManifestProblem::Truncated), "{message}");
    assert!(message.ends_with(": the file is truncated"), "{message}");
    let (problem, message) = refusal(&invalid);
    assert!(
        matches!(problem, ManifestProblem::InvalidJson(_)),
        "{message}"
    );
    assert!(
        message.ends_with(": invalid JSON: key must be a string at line 1 column 58"),
        "{message}"
    );
    let (problem, message) = refusal(&newer);
    assert!(
        matches!(problem, ManifestProblem::UnsupportedProjectVersion(2)),
        "{message}"
    );
    assert!(
        message.contains(": project version 2 is not supported"),
        "{message}"
    );
    let mut data: Value = serde_json::from_slice(&valid_manifest()).unwrap();
    data["format"] = json!("workshop");
    let (problem, message) = refusal(&serde_json::to_vec(&data).unwrap());
    assert!(
        matches!(&problem, ManifestProblem::UnsupportedFormat(f) if f == "workshop"),
        "{message}"
    );
    let mut data: Value = serde_json::from_slice(&valid_manifest()).unwrap();
    data["maps"][0]["cardinal_version"] = json!(4);
    let (problem, message) = refusal(&serde_json::to_vec(&data).unwrap());
    assert!(
        matches!(problem, ManifestProblem::UnsupportedCardinalVersion(4)),
        "{message}"
    );
    let mut data: Value = serde_json::from_slice(&valid_manifest()).unwrap();
    data["maps"][0]["records"]
        .as_object_mut()
        .unwrap()
        .remove("spatial");
    let (problem, message) = refusal(&serde_json::to_vec(&data).unwrap());
    assert!(
        matches!(problem, ManifestProblem::InvalidProject(_)),
        "{message}"
    );
    assert!(
        message.ends_with(
            ": invalid project: map 1: cardinal version 2 is missing its `spatial` records"
        ),
        "{message}"
    );
}

fn valid_manifest() -> Vec<u8> {
    let dir = TestDir::new();
    sample().save(&dir.0).unwrap();
    fs::read(dir.0.join("project.json")).unwrap()
}

#[test]
fn recovery_over_a_readable_v1_manifest_still_backs_it_up() {
    let legacy = include_bytes!("../fixtures/cardinal-project-v1.json");
    let dir = TestDir::new();
    fs::write(dir.0.join("project.json"), legacy).unwrap();
    let project = Project::open(&dir.0).unwrap();
    assert_eq!(project.save_preserving_unreadable(&dir.0).unwrap(), None);
    assert_eq!(fs::read(dir.0.join("project.pre-v2.json")).unwrap(), legacy);
    assert!(!dir.0.join("project.unreadable-1.json").exists());
}

#[test]
fn a_broken_v1_manifest_is_refused_then_kept_in_a_sidecar() {
    let mut data: Value =
        serde_json::from_slice(include_bytes!("../fixtures/cardinal-project-v1.json")).unwrap();
    data["maps"][0]["records"]["start"] = json!(9999);
    let broken = serde_json::to_vec(&data).unwrap();
    let (problem, message) = refusal(&broken);
    assert!(
        matches!(problem, ManifestProblem::InvalidProject(_)),
        "{message}"
    );
    let dir = TestDir::new();
    fs::write(dir.0.join("project.json"), &broken).unwrap();
    let sidecar = sample()
        .save_preserving_unreadable(&dir.0)
        .unwrap()
        .unwrap();
    assert_eq!(fs::read(sidecar).unwrap(), broken);
    assert!(!dir.0.join("project.pre-v2.json").exists());
}

#[test]
fn a_broken_record_in_a_supported_version_is_refused_and_recoverable() {
    let dir = TestDir::new();
    sample().save(&dir.0).unwrap();
    let manifest = dir.0.join("project.json");
    let mut data: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    data["maps"][1]["records"]["transitions"][0]["to"] = json!(9999);
    let broken = serde_json::to_vec(&data).unwrap();
    let (problem, message) = refusal(&broken);
    assert!(
        matches!(problem, ManifestProblem::InvalidProject(_)),
        "{message}"
    );
    assert!(message.contains(": invalid project: map 2: "), "{message}");
    fs::write(&manifest, &broken).unwrap();
    let sidecar = sample()
        .save_preserving_unreadable(&dir.0)
        .unwrap()
        .unwrap();
    assert_eq!(fs::read(sidecar).unwrap(), broken);
    Project::open(&dir.0).unwrap();
}

#[test]
fn recovery_keeps_the_exact_bytes_then_saves_a_project_that_reopens() {
    for bytes in unreadable_manifests() {
        let dir = TestDir::new();
        fs::write(dir.0.join("project.json"), &bytes).unwrap();
        let project = sample();
        let sidecar = project.save_preserving_unreadable(&dir.0).unwrap();
        assert_eq!(sidecar, Some(dir.0.join("project.unreadable-1.json")));
        assert_eq!(fs::read(sidecar.unwrap()).unwrap(), bytes);
        let reopened = Project::open(&dir.0).unwrap();
        assert_eq!(reopened.maps().len(), 2);
        assert_eq!(
            reopened.maps()[&MapId(2)].dungeon(),
            project.maps()[&MapId(2)].dungeon()
        );
        assert_eq!(project.save_preserving_unreadable(&dir.0).unwrap(), None);
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
    }
}

#[test]
fn a_second_recovery_never_overwrites_the_first_sidecar() {
    let [first, second, _] = unreadable_manifests();
    let dir = TestDir::new();
    let manifest = dir.0.join("project.json");
    fs::write(&manifest, &first).unwrap();
    sample().save_preserving_unreadable(&dir.0).unwrap();
    fs::write(&manifest, &second).unwrap();
    let sidecar = sample().save_preserving_unreadable(&dir.0).unwrap();
    assert_eq!(sidecar, Some(dir.0.join("project.unreadable-2.json")));
    assert_eq!(
        fs::read(dir.0.join("project.unreadable-1.json")).unwrap(),
        first
    );
    assert_eq!(fs::read(sidecar.unwrap()).unwrap(), second);
}

#[test]
fn a_sidecar_that_cannot_be_written_leaves_the_manifest_untouched() {
    let [truncated, ..] = unreadable_manifests();
    let dir = TestDir::new();
    let manifest = dir.0.join("project.json");
    let occupied = dir.0.join("project.unreadable-1.json");
    fs::write(&manifest, &truncated).unwrap();
    fs::create_dir(&occupied).unwrap();
    let result = sample().save_preserving_unreadable(&dir.0);
    let Err(SaveError::BeforeReplace(err)) = result else {
        panic!("recovery did not stop before replacement: {result:?}");
    };
    assert_eq!(err.kind(), ErrorKind::InvalidInput, "{err}");
    assert_eq!(fs::read(&manifest).unwrap(), truncated);
    assert!(occupied.is_dir());
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
}

fn collect_keys(value: &Value, keys: &mut Vec<String>) {
    match value {
        Value::Object(fields) => {
            for (key, child) in fields {
                keys.push(key.clone());
                collect_keys(child, keys);
            }
        }
        Value::Array(items) => items.iter().for_each(|child| collect_keys(child, keys)),
        _ => {}
    }
}
