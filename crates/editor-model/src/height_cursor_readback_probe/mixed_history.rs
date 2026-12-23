//! A bounded typed-session comparison, not an input or authorization model.

use super::{observe, seed, MapReadback, Readback, Session};
use bdrpg::dungeon::{Edit, EditError, NodeId};
use bdrpg::project::{MapEditError, MapId, Project};
use bdrpg::records::{MapRecords, StartRecord};
use bdrpg::spatial::{Cell, Side};
use std::collections::BTreeMap;

const INITIAL_HEIGHT: u32 = 3000;
const REPLACEMENT_HEIGHT: u32 = 3375;
const FUTURE_HEIGHTS: [u32; 2] = [3550, 3860];
const OUT_OF_RANGE_HEIGHT: u32 = 100_001;

#[derive(Clone, Copy)]
struct Fixture {
    start: NodeId,
    alternate: NodeId,
    facing: Side,
    wall: u64,
    x: i32,
}

const FIXTURES: [Fixture; 2] = [
    Fixture {
        start: NodeId(7),
        alternate: NodeId(9),
        facing: Side::East,
        wall: 23,
        x: 0,
    },
    Fixture {
        start: NodeId(16),
        alternate: NodeId(18),
        facing: Side::West,
        wall: 31,
        x: 4,
    },
];

#[derive(Clone, Copy, Debug)]
enum Step {
    Open(usize),
    Start(NodeId),
    Facing(NodeId, Side),
    Height(u32),
    Undo,
    Redo,
}

#[derive(Debug, Eq, PartialEq)]
enum Refusal {
    InvalidHeight,
    NotStart(NodeId),
    Other(MapEditError),
}

fn run_step(session: &mut Session, ids: [MapId; 2], step: Step) -> Result<bool, Refusal> {
    match step {
        Step::Open(slot) => return Ok(session.open_map(ids[slot])),
        Step::Undo => return Ok(session.undo()),
        Step::Redo => return Ok(session.redo()),
        Step::Start(id) => session.set_start(id),
        Step::Facing(id, side) => session.set_start_facing(id, side),
        Step::Height(mm) => session.set_wall_height(session.map_id(), mm),
    }
    .map_err(|error| match error {
        MapEditError::Edit(EditError::InvalidDimensions(_)) => Refusal::InvalidHeight,
        MapEditError::Edit(EditError::NotStart(id)) => Refusal::NotStart(id),
        other => Refusal::Other(other),
    })
}

#[derive(Clone, Copy, PartialEq)]
struct Authored {
    height: u32,
    start: NodeId,
    facing: Side,
}

#[derive(Clone, Copy)]
struct Frame {
    // 0 is this map's seed; a later frame is named by the row that made it.
    token: usize,
    data: Authored,
}

struct Tape {
    frames: Vec<Frame>,
    cursor: usize,
}

impl Tape {
    fn new(fixture: Fixture) -> Self {
        Self {
            frames: vec![Frame {
                token: 0,
                data: Authored {
                    height: INITIAL_HEIGHT,
                    start: fixture.start,
                    facing: fixture.facing,
                },
            }],
            cursor: 0,
        }
    }

    fn current(&self) -> Frame {
        self.frames[self.cursor]
    }

    fn availability(&self) -> (bool, bool) {
        (self.cursor > 0, self.cursor + 1 < self.frames.len())
    }
}

struct Reference {
    active: usize,
    maps: [Tape; 2],
}

impl Reference {
    // One ordered tape per map, with no Rust history/validation internals.
    // The bounded alphabet admits four fixed heights and the too-tall
    // refusal; the episodes do not exercise cap eviction.
    fn step(&mut self, step: Step, row: usize) -> Result<bool, Refusal> {
        let tape = &mut self.maps[self.active];
        let before = tape.current().data;
        let mut after = before;
        match step {
            Step::Open(slot) => {
                self.active = slot;
                return Ok(true);
            }
            Step::Undo => {
                let Some(previous) = tape.cursor.checked_sub(1) else {
                    return Ok(false);
                };
                tape.cursor = previous;
                return Ok(true);
            }
            Step::Redo => {
                if tape.cursor + 1 == tape.frames.len() {
                    return Ok(false);
                }
                tape.cursor += 1;
                return Ok(true);
            }
            Step::Height(OUT_OF_RANGE_HEIGHT) => return Err(Refusal::InvalidHeight),
            Step::Height(mm) => {
                assert!(
                    mm == INITIAL_HEIGHT
                        || mm == REPLACEMENT_HEIGHT
                        || FUTURE_HEIGHTS.contains(&mm)
                );
                after.height = mm;
            }
            Step::Start(id) => {
                assert!(
                    [FIXTURES[self.active].start, FIXTURES[self.active].alternate].contains(&id)
                );
                if id != before.start {
                    after.start = id;
                    after.facing = Side::North;
                }
            }
            Step::Facing(id, side) => {
                if id != before.start {
                    return Err(Refusal::NotStart(id));
                }
                after.facing = side;
            }
        }
        if before == after {
            return Ok(false);
        }
        tape.cursor += 1;
        tape.frames.truncate(tape.cursor);
        tape.frames.push(Frame {
            token: row,
            data: after,
        });
        Ok(true)
    }

    fn readback(&self, ids: [MapId; 2], seeds: &[MapRecords; 2], revision: u64) -> Readback {
        Readback {
            open: ids[self.active],
            revision,
            active_availability: self.maps[self.active].availability(),
            maps: std::array::from_fn(|slot| {
                let tape = &self.maps[slot];
                let data = tape.current().data;
                let mut records = seeds[slot].clone();
                records.start = Some(StartRecord {
                    floor: data.start,
                    facing: data.facing,
                });
                records.dimensions.wall_height_mm = data.height;
                MapReadback {
                    records,
                    facing: Some(data.facing),
                    availability: tape.availability(),
                }
            }),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Future {
    Height,
    Facing,
}

impl Future {
    fn opposite(self) -> Self {
        match self {
            Self::Height => Self::Facing,
            Self::Facing => Self::Height,
        }
    }

    fn arm(self, slot: usize, start: NodeId) -> Step {
        match self {
            Self::Height => Step::Height(FUTURE_HEIGHTS[slot]),
            Self::Facing => Step::Facing(start, Side::South),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Interpose {
    Change,
    Equal,
    Refuse,
}

#[derive(Clone, Copy, Debug)]
struct Case {
    active: usize,
    future: Future,
    interpose: Interpose,
    peer_first: bool,
}

impl Case {
    fn intervention(self) -> (Step, Result<bool, Refusal>) {
        let f = FIXTURES[self.active];
        let (change, equal, refused, reason) = match self.future {
            Future::Facing => (
                Step::Height(REPLACEMENT_HEIGHT),
                Step::Height(INITIAL_HEIGHT),
                Step::Height(OUT_OF_RANGE_HEIGHT),
                Refusal::InvalidHeight,
            ),
            Future::Height => (
                Step::Facing(f.alternate, Side::East),
                Step::Facing(f.alternate, Side::North),
                Step::Facing(f.start, Side::East),
                Refusal::NotStart(f.start),
            ),
        };
        match self.interpose {
            Interpose::Change => (change, Ok(true)),
            Interpose::Equal => (equal, Ok(false)),
            Interpose::Refuse => (refused, Err(reason)),
        }
    }
}

fn compare_episode(case: Case) {
    let maps = FIXTURES.map(|f| {
        seed(f.start.0, f.wall, f.x, f.facing)
            .edited(&[Edit::Paint(f.alternate, Cell::new(f.x + 2, 0, 0))])
            .unwrap()
    });
    let seeds = maps.each_ref().map(|dungeon| dungeon.records());
    let [a, b] = maps;
    let mut project = Project::default();
    let ids = [
        project.add_map("A".into(), a).unwrap(),
        project.add_map("B".into(), b).unwrap(),
    ];
    let mut session = Session::in_memory(project, ids[case.active]);
    let mut reference = Reference {
        active: case.active,
        maps: FIXTURES.map(Tape::new),
    };

    let mut labels = [BTreeMap::new(), BTreeMap::new()];
    let mut check = |row: usize, step, reference: &Reference, session: &Session| {
        let actual = observe(session, ids);
        let tape = &reference.maps[reference.active];
        let token = tape.current().token;
        let observed = &mut labels[reference.active];
        let revision = match observed.get(&token) {
            Some(&label) => label,
            None => {
                // Only an initially unseen seed or the expected fresh frame
                // can introduce a label. Remember labels of abandoned frames.
                assert!(
                    token == 0 || token == row,
                    "{case:?} row {row}: missed token {token}"
                );
                assert!(
                    !observed.values().any(|&old| old == actual.revision),
                    "{case:?} row {row}: reused revision {}",
                    actual.revision
                );
                observed.insert(token, actual.revision);
                actual.revision
            }
        };
        assert_eq!(
            actual,
            reference.readback(ids, &seeds, revision),
            "{case:?} row {row}: {step:?}"
        );
    };
    check(0, None, &reference, &session);

    let target = case.active;
    let peer = 1 - target;
    let current = FIXTURES[target].alternate;
    let (interposed, intended) = case.intervention();
    let arm_then_interpose = [
        Step::Open(peer),
        case.future.opposite().arm(peer, FIXTURES[peer].start),
        Step::Undo,
        Step::Open(target),
        Step::Start(current),
        case.future.arm(target, current),
        Step::Undo,
        interposed,
    ];
    let visit = if case.peer_first {
        [peer, target]
    } else {
        [target, peer]
    };
    use Step::{Open, Redo, Undo};
    // At Target, the second Undo revisits the original Start. At Peer it
    // checks exhausted Undo. Both visits finish at exhausted Redo.
    let replay = visit
        .into_iter()
        .flat_map(|slot| [Open(slot), Redo, Undo, Undo, Redo, Redo, Redo]);

    let intervention_row = arm_then_interpose.len();
    for (i, step) in arm_then_interpose.into_iter().chain(replay).enumerate() {
        let row = i + 1;
        if row == intervention_row {
            assert_eq!(
                reference.maps[target].availability(),
                (true, true),
                "{case:?}: armed target"
            );
            assert_eq!(
                reference.maps[peer].availability(),
                (false, true),
                "{case:?}: armed peer"
            );
        }
        let expected = reference.step(step, row);
        if row == intervention_row {
            assert_eq!(expected, intended, "{case:?}: intended intervention");
        }
        let actual = run_step(&mut session, ids, step);
        assert_eq!(actual, expected, "{case:?} row {row}: {step:?}");
        check(row, Some(step), &reference, &session);
    }
}

#[test]
fn mixed_history_matches_reference_across_two_maps() {
    // 2 active maps × 2 armed target edit kinds × 3 intervention outcomes
    // × 2 revisit orders. Refusals are compared as typed results and
    // authored/history readbacks, not as a claim about editor diagnostics.
    for active in [0, 1] {
        for future in [Future::Height, Future::Facing] {
            for interpose in [Interpose::Change, Interpose::Equal, Interpose::Refuse] {
                for peer_first in [false, true] {
                    compare_episode(Case {
                        active,
                        future,
                        interpose,
                        peer_first,
                    });
                }
            }
        }
    }
}
