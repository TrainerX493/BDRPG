//! Writes the project in fixture/: copy this file to examples/, then
//! cargo run --example fixture -- NEW_DIR
//!
//! Four maps with a door in the middle of a step, three tiles wide. The player starts in front of
//! it on the lower floor, facing the door. Auto Wall is on.
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Side};

fn map(rise: i16, on_upper: bool) -> Result<Dungeon, String> {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    for z in 0..6 {
        for x in 0..3 {
            let id = NodeId((z * 5 + x + 1) as u64);
            let level = if z < 2 { rise } else { 0 };
            edits.push(Edit::Paint(id, Cell::new(x, z, level)));
        }
    }
    let door = Boundary {
        id: BoundaryId(1),
        kind: BoundaryKind::Door,
    };
    let (floor, side) = if on_upper {
        (7, Side::South)
    } else {
        (12, Side::North)
    };
    edits.push(Edit::SetBoundary(NodeId(floor), side, door));
    edits.push(Edit::SetStart(Some(NodeId(22))));
    Dungeon::default()
        .edited(&edits)
        .map_err(|e| format!("{e:?}"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut project = Project::default();
    for (name, rise, on_upper) in [
        ("Door on the upper floor, 0.4", 4, true),
        ("Door on the lower floor, 0.4", 4, false),
        ("Door on the upper floor, 0.2", 2, true),
        ("Door on the upper floor, 1.0", 10, true),
    ] {
        project.add_map(name.into(), map(rise, on_upper)?)?;
    }
    let out = std::env::args_os().nth(1).ok_or("Usage: fixture NEW_DIR")?;
    if let Some(warning) = project.create_graded_copy(std::path::Path::new(&out))?.1 {
        return Err(warning.into());
    }
    Ok(())
}
