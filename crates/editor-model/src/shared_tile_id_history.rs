//! A finite readback of normal typed commands with one map-local ID shared by two maps.

use crate::Session;
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Side};

const A: usize = 0;
const B: usize = 1;
const SHARED_TILE: NodeId = NodeId(18);

#[derive(Clone, Copy, Debug)]
enum Step {
    Open(usize),
    SetStart,
    Face(Side),
    Undo,
    Redo,
}

#[derive(Clone, Copy)]
enum Frame {
    Seed,
    Start,
    Turn,
}

// An expected current frame and whether Redo is available.
type At = (Frame, bool);
const SEED: At = (Frame::Seed, false);
const START: At = (Frame::Start, false);
const TURN: At = (Frame::Turn, false);
const SEED_REDO: At = (Frame::Seed, true);
const START_REDO: At = (Frame::Start, true);

#[test]
fn shared_tile_id_follows_open_map_through_undo_and_redo() {
    use Step::*;

    let fixtures = [
        ("A", NodeId(7), 0, Side::East, Side::South),
        ("B", NodeId(16), 4, Side::West, Side::East),
    ];
    let mut project = Project::default();
    let maps = fixtures.map(|(name, start, x, facing, _)| {
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::Paint(start, Cell::new(x, 0, 0)),
                Edit::Paint(SHARED_TILE, Cell::new(x + 2, 0, 0)),
                Edit::SetStart(Some(start)),
                Edit::SetStartFacing(start, facing),
            ])
            .unwrap();
        project.add_map(name.into(), dungeon).unwrap()
    });
    let seeds = maps.map(|id| project.maps()[&id].dungeon().records());
    let mut session = Session::in_memory(project, maps[B]);
    let mut revisions = [[None; 3]; 2];
    revisions[B][Frame::Seed as usize] = Some(session.revision());

    let availability = |(frame, redo): At| (!matches!(frame, Frame::Seed), redo);
    let check = |session: &Session,
                 row: usize,
                 active: usize,
                 expected: [At; 2],
                 revisions: &[[Option<u64>; 3]; 2]| {
        assert_eq!(session.map_id(), maps[active], "row {row}: open map");
        assert_eq!(
            Some(session.revision()),
            revisions[active][expected[active].0 as usize],
            "row {row}: active revision"
        );
        assert_eq!(
            (session.can_undo(), session.can_redo()),
            availability(expected[active]),
            "row {row}: active history availability"
        );
        let authored = session.project().maps();
        assert_eq!(authored.len(), maps.len(), "row {row}: map count");
        for (slot, (frame, redo)) in expected.into_iter().enumerate() {
            let (_, original, x, facing, turn) = fixtures[slot];
            let (start, facing) = match frame {
                Frame::Seed => (original, facing),
                Frame::Start => (SHARED_TILE, Side::North),
                Frame::Turn => (SHARED_TILE, turn),
            };
            let mut records = seeds[slot].clone();
            records.floors = vec![
                (original, Cell::new(x, 0, 0)),
                (SHARED_TILE, Cell::new(x + 2, 0, 0)),
            ];
            records.start = Some(bdrpg::records::StartRecord {
                floor: start,
                facing,
            });
            let map = &authored[&maps[slot]];
            assert_eq!(
                map.dungeon().records(),
                records,
                "row {row}, map {slot}: records"
            );
            assert_eq!(
                map.dungeon().start_facing(),
                Some(facing),
                "row {row}, map {slot}: Start direction"
            );
            assert_eq!(
                (map.can_undo(), map.can_redo()),
                availability((frame, redo)),
                "row {row}, map {slot}: history availability"
            );
        }
    };

    // Only the first column drives the Session. The two map observations are fixed.
    let tape = [
        (Open(A), A, [SEED, SEED]),
        (SetStart, A, [START, SEED]),
        (Face(Side::South), A, [TURN, SEED]),
        (Open(B), B, [TURN, SEED]),
        (SetStart, B, [TURN, START]),
        (Face(Side::East), B, [TURN, TURN]),
        (Undo, B, [TURN, START_REDO]),
        (Open(A), A, [TURN, START_REDO]),
        (Undo, A, [START_REDO, START_REDO]),
        (Undo, A, [SEED_REDO, START_REDO]),
        (Redo, A, [START_REDO, START_REDO]),
        (Redo, A, [TURN, START_REDO]),
        (Open(B), B, [TURN, START_REDO]),
        (Redo, B, [TURN, TURN]),
    ];
    check(&session, 0, B, [SEED, SEED], &revisions);
    for (index, (step, active, expected)) in tape.into_iter().enumerate() {
        let row = index + 1;
        let result = match step {
            Open(slot) => Ok(session.open_map(maps[slot])),
            SetStart => session.set_start(SHARED_TILE),
            Face(side) => session.set_start_facing(SHARED_TILE, side),
            Undo => Ok(session.undo()),
            Redo => Ok(session.redo()),
        };
        assert_eq!(result, Ok(true), "row {row}: {step:?}");

        // Remember opaque labels only at first open or on edit, never on a history move.
        let frame = expected[active].0;
        let labels = &mut revisions[active];
        let revision = Some(session.revision());
        if matches!(step, SetStart | Face(_)) {
            assert!(
                !labels.contains(&revision),
                "row {row}: edit reused a revision"
            );
            assert!(
                labels[frame as usize].is_none(),
                "row {row}: repeated frame"
            );
            labels[frame as usize] = revision;
        } else if matches!(step, Open(_))
            && matches!(frame, Frame::Seed)
            && labels[Frame::Seed as usize].is_none()
        {
            labels[Frame::Seed as usize] = revision;
        }

        check(&session, row, active, expected, &revisions);
    }
}
