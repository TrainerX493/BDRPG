//! Writes the project in fixture/: copy this file to examples/, then
//! cargo run --example fixture -- NEW_DIR
//!
//! A 12x8 floor at elevation 0 without walls. Custom surface #7, a half-cell slab at elevation
//! 0.70 near the north-west corner, blocks the way between Tile Spaces #14 and #15. Surface #8
//! has the same rectangle at 2.00, too high to block. Both numbers are also Tile Space IDs.
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut edits = Vec::new();
    for z in 0..8 {
        for x in 0..12 {
            edits.push(Edit::Paint(NodeId((z * 12 + x + 1) as u64), Cell::new(x, z, 0)));
        }
    }
    edits.push(Edit::SetStart(Some(NodeId(54))));
    for (id, level) in [(7, 7), (8, 20)] {
        let surface = Surface { min: [7, 5], max: [9, 7], level: Elevation::from_level(level) };
        edits.push(Edit::Layout(LayoutEdit::AddSurface(SurfaceId(id), surface)));
    }
    let map = Dungeon::default().edited(&edits).map_err(|e| format!("{e:?}"))?;
    let mut project = Project::default();
    project.add_map("Low slab".into(), map)?;
    let out = std::env::args_os().nth(1).ok_or("Usage: fixture NEW_DIR")?;
    if let Some(warning) = project.create_graded_copy(std::path::Path::new(&out))?.1 {
        return Err(warning.into());
    }
    Ok(())
}
