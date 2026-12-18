//! One finite public projection of the signed D2 Disjoint reference.
#![cfg(target_os = "linux")]

use bdrpg::dungeon::{Allocations, Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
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

const INITIAL_HEIGHT: u32 = 3_000;

#[derive(Clone, Copy, Debug)]
enum Map {
    A,
    B,
}

#[derive(Clone, Copy, Debug)]
enum Call {
    Open(Map),
    Height(u32),
    Start(NodeId),
    Face(NodeId, Side),
    Undo,
    Redo,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
    Opened,
    Changed,
    Unchanged,
    Moved,
}

#[derive(Clone, Copy)]
struct Frame {
    // The signed reference's map-local input ordinal, not a Rust revision.
    ordinal: usize,
    height: u32,
    start: NodeId,
    facing: Side,
    redo: bool,
}

impl Frame {
    fn new(ordinal: usize, height: u32, start: u64, facing: Side) -> Self {
        Self {
            ordinal,
            height,
            start: NodeId(start),
            facing,
            redo: false,
        }
    }

    fn with_redo(mut self) -> Self {
        self.redo = true;
        self
    }
}

fn seed(start: NodeId, other: NodeId, x: i32, wall: BoundaryId) -> MapRecords {
    MapRecords {
        floors: vec![(start, Cell::new(x, 0, 0)), (other, Cell::new(x + 2, 0, 0))],
        boundaries: vec![BoundaryRecord {
            floor: start,
            side: Side::North,
            boundary: Boundary {
                id: wall,
                kind: BoundaryKind::Wall,
            },
        }],
        transitions: vec![],
        start: Some(start),
        spatial: Some(SpatialRecords {
            allocations: Allocations {
                nodes: Some(other.0),
                boundaries: Some(wall.0),
                transitions: None,
            },
            dimensions: Dimensions {
                wall_height_mm: INITIAL_HEIGHT,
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

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        for attempt in 0.. {
            let path = std::env::temp_dir().join(format!(
                "editor-model-d2-disjoint-{}-{attempt}",
                std::process::id()
            ));
            match fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => panic!("creating disposable Disjoint fixture: {error}"),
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

fn apply(session: &mut Session, maps: [MapId; 2], row: usize, open: Map, call: Call) -> Outcome {
    use Outcome::*;
    let edit = match call {
        Call::Open(map) => {
            assert!(session.open_map(maps[map as usize]), "row {row}: Open");
            return Opened;
        }
        Call::Height(mm) => {
            // Map binding is a typed-call assumption, not a routing check.
            let map = session.map_id();
            assert_eq!(map, maps[open as usize], "row {row}: active Height input");
            session.set_wall_height(map, mm)
        }
        Call::Start(tile) => session.set_start(tile),
        Call::Face(tile, side) => session.set_start_facing(tile, side),
        Call::Undo => {
            assert!(session.undo(), "row {row}: Undo");
            return Moved;
        }
        Call::Redo => {
            assert!(session.redo(), "row {row}: Redo");
            return Moved;
        }
    };
    if edit.unwrap_or_else(|error| panic!("row {row}: {call:?}: {error:?}")) {
        Changed
    } else {
        Unchanged
    }
}

fn check(
    session: &Session,
    maps: [MapId; 2],
    seeds: &[MapRecords; 2],
    row: usize,
    open: Map,
    expected: [Frame; 2],
) {
    assert_eq!(
        session.map_id(),
        maps[open as usize],
        "row {row}: open map"
    );
    let actual = session.project().maps();
    assert_eq!(actual.len(), maps.len(), "row {row}: map roster");
    for (slot, frame) in expected.into_iter().enumerate() {
        let map = &actual[&maps[slot]];
        let mut records = seeds[slot].clone();
        records.start = Some(frame.start);
        records.spatial.as_mut().unwrap().dimensions.wall_height_mm = frame.height;
        assert_eq!(
            map.dungeon().records(),
            records,
            "row {row}, map {slot}: authored records"
        );
        assert_eq!(
            map.dungeon().start_facing(),
            Some(frame.facing),
            "row {row}, map {slot}: facing"
        );
        assert_eq!(
            (map.can_undo(), map.can_redo()),
            (frame.ordinal != 0, frame.redo),
            "row {row}, map {slot}: history availability"
        );
    }
}

#[test]
fn d2_disjoint_equal_height_preserves_both_public_futures() {
    use Call::*;
    use Map::{A, B};
    use Outcome::*;
    use Side::{East, North, South, West};

    let a0 = Frame::new(0, INITIAL_HEIGHT, 7, East);
    let a6 = Frame::new(6, INITIAL_HEIGHT, 9, North);
    let a7 = Frame::new(7, INITIAL_HEIGHT, 9, South);
    let b0 = Frame::new(0, INITIAL_HEIGHT, 16, West);
    let b2 = Frame::new(2, 3_375, 16, West);
    let b3 = Frame::new(3, 3_860, 16, West);
    let both_armed = [a6.with_redo(), b2.with_redo()];

    // Public projection of the signed reference, fixed before Rust readback.
    let tape = [
        (Open(B), Opened, B, [a0, b0]),
        (Height(3_375), Changed, B, [a0, b2]),
        (Height(3_860), Changed, B, [a0, b3]),
        (Undo, Moved, B, [a0, b2.with_redo()]),
        (Open(A), Opened, A, [a0, b2.with_redo()]),
        (Start(NodeId(9)), Changed, A, [a6, b2.with_redo()]),
        (Face(NodeId(9), South), Changed, A, [a7, b2.with_redo()]),
        (Undo, Moved, A, both_armed),
        (Height(INITIAL_HEIGHT), Unchanged, A, both_armed),
        (Redo, Moved, A, [a7, b2.with_redo()]),
        (Open(B), Opened, B, [a7, b2.with_redo()]),
        (Redo, Moved, B, [a7, b3]),
        (Open(A), Opened, A, [a7, b3]),
    ];

    let seeds = [
        seed(a0.start, NodeId(9), 0, BoundaryId(23)),
        seed(b0.start, NodeId(18), 4, BoundaryId(31)),
    ];
    let mut project = Project::default();
    let maps = std::array::from_fn(|slot| {
        let initial = [a0, b0][slot];
        let dungeon = Dungeon::from_records(&seeds[slot])
            .unwrap()
            .edited(&[Edit::SetStartFacing(initial.start, initial.facing)])
            .unwrap();
        project
            .add_map(["A", "B"][slot].into(), dungeon)
            .unwrap()
    });

    let scratch = Scratch::new();
    let directory = scratch.0.join("seed");
    project.create_new(&directory).unwrap();
    let mut session = Session::open(&directory, Some(maps[A as usize])).unwrap();

    check(&session, maps, &seeds, 0, A, [a0, b0]);
    let mut labels = [BTreeMap::from([(0, session.revision())]), BTreeMap::new()];
    for (index, (call, outcome, open, expected)) in tape.into_iter().enumerate() {
        let row = index + 1;
        assert_eq!(
            apply(&mut session, maps, row, open, call),
            outcome,
            "row {row}: {call:?}"
        );
        check(&session, maps, &seeds, row, open, expected);

        let slot = open as usize;
        let ordinal = expected[slot].ordinal;
        let actual = session.revision();
        let known = &mut labels[slot];
        if outcome == Changed {
            assert_eq!(ordinal, row, "row {row}: new symbolic revision");
            assert!(!known.contains_key(&ordinal), "row {row}: repeated symbol");
            assert!(
                !known.values().any(|&old| old == actual),
                "row {row}: reused map-local revision"
            );
            known.insert(ordinal, actual);
        } else if let Some(&bound) = known.get(&ordinal) {
            assert_eq!(actual, bound, "row {row}: retained revision");
        } else {
            assert!(outcome == Opened && ordinal == 0 && known.is_empty());
            known.insert(ordinal, actual);
        }
    }
}
