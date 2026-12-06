#![cfg(not(target_family = "wasm"))]
#[path = "../fixtures/door_and_shortcut.rs"]
mod archive;
#[path = "../fixtures/cardinal.rs"]
mod cardinal;
mod common;

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::project::{MapId, Project};
use bdrpg::storage::SaveError;
use common::TestDir;
use serde_json::{json, Value};
use std::fs;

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
        assert_eq!(saved.dungeon.records(), map.records());
        assert_eq!(saved.dungeon.compile(), map.compile());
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
    let original = project.maps()[&MapId(1)].dungeon.clone();
    assert!(project
        .edit_map(
            MapId(1),
            &[Edit::SetStart(Some(NodeId(20))), Edit::Erase(NodeId(999))]
        )
        .is_err());
    assert_eq!(project.maps()[&MapId(1)].dungeon, original);
    project
        .edit_map(MapId(1), &[Edit::SetStart(Some(NodeId(20)))])
        .unwrap();
    project.save(&dir.0).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    assert_eq!(reopened.maps()[&MapId(1)].dungeon.start(), Some(NodeId(20)));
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
            .dungeon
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
        ("/maps/1/cardinal_version", json!(3)),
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
    assert_eq!(map.dungeon.at(Cell::new(1, -1, 4)), Some(NodeId(23)));
    let compiled = map.dungeon.compile();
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
    assert_eq!(
        Project::open(&dir.0).unwrap().maps()[&MapId(9)]
            .dungeon
            .compile(),
        compiled
    );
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
        project.maps()[&MapId(9)].dungeon,
        expected.maps()[&MapId(9)].dungeon
    );
    project.save(&dir.0).unwrap();
    assert_eq!(
        fs::read_to_string(dir.0.join("project.pre-v2.json")).unwrap(),
        POSITIONAL_V1
    );
    let saved: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    assert_eq!(saved["maps"][0]["cardinal_version"], json!(2));
    assert_eq!(
        Project::open(&dir.0).unwrap().maps()[&MapId(9)].dungeon,
        expected.maps()[&MapId(9)].dungeon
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

/// Load-time guards (R1b N2): out-of-range dimensions and a v2 map without spatial records.
#[test]
fn malformed_spatial_payloads_are_rejected_on_open() {
    let dir = TestDir::new();
    sample().save(&dir.0).unwrap();
    let path = dir.0.join("project.json");
    let good: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    // Assert the specific reason so an unrelated rejection cannot mask a lost guard.
    let dimensions = "InvalidDimensions";
    let no_spatial = "unsupported cardinal version 2";
    for (pointer, value, reason) in [
        (
            "/maps/0/records/spatial/dimensions/elevation_mm",
            json!(100_001),
            dimensions,
        ),
        (
            "/maps/0/records/spatial/dimensions/step_mm",
            json!(0),
            dimensions,
        ),
        ("/maps/0/records/spatial", Value::Null, no_spatial),
    ] {
        let mut bad = good.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
        let err = Project::open(&dir.0).expect_err(pointer).to_string();
        assert!(err.contains(reason), "{pointer}: {err}");
    }
    let mut missing = good.clone();
    missing["maps"][0]["records"]
        .as_object_mut()
        .unwrap()
        .remove("spatial");
    fs::write(&path, serde_json::to_vec(&missing).unwrap()).unwrap();
    let err = Project::open(&dir.0).expect_err("v2 without spatial");
    assert!(err.to_string().contains(no_spatial), "{err}");
}
