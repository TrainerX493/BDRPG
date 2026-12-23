//! Writes the project in fixture/: copy this file to examples/, then
//! cargo run --example fixture -- NEW_DIR
//!
//! A 3x3 room at elevation 0.50 with automatic walls. The player starts in its middle, facing
//! the north wall. East of the room are a step up to 0.60 and a smooth rise to 0.80.
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::project::Project;
use bdrpg::spatial::Cell;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    let mut id = 0;
    let mut paint = |x, z, level| {
        id += 1;
        edits.push(Edit::Paint(NodeId(id), Cell::new(x, z, level)));
        NodeId(id)
    };
    for z in 0..3 {
        for x in 0..3 {
            paint(x, z, 5);
        }
    }
    paint(3, 1, 6);
    let foot = paint(4, 1, 6);
    paint(5, 1, 8);
    paint(6, 1, 8);
    edits.push(Edit::SetSmoothUphill(foot, true));
    edits.push(Edit::SetStart(Some(NodeId(5))));
    let map = Dungeon::default().edited(&edits).map_err(|e| format!("{e:?}"))?;
    let mut project = Project::default();
    project.add_map("Eye height".into(), map)?;
    let out = std::env::args_os().nth(1).ok_or("Usage: fixture NEW_DIR")?;
    if let Some(warning) = project.create_graded_copy(std::path::Path::new(&out))?.1 {
        return Err(warning.into());
    }
    Ok(())
}
