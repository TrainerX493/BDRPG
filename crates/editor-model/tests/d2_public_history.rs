//! One public readback of the independently specified, signed D2 reference.
#![cfg(target_os = "linux")]

use bdrpg::dungeon::{Allocations, Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::layout::LayoutRecords;
use bdrpg::metrics::Dimensions;
use bdrpg::project::{MapEditError, MapId, Project};
use bdrpg::records::{BoundaryRecord, MapRecords, StartRecord};
use bdrpg::spatial::{Cell, Side};
use editor_model::Session;
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;

const SHARED: NodeId = NodeId(18);

#[derive(Clone, Copy, Debug)]
enum Map {
    A,
    B,
}

#[derive(Clone, Copy, Debug)]
enum Call {
    Open(Map),
    Start,
    Face(Side),
    Undo,
    Redo,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
    Opened,
    MissingMap,
    Changed,
    Unchanged,
    Moved,
    Exhausted,
}

// An input ordinal within the frame's map, never a Rust revision number.
#[derive(Clone, Copy)]
struct Frame {
    ordinal: usize,
    start: NodeId,
    facing: Side,
}

fn frame(ordinal: usize, start: NodeId, facing: Side) -> Frame {
    Frame {
        ordinal,
        start,
        facing,
    }
}

type View = [(Frame, bool); 2]; // Per map: current frame, Redo available.

fn authored_seed(start: NodeId, x: i32, wall: BoundaryId) -> MapRecords {
    MapRecords {
        floors: vec![
            (start, Cell::new(x, 0, 0)),
            (SHARED, Cell::new(x + 2, 0, 0)),
        ],
        boundaries: vec![BoundaryRecord {
            floor: start,
            side: Side::North,
            boundary: Boundary {
                id: wall,
                kind: BoundaryKind::Wall,
            },
        }],
        transitions: vec![],
        start: Some(StartRecord {
            floor: start,
            facing: Side::North,
        }),
        allocations: Allocations {
            nodes: Some(SHARED.0),
            boundaries: Some(wall.0),
            transitions: None,
        },
        dimensions: Dimensions {
            wall_height_mm: 3_000,
            door_height_mm: 2_200,
            ..Dimensions::default()
        },
        exterior_walls: false,
        layout: LayoutRecords {
            subdivisions: 4,
            last_surface_id: 0,
            last_anchor_id: 0,
            surfaces: vec![],
            anchors: vec![],
        },
        finishes: vec![],
        smooth_uphill: vec![],
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        for attempt in 0.. {
            let path = std::env::temp_dir()
                .join(format!("editor-model-d2-{}-{attempt}", std::process::id()));
            match fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Self(path),
                Err(err) if err.kind() == ErrorKind::AlreadyExists => {}
                Err(err) => panic!("creating disposable D2 fixture: {err}"),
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

// Only the named Open receives a map. The expected target is never supplied
// to the subsequent typed operations.
fn apply(session: &mut Session, maps: [MapId; 2], call: Call) -> Result<Outcome, MapEditError> {
    use Outcome::*;
    Ok(match call {
        Call::Open(map) if session.open_map(maps[map as usize]) => Opened,
        Call::Open(_) => MissingMap,
        Call::Start => {
            if session.set_start(SHARED)? {
                Changed
            } else {
                Unchanged
            }
        }
        Call::Face(side) => {
            if session.set_start_facing(SHARED, side)? {
                Changed
            } else {
                Unchanged
            }
        }
        Call::Undo if session.undo() => Moved,
        Call::Redo if session.redo() => Moved,
        Call::Undo | Call::Redo => Exhausted,
    })
}

fn check_maps(
    session: &Session,
    maps: [MapId; 2],
    seeds: &[MapRecords; 2],
    row: usize,
    open: Map,
    expected: View,
) {
    assert_eq!(
        session.map_id(),
        maps[open as usize],
        "row {row}: active map"
    );
    let actual = session.project().maps();
    assert_eq!(actual.len(), maps.len(), "row {row}: map count");
    for (slot, (frame, redo)) in expected.into_iter().enumerate() {
        let map = &actual[&maps[slot]];
        let mut records = seeds[slot].clone();
        records.start = Some(StartRecord {
            floor: frame.start,
            facing: frame.facing,
        });
        assert_eq!(
            map.dungeon().records(),
            records,
            "row {row}, map {slot}: records"
        );
        assert_eq!(
            map.dungeon().start_facing(),
            Some(frame.facing),
            "row {row}, map {slot}: facing"
        );
        assert_eq!(
            (map.can_undo(), map.can_redo()),
            (frame.ordinal != 0, redo),
            "row {row}, map {slot}: history availability"
        );
    }
    let (frame, redo) = expected[open as usize];
    assert_eq!(
        (session.can_undo(), session.can_redo()),
        (frame.ordinal != 0, redo),
        "row {row}: active history availability"
    );
}

#[test]
fn d2_shared18_public_rows_match_reference() {
    use Call::*;
    use Map::{A, B};
    use Outcome::*;
    use Side::{East, North, South, West};

    let a0 = frame(0, NodeId(7), East);
    let a5 = frame(5, SHARED, North);
    let a6 = frame(6, SHARED, South);
    let a8 = frame(8, SHARED, West);
    let b0 = frame(0, NodeId(16), West);
    let b1 = frame(1, SHARED, North);
    let b2 = frame(2, SHARED, South);
    // Frozen public projection of the reference's chronological rows, derived
    // before observation. See docs/reviews/I161-D2-PUBLIC-HISTORY.md.
    let tape = [
        (Start, Changed, B, [(a0, false), (b1, false)]),
        (Face(South), Changed, B, [(a0, false), (b2, false)]),
        (Undo, Moved, B, [(a0, false), (b1, true)]),
        (Open(A), Opened, A, [(a0, false), (b1, true)]),
        (Start, Changed, A, [(a5, false), (b1, true)]),
        (Face(South), Changed, A, [(a6, false), (b1, true)]),
        (Undo, Moved, A, [(a5, true), (b1, true)]),
        (Face(West), Changed, A, [(a8, false), (b1, true)]),
        (Redo, Exhausted, A, [(a8, false), (b1, true)]),
        (Open(B), Opened, B, [(a8, false), (b1, true)]),
        (Redo, Moved, B, [(a8, false), (b2, false)]),
        (Open(A), Opened, A, [(a8, false), (b2, false)]),
        (Undo, Moved, A, [(a5, true), (b2, false)]),
        (Redo, Moved, A, [(a8, false), (b2, false)]),
    ];

    let seeds = [
        authored_seed(a0.start, 0, BoundaryId(23)),
        authored_seed(b0.start, 4, BoundaryId(31)),
    ];
    let mut project = Project::default();
    let maps = std::array::from_fn(|slot| {
        let initial = [a0, b0][slot];
        let dungeon = Dungeon::from_records(&seeds[slot])
            .unwrap()
            .edited(&[Edit::SetStartFacing(initial.start, initial.facing)])
            .unwrap();
        let name = ["A", "B"][slot];
        project.add_map(name.into(), dungeon).unwrap()
    });
    let scratch = Scratch::new();
    let directory = scratch.0.join("seed");
    project.create_new(&directory).unwrap();
    let mut session = Session::open(&directory, Some(maps[B as usize])).unwrap();

    check_maps(&session, maps, &seeds, 0, B, [(a0, false), (b0, false)]);
    let mut labels = [BTreeMap::new(), BTreeMap::from([(0, session.revision())])];
    for (index, (call, result, open, expected)) in tape.into_iter().enumerate() {
        let row = index + 1;
        assert_eq!(
            apply(&mut session, maps, call),
            Ok(result),
            "row {row}: {call:?}"
        );
        check_maps(&session, maps, &seeds, row, open, expected);
        let slot = open as usize;
        let ordinal = expected[slot].0.ordinal;
        let actual = session.revision();
        let known = &mut labels[slot];
        if result == Changed {
            assert_eq!(ordinal, row, "row {row}: new symbolic revision");
            assert!(!known.contains_key(&ordinal), "row {row}: repeated symbol");
            // Keep labels of abandoned frames, so a branch cannot reuse one.
            assert!(
                !known.values().any(|&old| old == actual),
                "row {row}: reused revision"
            );
            known.insert(ordinal, actual);
        } else if let Some(&bound) = known.get(&ordinal) {
            assert_eq!(actual, bound, "row {row}: active revision restored");
        } else {
            assert!(result == Opened && ordinal == 0 && known.is_empty());
            known.insert(ordinal, actual);
        }
    }
}
