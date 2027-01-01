use super::BRUSHES;
use bdrpg::dungeon::{Boundary, BoundaryKind};
use bdrpg::navigation::{LinkId, Traversal};
use bdrpg::spatial::{Cell, Edge, Side};
use editor_model::{Session, Tool};

fn clear_tool() -> Tool {
    let mut clear = BRUSHES.iter().filter(|entry| entry.2 == "Clear");
    let tool = clear.next().unwrap().0;
    assert!(clear.next().is_none());
    assert!(!BRUSHES.iter().any(|entry| entry.2 == "Opening"));
    tool
}

fn stroke(session: &mut Session, tool: Tool, at: (f32, f32)) -> bool {
    session.tool = tool;
    session.begin_stroke(at);
    session.finish_stroke().unwrap()
}

fn gap(session: &Session, edge: Edge) -> Boundary {
    let opening = session.map().dungeon().boundaries()[&edge];
    assert_eq!(opening.kind, BoundaryKind::Opening);
    let planned = session
        .compiled()
        .boundaries()
        .iter()
        .find(|side| side.edge == edge)
        .unwrap();
    assert_eq!(planned.boundary, opening);
    assert!(planned.blocks.is_empty());
    opening
}

#[test]
fn clear_brush_keeps_an_automatic_walls_id_and_gap_through_history_and_reopen() {
    let root = tempfile::tempdir().unwrap();
    let mut session = Session::create(root.path()).unwrap();
    let cell = Cell::new(0, 0, 0);
    let edge = cell.edge(Side::North);
    let at = (0.5, 0.1);
    let clear = clear_tool();
    assert!(stroke(&mut session, Tool::Floor, (0.5, 0.5)));
    let wall = session.map().dungeon().boundaries()[&edge];
    assert_eq!(wall.kind, BoundaryKind::Wall);
    let before = session.revision();

    assert!(stroke(&mut session, clear, at));
    let opening = gap(&session, edge);
    assert_eq!(opening.id, wall.id);
    let after = session.revision();
    assert_eq!(after, before + 1);
    assert!(!stroke(&mut session, clear, at));
    assert_eq!(session.revision(), after);
    assert!(session.undo());
    assert_eq!(session.revision(), before);
    assert_eq!(session.map().dungeon().boundaries()[&edge], wall);
    assert!(session.redo());
    assert_eq!(session.revision(), after);
    assert_eq!(gap(&session, edge), opening);

    session.save().unwrap();
    let mut reopened = Session::open(root.path(), None).unwrap();
    assert_eq!(gap(&reopened, edge), opening);
    assert!(stroke(&mut reopened, Tool::Wall, at));
    assert_eq!(
        reopened.map().dungeon().boundaries()[&edge],
        Boundary {
            kind: BoundaryKind::Wall,
            ..opening
        }
    );
    assert!(reopened.undo());
    assert_eq!(gap(&reopened, edge), opening);
}

#[test]
fn clear_brush_opens_shared_wall_without_changing_another_door() {
    let root = tempfile::tempdir().unwrap();
    let mut session = Session::create(root.path()).unwrap();
    let west = Cell::new(0, 0, 0);
    let east = Cell::new(1, 0, 0);
    let shared = west.edge(Side::East);
    let other = west.edge(Side::North);
    let door_at = (0.5, 0.1);
    let clear = clear_tool();
    assert!(stroke(&mut session, Tool::Floor, (0.5, 0.5)));
    assert!(stroke(&mut session, Tool::Floor, (1.5, 0.5)));
    assert!(stroke(&mut session, Tool::Wall, (0.9, 0.5)));
    assert!(stroke(&mut session, Tool::Door, door_at));
    let dungeon = session.map().dungeon();
    let wall = dungeon.boundaries()[&shared];
    let door = dungeon.boundaries()[&other];
    assert_eq!(wall.kind, BoundaryKind::Wall);
    assert_eq!(door.kind, BoundaryKind::Door);
    let left = dungeon.at(west).unwrap();
    let right = dungeon.at(east).unwrap();
    let walks = [LinkId::Neighbor(left, right), LinkId::Neighbor(right, left)];

    for walk in walks {
        assert!(!session.compiled().links().contains_key(&walk));
    }
    assert!(stroke(&mut session, clear, (1.1, 0.5)));
    assert_eq!(gap(&session, shared).id, wall.id);
    assert_eq!(session.map().dungeon().boundaries()[&other], door);
    for walk in walks {
        assert_eq!(session.compiled().traversal(walk), Some(&Traversal::Walk));
    }

    // An explicitly targeted door can be opened, as with the old Opening brush.
    assert!(stroke(&mut session, clear, door_at));
    assert_eq!(gap(&session, other).id, door.id);
    assert_eq!(gap(&session, shared).id, wall.id);
}
