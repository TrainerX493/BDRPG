//! Ordinary Floor commits and history moves across two in-memory map allocators.

use crate::Session;
use bdrpg::dungeon::{Dungeon, NodeId};
use bdrpg::project::Project;
use bdrpg::spatial::Cell;
use std::path::PathBuf;

const A: usize = 0;
const B: usize = 1;

#[derive(Clone, Copy, Debug)]
enum Step {
    Open(usize),
    Floor(i32),
    Undo,
    Redo,
}

type Floors = &'static [(u64, i32)];
const FRAMES: [&[Floors]; 2] = [
    &[&[], &[(1, 0)], &[(1, 0), (2, 2)], &[(1, 0), (3, 4)]],
    &[&[], &[(1, 8)], &[(1, 8), (2, 10)]],
];

// An exact frame can be revisited with a higher next ID.
#[derive(Clone, Copy)]
struct At {
    frame: usize,
    next_id: u64,
    redo: bool,
}

impl At {
    const fn new(frame: usize, next_id: u64, redo: bool) -> Self {
        Self {
            frame,
            next_id,
            redo,
        }
    }

    fn availability(self) -> (bool, bool) {
        (self.frame != 0, self.redo)
    }
}

const EMPTY: At = At::new(0, 1, false);
const FIRST: At = At::new(1, 2, false);
const SECOND: At = At::new(2, 3, false);
const PEER_UNDONE: At = At::new(0, 2, true);
const BEFORE_OLD_FUTURE: At = At::new(1, 3, true);
const BRANCH: At = At::new(3, 4, false);
const BEFORE_NEW_FUTURE: At = At::new(1, 4, true);

#[test]
fn floor_ids_stay_reserved_per_map_across_a_branch() {
    use Step::*;

    let mut project = Project::default();
    let ids = ["A", "B"].map(|name| project.add_map(name.into(), Dungeon::default()).unwrap());
    let mut session = Session::new(project, PathBuf::new(), Some(ids[A]), false, None).unwrap();
    let mut revisions = [[None; 4]; 2];
    revisions[A][0] = Some(session.revision());

    let check = |session: &Session,
                 row: usize,
                 active: usize,
                 expected: [At; 2],
                 revisions: &[[Option<u64>; 4]; 2]| {
        assert_eq!(session.map_id(), ids[active], "row {row}: open map");
        assert_eq!(
            Some(session.revision()),
            revisions[active][expected[active].frame],
            "row {row}: active revision"
        );
        assert_eq!(
            (session.can_undo(), session.can_redo()),
            expected[active].availability(),
            "row {row}: active history availability"
        );
        for (slot, at) in expected.into_iter().enumerate() {
            let map = &session.project().maps()[&ids[slot]];
            let dungeon = map.dungeon();
            let want = FRAMES[slot][at.frame];
            assert_eq!(
                dungeon.floors().len(),
                want.len(),
                "row {row}, map {slot}: floor count"
            );
            for &(id, x) in want {
                assert_eq!(
                    dungeon.floors().get(&NodeId(id)),
                    Some(&Cell::new(x, 0, 0)),
                    "row {row}, map {slot}: floor #{id}"
                );
            }
            assert_eq!(
                dungeon.next_node_id(),
                Some(NodeId(at.next_id)),
                "row {row}, map {slot}: next Tile Space ID"
            );
            assert_eq!(
                (map.can_undo(), map.can_redo()),
                at.availability(),
                "row {row}, map {slot}: history availability"
            );
        }
    };

    // Commands and independently specified readbacks; only the first column is sent.
    let trace = [
        (Floor(0), A, [FIRST, EMPTY]),
        (Floor(2), A, [SECOND, EMPTY]),
        (Open(B), B, [SECOND, EMPTY]),
        (Floor(8), B, [SECOND, FIRST]),
        (Undo, B, [SECOND, PEER_UNDONE]),
        (Open(A), A, [SECOND, PEER_UNDONE]),
        (Undo, A, [BEFORE_OLD_FUTURE, PEER_UNDONE]),
        (Floor(4), A, [BRANCH, PEER_UNDONE]),
        (Undo, A, [BEFORE_NEW_FUTURE, PEER_UNDONE]),
        (Redo, A, [BRANCH, PEER_UNDONE]),
        (Open(B), B, [BRANCH, PEER_UNDONE]),
        (Redo, B, [BRANCH, FIRST]),
        (Floor(10), B, [BRANCH, SECOND]),
        (Open(A), A, [BRANCH, SECOND]),
    ];
    check(&session, 0, A, [EMPTY, EMPTY], &revisions);

    for (index, (step, active, expected)) in trace.into_iter().enumerate() {
        let row = index + 1;
        let result = match step {
            Open(slot) => Ok(session.open_map(ids[slot])),
            Floor(x) => {
                session.begin_stroke((x as f32 + 0.5, 0.5));
                session.finish_stroke()
            }
            Undo => Ok(session.undo()),
            Redo => Ok(session.redo()),
        };
        assert_eq!(result, Ok(true), "row {row}: {step:?}");

        let frame = expected[active].frame;
        let labels = &mut revisions[active];
        let first_open = matches!(step, Open(_)) && frame == 0 && labels[0].is_none();
        if matches!(step, Floor(_)) || first_open {
            let revision = Some(session.revision());
            assert!(labels[frame].is_none(), "row {row}: repeated frame");
            assert!(!labels.contains(&revision), "row {row}: reused revision");
            labels[frame] = revision;
        }

        check(&session, row, active, expected, &revisions);
    }
}
