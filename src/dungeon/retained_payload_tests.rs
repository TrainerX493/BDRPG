use super::{Dungeon, Edit, EditOutcome, NodeId, UndoLog};
use crate::{metrics::Dimensions, spatial::Cell};

#[derive(Clone, Copy)]
enum Action {
    Seed,
    Height(u32),
    Undo,
    Redo,
}

struct Row {
    action: Action,
    current_mm: u32,
    past_mm: &'static [u32],
    redo_mm: &'static [u32],
}

// Literal cursor-model expectations, fixed before observing implementation output.
// Every entry has the same door height and singleton authored tile.
const ORACLE: [Row; 7] = [
    Row {
        action: Action::Seed,
        current_mm: 3_000,
        past_mm: &[],
        redo_mm: &[],
    },
    Row {
        action: Action::Height(3_375),
        current_mm: 3_375,
        past_mm: &[3_000],
        redo_mm: &[],
    },
    Row {
        action: Action::Height(3_550),
        current_mm: 3_550,
        past_mm: &[3_000, 3_375],
        redo_mm: &[],
    },
    Row {
        action: Action::Undo,
        current_mm: 3_375,
        past_mm: &[3_000],
        redo_mm: &[3_550],
    },
    Row {
        action: Action::Undo,
        current_mm: 3_000,
        past_mm: &[],
        redo_mm: &[3_375, 3_550],
    },
    Row {
        action: Action::Redo,
        current_mm: 3_375,
        past_mm: &[3_000],
        redo_mm: &[3_550],
    },
    // The 3,550 mm payload was observed while retained but is never restored.
    Row {
        action: Action::Height(3_860),
        current_mm: 3_860,
        past_mm: &[3_000, 3_375],
        redo_mm: &[],
    },
];

#[derive(Debug, PartialEq, Eq)]
struct AuthoredSlice {
    wall_mm: u32,
    door_mm: u32,
    floors: Vec<(NodeId, Cell)>,
}

fn observe(snapshot: &Dungeon) -> AuthoredSlice {
    let dimensions = snapshot.dimensions();
    AuthoredSlice {
        wall_mm: dimensions.wall_height_mm,
        door_mm: dimensions.door_height_mm,
        floors: snapshot
            .floors()
            .iter()
            .map(|(&id, &cell)| (id, cell))
            .collect(),
    }
}

fn expected(wall_mm: u32) -> AuthoredSlice {
    AuthoredSlice {
        wall_mm,
        door_mm: 2_200,
        floors: vec![(NodeId(7), Cell::new(2, -1, 0))],
    }
}

#[test]
fn retained_wall_height_snapshots_keep_authored_payloads() {
    let dimensions = Dimensions {
        wall_height_mm: 3_000,
        door_height_mm: 2_200,
        ..Dimensions::default()
    };
    let mut current = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(dimensions),
            Edit::Paint(NodeId(7), Cell::new(2, -1, 0)),
        ])
        .expect("valid flat authored seed");
    let mut log = UndoLog::default();

    for (index, row) in ORACLE.iter().enumerate() {
        match row.action {
            Action::Seed => {}
            Action::Height(wall_height_mm) => {
                let dimensions = Dimensions {
                    wall_height_mm,
                    ..current.dimensions()
                };
                assert_eq!(
                    log.commit(&mut current, &[Edit::SetDimensions(dimensions)]),
                    Ok(EditOutcome::Changed),
                    "row {index}: height should commit"
                );
            }
            Action::Undo => assert!(log.undo(&mut current), "row {index}: Undo should restore"),
            Action::Redo => assert!(log.redo(&mut current), "row {index}: Redo should restore"),
        }

        assert_eq!(
            observe(&current),
            expected(row.current_mm),
            "row {index}: current authored payload"
        );

        let past: Vec<_> = log.past.iter().map(observe).collect();
        assert_eq!(
            past,
            row.past_mm
                .iter()
                .copied()
                .map(expected)
                .collect::<Vec<_>>(),
            "row {index}: retained past, oldest first"
        );

        // UndoLog::redo takes the end of future. Observe in next-to-redo order
        // rather than comparing the raw container order.
        let redo: Vec<_> = log.future.iter().rev().map(observe).collect();
        assert_eq!(
            redo,
            row.redo_mm
                .iter()
                .copied()
                .map(expected)
                .collect::<Vec<_>>(),
            "row {index}: retained future, next first"
        );
    }
}
