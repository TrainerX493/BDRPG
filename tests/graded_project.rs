#![cfg(target_os = "linux")]

mod common;

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::project::{canonical_records, MapId, Project};
use bdrpg::spatial::{Cell, Elevation};
use common::TestDir;
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Write},
};

const FIXED: &str = r#"{
  "format":"bendy-dungeon-project", "project_version":1, "last_map_id":30,
  "metadata":{"rating":1.234567890123456789012345678901e+9000},
  "maps":[{"id":7, "name":"Slope", "cardinal_version":3,
    "metadata":{"future":184467440737095516160000},
    "records":{
      "floors":[[8,{"x":0,"z":1,"level_tenths":-6}]],
      "boundaries":[], "transitions":[], "start":8,
      "spatial":{
        "allocations":{"nodes":9007199254740993,"boundaries":null,"transitions":null},
        "dimensions":{
          "cell_mm":2000,"wall_height_mm":3000,"wall_thickness_mm":200,
          "elevation_mm":251,"door_width_mm":1200,"door_height_mm":2200,
          "step_mm":250,"eye_mm":1650,"body_height_mm":1800,
          "body_width_mm":500,"tread_min_mm":150
        },
        "exterior_walls":false, "stair_runs":[],
        "layout":{
          "subdivisions":4, "last_surface_id":9, "last_anchor_id":4,
          "surfaces":[[3,{"min":[0,0],"max":[2,2],"level_tenths":15}]], "anchors":[]
        },
        "smooth_uphill":[8]
      }
    }
  }]
}"#;

fn input_directory(input: &str) -> TestDir {
    let parent = TestDir::new();
    let mut file = fs::File::create_new(parent.0.join("project.json")).unwrap();
    file.write_all(input.as_bytes()).unwrap();
    parent
}

fn open_input(input: &str) -> io::Result<Project> {
    let parent = input_directory(input);
    Project::open(&parent.0)
}

#[test]
fn a_whole_only_source_can_still_be_v3() {
    let input = FIXED
        .replace(r#""level_tenths":-6"#, r#""level_tenths":-10"#)
        .replace(r#""level_tenths":15"#, r#""level_tenths":20"#)
        .replace(r#""smooth_uphill":[8]"#, r#""smooth_uphill":[]"#);
    let parent = input_directory(&input);
    let (project, source_has_v3) = Project::open_with_source(&parent.0).unwrap();
    assert!(source_has_v3);
    assert!(!project.requires_v3());
    assert_eq!(
        project.maps()[&MapId(7)].dungeon().floors()[&NodeId(8)]
            .level
            .whole_level(),
        Some(-1)
    );

    let ordinary = parent.0.join("Ordinary");
    project.create_new(&ordinary).unwrap();
    let (reopened, source_has_v3) = Project::open_with_source(&ordinary).unwrap();
    assert!(!source_has_v3);
    assert_eq!(
        project.maps()[&MapId(7)].dungeon().records(),
        reopened.maps()[&MapId(7)].dungeon().records()
    );
}

#[test]
fn v3_rejects_ambiguous_or_invalid_heights_and_smooth_owners() {
    for (field, bad) in [
        (r#"{"x":0,"z":1,"level_tenths":-6}"#, "[0,1,-6]"),
        (
            r#"{"min":[0,0],"max":[2,2],"level_tenths":15}"#,
            "[[0,0],[2,2],15]",
        ),
        (r#""level_tenths":-6"#, r#""level":-6"#),
        (r#""level_tenths":-6"#, r#""level_tenths":-6,"level":-6"#),
        (
            r#""level_tenths":-6"#,
            r#""level_tenths":-6,"level_tenths":1"#,
        ),
        (r#""level_tenths":-6"#, r#""level_tenths":-0.6"#),
        (r#""level_tenths":-6"#, r#""level_tenths":"-6""#),
        (r#""level_tenths":-6"#, r#""level_tenths":-6e0"#),
        (r#""level_tenths":-6"#, r#""level_tenths":-327681"#),
        (r#""level_tenths":15"#, r#""level_tenths":327671"#),
        (r#""smooth_uphill":[8]"#, r#""smooth_uphill":[8,8]"#),
        (r#""smooth_uphill":[8]"#, r#""smooth_uphill":[9]"#),
        (",\n        \"smooth_uphill\":[8]", ""),
    ] {
        let input = FIXED.replacen(field, bad, 1);
        assert_ne!(input, FIXED);
        assert!(
            open_input(&input).is_err(),
            "accepted {field} changed to {bad}"
        );
    }
}

#[test]
fn v3_requires_an_explicit_smooth_uphill_field() {
    let mut records = serde_json::to_value(canonical_records(&graded())).unwrap();
    let spatial = records["spatial"].take();
    records["spatial"] = json!([
        spatial["allocations"],
        spatial["dimensions"],
        spatial["exterior_walls"],
        spatial["stair_runs"],
        spatial["layout"],
        spatial["smooth_uphill"]
    ]);
    let input = json!({
        "format":"bendy-dungeon-project", "project_version":1, "last_map_id":1,
        "maps":[{"id":1, "name":"Slope", "cardinal_version":3, "records":records}]
    });
    assert!(open_input(&input.to_string()).is_err());
}

#[test]
fn a_fixed_graded_project_keeps_signed_tenths_metadata_and_retired_ids() {
    let project = open_input(FIXED).unwrap();
    let map = project.maps()[&MapId(7)].dungeon();
    assert_eq!(map.floors()[&NodeId(8)].level.tenths(), -6);
    assert!(map.smooth_uphill(NodeId(8)));
    let spatial = map.records().spatial.unwrap();
    assert_eq!(spatial.layout.surfaces[0].1.level.tenths(), 15);
    assert_eq!(spatial.allocations.nodes, Some(9_007_199_254_740_993));
    assert_eq!(spatial.layout.last_surface_id, 9);
    assert_eq!(spatial.layout.last_anchor_id, 4);

    let parent = TestDir::new();
    let path = parent.0.join("Garden");
    project.create_new(&path).unwrap();
    let bytes = fs::read_to_string(path.join("project.json")).unwrap();
    assert!(bytes.contains(r#"{"rating":1.234567890123456789012345678901e+9000}"#));
    assert!(bytes.contains(r#"{"future":184467440737095516160000}"#));
    let mut reopened = Project::open(&path).unwrap();
    assert_eq!(
        reopened.maps()[&MapId(7)].dungeon().records(),
        map.records()
    );
    let copy = parent.0.join("Second");
    reopened.create_new(&copy).unwrap();
    assert_eq!(
        fs::read_to_string(copy.join("project.json")).unwrap(),
        bytes
    );
    assert_eq!(
        reopened
            .add_map("Below".into(), Dungeon::default())
            .unwrap(),
        MapId(31)
    );
}

fn graded() -> Dungeon {
    let mut cell = Cell::new(1, 0, 0);
    cell.level = Elevation::from_tenths(6).unwrap();
    Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(8), Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(11), cell),
            Edit::SetSmoothUphill(NodeId(8), true),
            Edit::SetStart(Some(NodeId(8))),
        ])
        .unwrap()
}

#[test]
fn a_new_project_uses_tenths_only_for_maps_that_need_them() {
    let parent = TestDir::new();
    let path = parent.0.join("Garden");
    let mut project = Project::default();
    let plain = Dungeon::default()
        .edited(&[Edit::Paint(NodeId(1), Cell::new(0, 0, -2))])
        .unwrap();
    let a = project.add_map("Entrance".into(), plain).unwrap();
    assert!(!project.requires_v3());
    let b = project.add_map("Slope".into(), graded()).unwrap();
    assert!(project.requires_v3());
    project.create_new(&path).unwrap();

    let bytes = fs::read(path.join("project.json")).unwrap();
    let file: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(file["project_version"], 1);
    let maps = &file["maps"];
    assert_eq!(maps[0]["cardinal_version"], 2);
    assert_eq!(
        maps[0]["records"]["floors"][0][1],
        json!({"x":0, "z":0, "level":-2})
    );
    assert_eq!(maps[1]["cardinal_version"], 3);
    assert_eq!(
        maps[1]["records"]["floors"][1],
        json!([11, {"x":1, "z":0, "level_tenths":6}])
    );
    assert_eq!(maps[1]["records"]["spatial"]["smooth_uphill"], json!([8]));

    let reopened = Project::open(&path).unwrap();
    for (index, id) in [a, b].into_iter().enumerate() {
        let expected = project.maps()[&id].dungeon();
        assert_eq!(reopened.maps()[&id].dungeon().records(), expected.records());
        assert_eq!(
            serde_json::to_value(canonical_records(expected)).unwrap(),
            maps[index]["records"]
        );
    }
    let plain = project.maps()[&a].dungeon();
    assert_eq!(
        serde_json::to_vec(&canonical_records(plain)).unwrap(),
        serde_json::to_vec(&plain.records()).unwrap()
    );
}

#[test]
fn a_dormant_smooth_override_alone_selects_v3_through_undo_redo_and_reopen() {
    let mut project = Project::default();
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), Cell::new(0, 0, i16::MIN)),
            Edit::Paint(NodeId(2), Cell::new(8, 3, i16::MAX)),
        ])
        .unwrap();
    let id = project.add_map("Courtyard".into(), map).unwrap();
    project
        .edit_map(id, &[Edit::SetSmoothUphill(NodeId(1), true)])
        .unwrap();
    assert!(project.requires_v3());
    assert!(project.undo_map(id));
    assert!(!project.requires_v3());
    assert!(project.redo_map(id));
    assert!(project.requires_v3());

    let parent = TestDir::new();
    let path = parent.0.join("Garden");
    project.create_new(&path).unwrap();
    assert!(project.maps()[&id].can_undo());
    let reopened = Project::open(&path).unwrap();
    let map = reopened.maps()[&id].dungeon();
    assert!(map.smooth_uphill(NodeId(1)));
    assert_eq!(map.floors()[&NodeId(1)].level.tenths(), -327680);
    assert_eq!(map.floors()[&NodeId(2)].level.tenths(), 327670);
}

#[test]
fn one_fractional_custom_surface_keeps_v3_even_with_no_smooth_tiles() {
    let input = FIXED
        .replace(r#""level_tenths":-6"#, r#""level_tenths":-10"#)
        .replace(r#""smooth_uphill":[8]"#, r#""smooth_uphill":[]"#);
    let project = open_input(&input).unwrap();
    assert!(project.requires_v3());
    let map = project.maps()[&MapId(7)].dungeon();
    let records = serde_json::to_value(canonical_records(map)).unwrap();
    assert_eq!(records["spatial"]["smooth_uphill"], json!([]));
    assert_eq!(
        records["spatial"]["layout"]["surfaces"][0][1]["level_tenths"],
        15
    );
}
