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
use bdrpg::project::{Found, ManifestProblem, MapId, Project};
use bdrpg::spatial::{Cell, Elevation, Side};
use bdrpg::storage::SaveError;
use common::TestDir;
use serde_json::{json, Value};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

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
        ("/project_version", json!(4)),
        ("/last_map_id", json!(1)),
        ("/maps/1/id", json!(1)),
        ("/maps/1/id", json!(0)),
        (
            "/maps/1/records/start",
            json!({"floor": 9999, "facing": "north"}),
        ),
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

/// Populates every record.
fn full_sample() -> Project {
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
                id: TransitionId(7),
                from: NodeId(3),
                to: NodeId(1),
                kind: TransitionKind::Portal,
            }),
            Edit::SetSmoothUphill(NodeId(2), true),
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
    p.add_map("Full".into(), map).unwrap();
    p
}

#[test]
fn malformed_records_are_rejected_on_open() {
    let dir = TestDir::new();
    full_sample().save(&dir.0).unwrap();
    let path = dir.0.join("project.json");
    let good: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    // Assert the specific reason so an unrelated rejection cannot mask a lost guard.
    let records = "/maps/0/records";
    let dimensions = "InvalidDimensions";
    let subdivisions = "InvalidLayout(InvalidSubdivisions)";
    let allocation = "InvalidAllocation";
    let height = "tenths outside the elevation range";
    let not_integer = "expected i32";
    let level = "/floors/0/1/level_tenths";
    for (pointer, value, reason) in [
        ("/dimensions/elevation_mm", json!(100_001), dimensions),
        ("/dimensions/step_mm", json!(0), dimensions),
        (level, json!(-327_681), height),
        (level, json!(327_671), height),
        (level, json!(-0.6), not_integer),
        (level, json!("-6"), not_integer),
        (
            "/smooth_uphill",
            json!([2, 2]),
            "DuplicateSmoothUphill(NodeId(2))",
        ),
        ("/smooth_uphill", json!([9]), "MissingNode(NodeId(9))"),
        ("/transitions/0/kind", json!("stair"), "unknown variant"),
        ("/start/floor", json!(9), "MissingNode(NodeId(9))"),
        ("/start", json!(1), "expected struct StartRecord"),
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
            json!({"min": [8, 8], "max": [0, 0], "level_tenths": 0}),
            "InvalidLayout(InvalidRectangle)",
        ),
        ("/layout/surfaces/0/1/level_tenths", json!(327_671), height),
        ("/allocations/nodes", json!(2), allocation),
        ("/allocations/boundaries", json!(3), allocation),
        ("/allocations/transitions", json!(6), allocation),
    ] {
        let mut bad = good.clone();
        *bad.pointer_mut(&format!("{records}{pointer}")).unwrap() = value.clone();
        fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
        let err = Project::open(&dir.0).expect_err(pointer).to_string();
        assert!(err.contains(reason), "{pointer} = {value}: {err}");
    }
    // Every field is required but the opaque `metadata`, and none may be unknown or repeated.
    for object in structural_objects(&good, String::new()) {
        for key in good.pointer(&object).unwrap().as_object().unwrap().keys() {
            if key == "metadata" {
                continue;
            }
            let mut missing = good.clone();
            let fields = missing.pointer_mut(&object).unwrap();
            fields.as_object_mut().unwrap().remove(key);
            fs::write(&path, serde_json::to_vec(&missing).unwrap()).unwrap();
            let err = Project::open(&dir.0).expect_err(key).to_string();
            assert!(
                err.contains(&format!("missing field `{key}`")),
                "{object}/{key}: {err}"
            );
        }
        let mut unknown = good.clone();
        unknown.pointer_mut(&object).unwrap()["unexpected"] = json!(true);
        fs::write(&path, serde_json::to_vec(&unknown).unwrap()).unwrap();
        let err = Project::open(&dir.0).expect_err(&object).to_string();
        assert!(
            err.contains("unknown field `unexpected`"),
            "{object}: {err}"
        );
    }
    let text = good.to_string();
    let twice = text.replacen(
        r#""level_tenths":0"#,
        r#""level_tenths":0,"level_tenths":1"#,
        1,
    );
    assert_ne!(twice, text);
    fs::write(&path, twice).unwrap();
    let err = Project::open(&dir.0).unwrap_err().to_string();
    assert!(err.contains("duplicate field `level_tenths`"), "{err}");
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

/// Both earlier native formats are refused before their map records are decoded.
#[test]
fn projects_from_earlier_versions_are_refused_and_left_alone() {
    let cases = [
        (
            1,
            include_bytes!("../fixtures/earlier-project.json").as_slice(),
        ),
        (2, include_bytes!("../fixtures/project-v2.json").as_slice()),
    ];
    for (version, whole) in cases {
        // Even a recognizable earlier header with unreadable records is not a recovery case.
        let broken = format!(
            r#"{{"format":"bendy-dungeon-project","project_version":{version},"maps":[{{"records":"unreadable"}}]}}"#
        );
        for (bytes, case) in [(whole, "whole"), (broken.as_bytes(), "broken")] {
            let dir = TestDir::new();
            let manifest = dir.0.join("project.json");
            fs::write(&manifest, bytes).unwrap();
            for opened in [
                Project::open(&dir.0),
                Project::open_bound(&dir.0).map(|(project, _)| project),
            ] {
                let err = opened.unwrap_err();
                assert_eq!(err.kind(), ErrorKind::InvalidData);
                assert_eq!(
                    err.to_string(),
                    format!("an earlier version of BDRPG saved this project (version {version}); this build opens only version 3"),
                    "version {version}, {case}"
                );
            }
            // Save As can keep a damaged file and take its place. It never takes this one's.
            for refused in [
                Found::look(&dir.0).map(drop),
                full_sample().save(&dir.0).map(drop),
            ] {
                let Err(SaveError::BeforeReplace(err)) = refused else {
                    panic!("version {version}, {case}: an earlier project can be replaced");
                };
                assert!(err.to_string().contains("choose another folder"), "{err}");
            }
            assert!(matches!(
                full_sample().save_as(&dir.0, Found::Nothing),
                Err(SaveError::Changed)
            ));
            assert_eq!(fs::read(&manifest).unwrap(), bytes);
            assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
        }
    }
}

/// The checked-in file pins every spelling of the format, so it never changes with the writer.
#[test]
fn the_pinned_project_file_opens_as_written_and_saves_unchanged() {
    use bdrpg::navigation::{LinkId, Travel};
    let pinned = include_str!("../fixtures/project-v3.json");
    let dir = TestDir::new();
    let path = dir.0.join("project.json");
    fs::write(&path, pinned).unwrap();
    let (mut project, mut binding) = Project::open_bound(&dir.0).unwrap();
    project.save_bound(&mut binding).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), pinned);

    let map = &project.maps()[&MapId(9)];
    assert_eq!(map.name, "Two landings");
    let map = map.dungeon();
    let floor = |x, z, tenths| {
        map.at(Cell {
            x,
            z,
            level: Elevation::from_tenths(tenths).unwrap(),
        })
    };
    assert_eq!(floor(0, -1, 0), Some(NodeId(21)));
    assert_eq!(floor(1, -1, 0), Some(NodeId(22)));
    assert_eq!(floor(2, -1, -6), Some(NodeId(23)));
    assert_eq!(
        map.smooth_uphill_tiles().collect::<Vec<_>>(),
        [NodeId(22), NodeId(23)]
    );
    assert_eq!(map.start(), Some(NodeId(21)));
    assert_eq!(map.start_facing(), Some(Side::East));
    let surface = map.layout().custom_surfaces()[&SurfaceId(3)];
    assert_eq!(surface.level.tenths(), 15);
    // All three record kinds keep their IDs. An intentionally unassigned west
    // side remains absent on load even with the future Auto Wall preference on.
    assert!(map.exterior_walls());
    let first = map.floors()[&NodeId(21)];
    for (side, id, kind) in [
        (Side::North, 32, BoundaryKind::Wall),
        (Side::East, 31, BoundaryKind::Door),
        (Side::South, 33, BoundaryKind::Opening),
    ] {
        assert_eq!(
            map.boundaries()[&first.edge(side)],
            Boundary {
                id: BoundaryId(id),
                kind
            }
        );
    }
    assert_eq!(map.boundaries().len(), 3);
    assert!(!map.boundaries().contains_key(&first.edge(Side::West)));
    assert_eq!(map.next_boundary_id(), Some(BoundaryId(34)));
    let compiled = map.compile();
    assert_eq!(compiled.boundaries().len(), 3);
    assert!(compiled.ramps().contains_key(&(NodeId(23), NodeId(22))));
    for (id, travel, to) in [
        (
            LinkId::Neighbor(NodeId(21), NodeId(22)),
            Travel::Door(BoundaryId(31)),
            22,
        ),
        (LinkId::Neighbor(NodeId(22), NodeId(23)), Travel::Walk, 23),
        (
            LinkId::Transition(TransitionId(42)),
            Travel::Transition(TransitionKind::Portal),
            21,
        ),
    ] {
        assert_eq!(compiled.links()[&id].travel, travel);
        assert_eq!(compiled.links()[&id].to, NodeId(to));
    }
    // A second open and Save must neither materialize a boundary nor erase the Opening.
    let (reopened, mut rebound) = Project::open_bound(&dir.0).unwrap();
    let repeated = reopened.maps()[&MapId(9)].dungeon();
    assert_eq!(repeated.records(), map.records());
    assert_eq!(repeated.compile(), compiled);
    reopened.save_bound(&mut rebound).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), pinned);
    // The file has used up map 10, tile 9007199254740993, surface 9 and anchor 4.
    assert_eq!(map.next_node_id(), Some(NodeId(9_007_199_254_740_994)));
    assert_eq!(map.layout().next_surface_id(), Some(SurfaceId(10)));
    assert_eq!(map.layout().next_anchor_id(), Some(AnchorId(5)));
    assert_eq!(
        project.add_map("Fresh".into(), Dungeon::default()).unwrap(),
        MapId(11)
    );
}

#[test]
fn the_lowest_and_highest_floors_reopen() {
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), Cell::new(0, 0, i16::MIN)),
            Edit::Paint(NodeId(2), Cell::new(8, 3, i16::MAX)),
        ])
        .unwrap();
    let mut project = Project::default();
    let id = project.add_map("Shaft".into(), map.clone()).unwrap();
    let dir = TestDir::new();
    project.save(&dir.0).unwrap();
    assert_eq!(Project::open(&dir.0).unwrap().maps()[&id].dungeon(), &map);
}

/// Save over `directory`, keeping an unreadable manifest's bytes. Returns their new path.
fn recover(project: &Project, directory: &Path) -> Result<Option<PathBuf>, SaveError> {
    project
        .save_as(directory, Found::look(directory)?)
        .map(|(_, report)| report.kept)
}

/// A truncated manifest, invalid JSON and a newer project version.
fn unreadable_manifests() -> [Vec<u8>; 3] {
    let dir = TestDir::new();
    sample().save(&dir.0).unwrap();
    let valid = fs::read(dir.0.join("project.json")).unwrap();
    let newer = br#"{"format": "bendy-dungeon-project", "project_version": 4, "regions": []}"#;
    [
        valid[..valid.len() / 2].to_vec(),
        br#"{"format": "bendy-dungeon-project", "project_version": 3,,}"#.to_vec(),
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
        matches!(problem, ManifestProblem::UnsupportedProjectVersion(4)),
        "{message}"
    );
    assert!(
        message.contains(": project version 4 is not supported"),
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
    data["maps"][0]["records"]
        .as_object_mut()
        .unwrap()
        .remove("layout");
    let (problem, message) = refusal(&serde_json::to_vec(&data).unwrap());
    assert!(
        matches!(problem, ManifestProblem::InvalidProject(_)),
        "{message}"
    );
    assert!(
        message.contains(": invalid project: missing field `layout`"),
        "{message}"
    );
}

fn valid_manifest() -> Vec<u8> {
    let dir = TestDir::new();
    sample().save(&dir.0).unwrap();
    fs::read(dir.0.join("project.json")).unwrap()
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
    let sidecar = recover(&sample(), &dir.0).unwrap().unwrap();
    assert_eq!(fs::read(sidecar).unwrap(), broken);
    Project::open(&dir.0).unwrap();
}

#[test]
fn recovery_keeps_the_exact_bytes_then_saves_a_project_that_reopens() {
    for bytes in unreadable_manifests() {
        let dir = TestDir::new();
        fs::write(dir.0.join("project.json"), &bytes).unwrap();
        let project = sample();
        let sidecar = recover(&project, &dir.0).unwrap();
        assert_eq!(sidecar, Some(dir.0.join("project.unreadable-1.json")));
        assert_eq!(fs::read(sidecar.unwrap()).unwrap(), bytes);
        let reopened = Project::open(&dir.0).unwrap();
        assert_eq!(reopened.maps().len(), 2);
        assert_eq!(
            reopened.maps()[&MapId(2)].dungeon(),
            project.maps()[&MapId(2)].dungeon()
        );
        assert_eq!(recover(&project, &dir.0).unwrap(), None);
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
    }
}

#[test]
fn a_second_recovery_never_overwrites_the_first_sidecar() {
    let [first, second, _] = unreadable_manifests();
    let dir = TestDir::new();
    let manifest = dir.0.join("project.json");
    fs::write(&manifest, &first).unwrap();
    recover(&sample(), &dir.0).unwrap();
    fs::write(&manifest, &second).unwrap();
    let sidecar = recover(&sample(), &dir.0).unwrap();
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
    let result = recover(&sample(), &dir.0);
    let Err(SaveError::BeforeReplace(err)) = result else {
        panic!("recovery did not stop before replacement: {result:?}");
    };
    assert_eq!(err.kind(), ErrorKind::InvalidInput, "{err}");
    assert_eq!(fs::read(&manifest).unwrap(), truncated);
    assert!(occupied.is_dir());
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
}

#[test]
fn a_new_project_never_uses_an_existing_folder() {
    let root = TestDir::new();
    let project = Project::default();
    for taken in [root.0.clone(), root.0.join("missing").join("project")] {
        assert!(matches!(
            project.create_new(&taken),
            Err(SaveError::BeforeReplace(_))
        ));
    }
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 0);
}

#[test]
fn only_one_of_two_new_projects_gets_the_folder() {
    let root = TestDir::new();
    for round in 0..50 {
        let folder = root.0.join(round.to_string());
        let start = std::sync::Barrier::new(2);
        let create = |name: &str| {
            let mut project = Project::default();
            project.add_map(name.into(), cardinal::map()).unwrap();
            start.wait();
            project.create_new(&folder)
        };
        let [a, b] = std::thread::scope(|s| {
            let a = s.spawn(|| create("a"));
            let b = s.spawn(|| create("b"));
            [a.join().unwrap(), b.join().unwrap()]
        });
        let (winner, lost) = match (a, b) {
            (Ok(_), Err(lost)) => ("a", lost),
            (Err(lost), Ok(_)) => ("b", lost),
            both => panic!("{both:?}"),
        };
        assert!(matches!(lost, SaveError::BeforeReplace(err)
            if err.kind() == ErrorKind::AlreadyExists));
        let saved = Project::open(&folder).unwrap();
        assert_eq!(saved.maps()[&MapId(1)].name, winner);
    }
}

/// Both looked before either saved, as when two people answer the same question. Only Linux
/// takes a lock.
#[cfg(target_os = "linux")]
#[test]
fn only_one_of_two_save_as_runs_gets_the_folder() {
    let root = TestDir::new();
    for round in 0..60 {
        let folder = root.0.join(round.to_string());
        if round % 3 > 0 {
            fs::create_dir(&folder).unwrap();
        }
        if round % 3 > 1 {
            sample().save(&folder).unwrap();
        }
        let start = std::sync::Barrier::new(2);
        let save_as = |name: &str| {
            let mut project = Project::default();
            project.add_map(name.into(), cardinal::map()).unwrap();
            let found = Found::look(&folder).unwrap();
            start.wait();
            project.save_as(&folder, found)
        };
        let [a, b] = std::thread::scope(|s| {
            let a = s.spawn(|| save_as("a"));
            let b = s.spawn(|| save_as("b"));
            [a.join().unwrap(), b.join().unwrap()]
        });
        let (winner, lost) = match (a, b) {
            (Ok(_), Err(lost)) => ("a", lost),
            (Err(lost), Ok(_)) => ("b", lost),
            both => panic!("round {round}: {both:?}"),
        };
        assert!(
            lost.busy() || matches!(lost, SaveError::Changed),
            "round {round}: {lost}"
        );
        let saved = Project::open(&folder).unwrap();
        assert_eq!(saved.maps()[&MapId(1)].name, winner);
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_path_that_fits_the_folder_but_not_its_file_leaves_no_folder() {
    let root = TestDir::new();
    let mut long = root.0.clone();
    while long.as_os_str().len() < 4090 {
        let room = 4090 - long.as_os_str().len() - 1;
        long.push("d".repeat(room.min(200)));
        if long.as_os_str().len() < 4090 {
            fs::create_dir(&long).unwrap();
        }
    }
    let create = || sample().create_new(&long).map(drop);
    let save_as = || sample().save_as(&long, Found::look(&long)?).map(drop);
    for save in [
        &create as &dyn Fn() -> Result<(), SaveError>,
        &create,
        &save_as,
    ] {
        let err = save().unwrap_err().to_string();
        assert!(err.contains("File name too long"), "{err}");
        assert_eq!(fs::read_dir(long.parent().unwrap()).unwrap().count(), 0);
    }
}

#[test]
fn an_earlier_project_with_broken_json_is_unreadable_and_kept() {
    for earlier in [
        include_bytes!("../fixtures/earlier-project.json").as_slice(),
        include_bytes!("../fixtures/project-v2.json").as_slice(),
    ] {
        let root = TestDir::new();
        let path = root.0.join("project.json");
        let damaged = &earlier[..earlier.len() / 2];
        fs::write(&path, damaged).unwrap();
        assert!(matches!(
            sample().save(&root.0),
            Err(SaveError::Unreadable(_))
        ));
        assert_eq!(fs::read(&path).unwrap(), damaged);
        let kept = recover(&sample(), &root.0).unwrap().expect("a sidecar");
        assert_eq!(fs::read(kept).unwrap(), damaged);
    }
}
