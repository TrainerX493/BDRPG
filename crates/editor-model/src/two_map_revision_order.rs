//! Finite #161 comparison of private revision labels, not Dungeon frames.

use super::{Revisions, Session};
use bdrpg::dungeon::{Dungeon, Edit};
use bdrpg::project::{MapId, Project};
use std::collections::BTreeMap;
use std::path::PathBuf;

const A: usize = 0;
const B: usize = 1;
type Labels = [BTreeMap<usize, u64>; 2];

#[derive(Clone, Copy)]
struct LabelView {
    past: &'static [usize],
    current: usize,
    future: &'static [usize],
}

fn at(past: &'static [usize], current: usize, future: &'static [usize]) -> LabelView {
    LabelView {
        past,
        current,
        future,
    }
}

#[derive(Clone, Copy)]
enum Call {
    Open,
    ChangeHeight(u32),
    EqualHeight(u32),
    Undo,
    Redo,
}

#[track_caller]
fn compare_private_labels(
    session: &Session,
    maps: [MapId; 2],
    labels: &Labels,
    expected: [LabelView; 2],
    row: usize,
) {
    let empty = Revisions::default();
    for (slot, wanted) in expected.into_iter().enumerate() {
        let actual = session.revisions.get(&maps[slot]).unwrap_or(&empty);
        let known = &labels[slot];
        assert_eq!(
            actual.current, known[&wanted.current],
            "row {row}, map {slot}: current"
        );
        let past: Vec<_> = wanted.past.iter().map(|symbol| known[symbol]).collect();
        assert_eq!(
            actual.undone.as_slice(),
            past.as_slice(),
            "row {row}, map {slot}: ordered past"
        );

        // The reference's future starts with the next Redo; the backing stack pops last.
        let next_first: Vec<_> = actual.redone.iter().rev().copied().collect();
        let future: Vec<_> = wanted.future.iter().map(|symbol| known[symbol]).collect();
        assert_eq!(next_first, future, "row {row}, map {slot}: ordered future");
    }
}

#[test]
fn subcap_private_revision_order_on_both_maps() {
    use Call::*;

    // Set up the fixture before either map has a history.
    let blank = Dungeon::default();
    let mut dimensions = blank.dimensions();
    dimensions.wall_height_mm = 3000;
    let fixture = blank.edited(&[Edit::SetDimensions(dimensions)]).unwrap();
    let mut project = Project::default();
    let maps = ["A", "B"].map(|name| project.add_map(name.into(), fixture.clone()).unwrap());
    let mut session = Session::new(project, PathBuf::new(), Some(maps[A]), false, None).unwrap();
    let mut labels: Labels = [BTreeMap::from([(0, 0)]), BTreeMap::from([(0, 0)])];

    // Hand-derived from the D2 chronological reference before Rust execution.
    // The map column qualifies each symbol. Changed symbols are call ordinals;
    // Open/equal Height leave both cursors alone, Undo/Redo move one.
    let seed = at(&[], 0, &[]);
    let a1 = at(&[0], 1, &[]);
    let a2 = at(&[0, 1], 2, &[]);
    let b4 = at(&[0], 4, &[]);
    let b5 = at(&[0, 4], 5, &[]);
    let b6 = at(&[0, 4, 5], 6, &[]);
    let b5_rewound = at(&[0, 4], 5, &[6]);
    let b4_rewound = at(&[0], 4, &[5, 6]);
    let a1_rewound = at(&[0], 1, &[2]);
    let a0_rewound = at(&[], 0, &[1, 2]);
    let tape = [
        (A, ChangeHeight(3375), [a1, seed]),
        (A, ChangeHeight(3550), [a2, seed]),
        (B, Open, [a2, seed]),
        (B, ChangeHeight(3375), [a2, b4]),
        (B, ChangeHeight(3550), [a2, b5]),
        (B, ChangeHeight(3860), [a2, b6]),
        (B, Undo, [a2, b5_rewound]),
        (B, Undo, [a2, b4_rewound]),
        (A, Open, [a2, b4_rewound]),
        (A, Undo, [a1_rewound, b4_rewound]),
        (A, Undo, [a0_rewound, b4_rewound]),
        (A, EqualHeight(3000), [a0_rewound, b4_rewound]),
        (A, Redo, [a1_rewound, b4_rewound]),
        (A, Redo, [a2, b4_rewound]),
    ];
    assert_eq!(session.map_id(), maps[A]);
    compare_private_labels(&session, maps, &labels, [seed, seed], 0);
    for (i, (slot, call, expected)) in tape.into_iter().enumerate() {
        let row = i + 1;
        let id = maps[slot];
        if !matches!(call, Open) {
            assert_eq!(session.map_id(), id, "row {row}: bound map");
        }
        match call {
            Open => assert!(session.open_map(id), "row {row}: Open"),
            ChangeHeight(mm) | EqualHeight(mm) => {
                let changed = matches!(call, ChangeHeight(_));
                assert_eq!(
                    session.set_wall_height(id, mm),
                    Ok(changed),
                    "row {row}: Height"
                );
                if changed {
                    // Bind fresh labels from the successful typed call, never from private lists.
                    let revision = session.revision();
                    let known = &mut labels[slot];
                    assert!(
                        !known.values().any(|&seen| seen == revision),
                        "row {row}: reused label"
                    );
                    assert_eq!(known.insert(row, revision), None);
                }
            }
            Undo => assert!(session.undo(), "row {row}: Undo"),
            Redo => assert!(session.redo(), "row {row}: Redo"),
        }
        assert_eq!(session.map_id(), id, "row {row}: open map");
        compare_private_labels(&session, maps, &labels, expected, row);
    }
}
