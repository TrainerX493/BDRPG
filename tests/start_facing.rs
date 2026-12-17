use bdrpg::dungeon::{Dungeon, Edit, EditError, History, NodeId};
use bdrpg::spatial::{Cell, Side};

const START: NodeId = NodeId(1);
const OTHER: NodeId = NodeId(2);

fn start_map() -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(START, Cell::new(0, 0, 0)),
            Edit::Paint(OTHER, Cell::new(1, 0, 0)),
            Edit::SetStart(Some(START)),
        ])
        .unwrap()
}

#[test]
fn start_turns_have_one_undo_step_and_reassigning_start_resets_facing() {
    let mut history = History::new(start_map());
    assert_eq!(history.map().start_facing(), Some(Side::North));
    history
        .commit(&[Edit::SetStartFacing(START, Side::East)])
        .unwrap();
    assert_eq!(history.map().start_facing(), Some(Side::East));
    history.commit(&[Edit::SetStart(Some(START))]).unwrap();
    assert!(history.undo());
    assert_eq!(history.map().start_facing(), Some(Side::North));
    assert!(!history.undo());
    assert!(history.redo());
    assert_eq!(history.map().start_facing(), Some(Side::East));

    history.commit(&[Edit::SetStart(Some(OTHER))]).unwrap();
    assert_eq!(history.map().start(), Some(OTHER));
    assert_eq!(history.map().start_facing(), Some(Side::North));
    assert!(history.undo());
    assert_eq!(history.map().start(), Some(START));
    assert_eq!(history.map().start_facing(), Some(Side::East));
}

#[test]
fn only_the_current_start_accepts_a_facing_and_undo_restores_erased_start() {
    let mut history = History::new(start_map());
    assert_eq!(
        history.commit(&[Edit::SetStartFacing(OTHER, Side::West)]),
        Err(EditError::NotStart(OTHER))
    );
    assert!(!history.undo());
    history
        .commit(&[Edit::SetStartFacing(START, Side::South)])
        .unwrap();
    history.commit(&[Edit::Erase(START)]).unwrap();
    assert_eq!(history.map().start(), None);
    assert_eq!(history.map().start_facing(), None);
    assert!(history.undo());
    assert_eq!(history.map().start(), Some(START));
    assert_eq!(history.map().start_facing(), Some(Side::South));
}
