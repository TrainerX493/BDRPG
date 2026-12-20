//! Finite typed Wall Height evidence for the U2 saved-baseline distinction.
#![cfg(target_os = "linux")]

use bdrpg::dungeon::{Allocations, Boundary, BoundaryId, BoundaryKind, Dungeon, NodeId};
use bdrpg::layout::LayoutRecords;
use bdrpg::metrics::Dimensions;
use bdrpg::project::{MapId, Project};
use bdrpg::records::{BoundaryRecord, MapRecords, SpatialRecords};
use bdrpg::spatial::{Cell, Side};
use editor_model::Session;
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;

const NAMES: [&str; 2] = ["A", "B"];
const A_SAVED: u32 = 3_000;
const A_RAISED: u32 = 3_400;
const B_SAVED: u32 = 3_200;
const B_RAISED: u32 = 3_650;

#[derive(Clone, Copy, Debug)]
enum Map {
    A,
    B,
}

#[derive(Clone, Copy, Debug)]
enum Step {
    Open(Map),
    SetHeight(Map, u32),
    Undo,
    Redo,
}

#[derive(Clone, Copy)]
struct Frame {
    ordinal: usize,
    raised: bool,
    redo: bool,
}

fn frame(ordinal: usize, raised: bool, redo: bool) -> Frame {
    Frame {
        ordinal,
        raised,
        redo,
    }
}

type Snapshot = (Map, [Frame; 2], bool);

fn seed(node: NodeId, x: i32, wall: BoundaryId, height: u32) -> MapRecords {
    MapRecords {
        floors: vec![(node, Cell::new(x, 0, 0))],
        boundaries: vec![BoundaryRecord {
            floor: node,
            side: Side::North,
            boundary: Boundary {
                id: wall,
                kind: BoundaryKind::Wall,
            },
        }],
        transitions: vec![],
        start: Some(node),
        spatial: Some(SpatialRecords {
            allocations: Allocations {
                nodes: Some(node.0),
                boundaries: Some(wall.0),
                transitions: None,
            },
            dimensions: Dimensions {
                wall_height_mm: height,
                door_height_mm: 2_200,
                ..Dimensions::default()
            },
            exterior_walls: false,
            stair_runs: vec![],
            layout: LayoutRecords {
                subdivisions: 4,
                last_surface_id: 0,
                last_anchor_id: 0,
                surfaces: vec![],
                anchors: vec![],
            },
            smooth_uphill: vec![],
        }),
    }
}

fn expected_dungeon(mut records: MapRecords, height: u32) -> Dungeon {
    // Derive the expected authored state from the fixture, not from Session.
    records.spatial.as_mut().unwrap().dimensions.wall_height_mm = height;
    let dungeon = Dungeon::from_records(&records).unwrap();
    assert_eq!(dungeon.records(), records);
    dungeon
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        for attempt in 0.. {
            let path = std::env::temp_dir().join(format!(
                "editor-model-wall-height-baseline-{}-{attempt}",
                std::process::id()
            ));
            match fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => panic!("creating disposable wall-height fixture: {error}"),
            }
        }
        unreachable!()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn check(
    session: &Session,
    ids: [MapId; 2],
    dungeons: &[[Dungeon; 2]; 2],
    row: usize,
    (open, current, unsaved): Snapshot,
) {
    assert_eq!(session.map_id(), ids[open as usize], "row {row}: open map");
    assert_eq!(session.unsaved(), unsaved, "row {row}: project Unsaved");
    let maps = session.project().maps();
    assert_eq!(maps.len(), ids.len(), "row {row}: map roster");
    for (slot, frame) in current.into_iter().enumerate() {
        let name = NAMES[slot];
        let map = &maps[&ids[slot]];
        assert_eq!(map.name.as_str(), name, "row {row}, map {name}: name");
        assert_eq!(
            map.dungeon(),
            &dungeons[slot][frame.raised as usize],
            "row {row}, map {name}: full dungeon"
        );
        assert_eq!(
            (map.can_undo(), map.can_redo()),
            (frame.ordinal != 0, frame.redo),
            "row {row}, map {name}: Undo/Redo availability"
        );
    }
}

#[test]
fn changed_wall_height_can_restore_saved_without_clearing_a_dirty_peer() {
    use Map::{A, B};
    use Step::{Open, Redo, SetHeight, Undo};

    let a0 = frame(0, false, false);
    let a1 = frame(1, true, false);
    let a2 = frame(2, false, false);
    let a8 = frame(8, true, false);
    let a9 = frame(9, false, false);
    let b0 = frame(0, false, false);
    let b6 = frame(6, true, false);
    // Fixed public projection derived before observation; see the evidence note.
    let tape = [
        (SetHeight(A, A_RAISED), (A, [a1, b0], true)),
        (SetHeight(A, A_SAVED), (A, [a2, b0], false)),
        (Undo, (A, [frame(1, true, true), b0], true)),
        (Redo, (A, [a2, b0], false)),
        (Open(B), (B, [a2, b0], false)),
        (SetHeight(B, B_RAISED), (B, [a2, b6], true)),
        (Open(A), (A, [a2, b6], true)),
        (SetHeight(A, A_RAISED), (A, [a8, b6], true)),
        (SetHeight(A, A_SAVED), (A, [a9, b6], true)),
        (Open(B), (B, [a9, b6], true)),
        (Undo, (B, [a9, frame(0, false, true)], false)),
        (Redo, (B, [a9, b6], true)),
    ];

    let a = seed(NodeId(7), 0, BoundaryId(23), A_SAVED);
    let b = seed(NodeId(16), 4, BoundaryId(31), B_SAVED);
    let dungeons = [
        [
            expected_dungeon(a.clone(), A_SAVED),
            expected_dungeon(a, A_RAISED),
        ],
        [
            expected_dungeon(b.clone(), B_SAVED),
            expected_dungeon(b, B_RAISED),
        ],
    ];
    let mut project = Project::default();
    let ids = std::array::from_fn(|slot| {
        project
            .add_map(NAMES[slot].into(), dungeons[slot][0].clone())
            .unwrap()
    });
    let scratch = Scratch::new();
    let directory = scratch.0.join("seed");
    project.create_new(&directory).unwrap();
    let mut session = Session::open(&directory, Some(ids[A as usize])).unwrap();

    check(&session, ids, &dungeons, 0, (A, [a0, b0], false));
    let mut revisions = [BTreeMap::from([(0, session.revision())]), BTreeMap::new()];
    for (index, (step, snapshot)) in tape.into_iter().enumerate() {
        let row = index + 1;
        match step {
            Open(map) => assert!(session.open_map(ids[map as usize]), "row {row}: Open"),
            SetHeight(map, mm) => {
                let target = ids[map as usize];
                assert_eq!(session.map_id(), target, "row {row}: active typed target");
                assert_eq!(
                    session.set_wall_height(target, mm),
                    Ok(true),
                    "row {row}: typed Changed"
                );
            }
            Undo => assert!(session.undo(), "row {row}: Undo"),
            Redo => assert!(session.redo(), "row {row}: Redo"),
        }
        check(&session, ids, &dungeons, row, snapshot);
        let slot = snapshot.0 as usize;
        let ordinal = snapshot.1[slot].ordinal;
        let actual = session.revision();
        let known = &mut revisions[slot];
        if matches!(step, SetHeight(..)) {
            assert_eq!(ordinal, row, "row {row}: model revision symbol");
            assert!(!known.contains_key(&ordinal), "row {row}: repeated symbol");
            assert!(
                !known.values().any(|&label| label == actual),
                "row {row}: reused map-qualified revision"
            );
            known.insert(ordinal, actual);
        } else if let Some(&bound) = known.get(&ordinal) {
            assert_eq!(actual, bound, "row {row}: active revision restored");
        } else {
            assert!(matches!(step, Open(_)) && ordinal == 0 && known.is_empty());
            known.insert(ordinal, actual);
        }
    }
}
