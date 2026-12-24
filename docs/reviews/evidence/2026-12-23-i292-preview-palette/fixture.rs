//! Writes the project in fixture/: copy this file to examples/, then
//! cargo run --example fixture -- NEW_DIR
//!
//! A 3x3 room with every colored Preview material, seen from its middle. North: a painted wall, a
//! door with a floor and then nothing behind it, and an automatic wall. East: an ordinary Step.
//! West: a stair flight.
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::dungeon::{Transition, TransitionId, TransitionKind};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Side};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    // Ids 1 to 9 are the room, row by row from the northwest.
    let room = (0..3).flat_map(|z| (0..3).map(move |x| Cell::new(x, z, 0)));
    let outside = [
        Cell::new(1, -1, 0),
        Cell::new(3, 1, 1),
        Cell::new(4, 1, 1),
        Cell::new(-2, 1, 4),
    ];
    edits.extend((1..).zip(room.chain(outside)).map(|(id, cell)| Edit::Paint(NodeId(id), cell)));
    let side = |id, node, kind| {
        let boundary = Boundary { id: BoundaryId(id), kind };
        Edit::SetBoundary(NodeId(node), Side::North, boundary)
    };
    edits.extend([
        side(1, 1, BoundaryKind::Wall),
        side(2, 2, BoundaryKind::Door),
        Edit::Open(NodeId(10), Side::North),
        Edit::Open(NodeId(4), Side::West),
        Edit::Open(NodeId(13), Side::East),
        Edit::AddTransition(Transition {
            id: TransitionId(1),
            from: NodeId(4),
            to: NodeId(13),
            kind: TransitionKind::Stair,
        }),
        Edit::SetStairRun(TransitionId(1), true),
        Edit::SetStart(Some(NodeId(5))),
    ]);
    let map = Dungeon::default().edited(&edits).map_err(|e| format!("{e:?}"))?;
    let mut project = Project::default();
    project.add_map("Preview materials".into(), map)?;
    let out = std::env::args_os().nth(1).ok_or("Usage: fixture NEW_DIR")?;
    if let Some(warning) = project.create_graded_copy(std::path::Path::new(&out))?.1 {
        return Err(warning.into());
    }
    Ok(())
}
