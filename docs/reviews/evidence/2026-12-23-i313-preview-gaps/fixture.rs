//! Writes the project in fixture/: copy this file to examples/, then
//! cargo run --example fixture -- NEW_DIR
//!
//! Maps 1 to 4 have a door in the middle of a step, three tiles wide. Map 5 has a step up to the
//! foot of a ramp as wide as the room. Maps 6 to 8 have a painted wall or an opening in place of
//! the door. In map 9 a ramp climbs between a higher floor with painted walls
//! and a lower one with openings. The player starts on the lower floor, facing north. Auto Wall is
//! on. Map 10 is map 9 with the start on the lower floor beside the ramp.
//! Map 11 has a wall, a door and an opening side by side on a step under a balcony.
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Side};

fn map(rise: i16, on_upper: bool, kind: BoundaryKind) -> Result<Dungeon, String> {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    for z in 0..6 {
        for x in 0..3 {
            let id = NodeId((z * 5 + x + 1) as u64);
            let level = if z < 2 { rise } else { 0 };
            edits.push(Edit::Paint(id, Cell::new(x, z, level)));
        }
    }
    let boundary = Boundary {
        id: BoundaryId(1),
        kind,
    };
    let (floor, side) = if on_upper {
        (7, Side::South)
    } else {
        (12, Side::North)
    };
    edits.push(Edit::SetBoundary(NodeId(floor), side, boundary));
    edits.push(Edit::SetStart(Some(NodeId(22))));
    Dungeon::default()
        .edited(&edits)
        .map_err(|e| format!("{e:?}"))
}

/// Rows of three tiles at 0.5, 0.2 and 0, with ramps from the second row up to the first.
fn step_before_ramp() -> Result<Dungeon, String> {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    for (z, level) in [5, 5, 2, 0, 0, 0].into_iter().enumerate() {
        for x in 0..3 {
            let id = NodeId((z * 5 + x + 1) as u64);
            edits.push(Edit::Paint(id, Cell::new(x as i32, z as i32, level)));
            if level == 2 {
                edits.push(Edit::SetSmoothUphill(id, true));
            }
        }
    }
    edits.push(Edit::SetStart(Some(NodeId(27))));
    Dungeon::default()
        .edited(&edits)
        .map_err(|e| format!("{e:?}"))
}

/// A ramp from 0 to 0.4 in the middle column. The west column is at 0.6 with a wall on each tile
/// facing the ramp, and the east one at 0 with openings.
fn corridor(start: u64) -> Result<Dungeon, String> {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    for (z, level) in [4, 4, 2, 0, 0].into_iter().enumerate() {
        for (x, level) in [6, level, 0].into_iter().enumerate() {
            let id = NodeId((z * 5 + x + 1) as u64);
            edits.push(Edit::Paint(id, Cell::new(x as i32, z as i32, level)));
            if x == 1 {
                edits.push(Edit::SetSmoothUphill(id, z == 2 || z == 3));
                continue;
            }
            let (side, kind) = if x == 0 {
                (Side::East, BoundaryKind::Wall)
            } else {
                (Side::West, BoundaryKind::Opening)
            };
            let id = (id, BoundaryId(id.0));
            edits.push(Edit::SetBoundary(id.0, side, Boundary { id: id.1, kind }));
        }
    }
    edits.push(Edit::SetStart(Some(NodeId(start))));
    Dungeon::default()
        .edited(&edits)
        .map_err(|e| format!("{e:?}"))
}

/// A step of 0.4 with a wall, a door and an opening on it, and a balcony at 1.0 over the lower floor.
fn balcony() -> Result<Dungeon, String> {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    let mut id = 0;
    for (z, level) in [4, 4, 0, 0, 0, 0].into_iter().enumerate() {
        for x in 0..3 {
            id += 1;
            edits.push(Edit::Paint(NodeId(id), Cell::new(x, z as i32, level)));
        }
    }
    for x in 0..3 {
        edits.push(Edit::Paint(NodeId(19 + x), Cell::new(x as i32, 2, 10)));
        let id = BoundaryId(x + 1);
        let kind = [
            BoundaryKind::Wall,
            BoundaryKind::Door,
            BoundaryKind::Opening,
        ][x as usize];
        edits.push(Edit::SetBoundary(
            NodeId(4 + x),
            Side::South,
            Boundary { id, kind },
        ));
    }
    edits.push(Edit::SetStart(Some(NodeId(14))));
    Dungeon::default()
        .edited(&edits)
        .map_err(|e| format!("{e:?}"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut project = Project::default();
    use BoundaryKind::{Door, Opening, Wall};
    let four = [
        ("Door on the upper floor, 0.4", 4, true, Door),
        ("Door on the lower floor, 0.4", 4, false, Door),
        ("Door on the upper floor, 0.2", 2, true, Door),
        ("Door on the upper floor, 1.0", 10, true, Door),
    ];
    let more = [
        ("Wall on the upper floor, 0.4", 4, true, Wall),
        ("Wall on the lower floor, 0.4", 4, false, Wall),
        ("Opening on the upper floor, 0.4", 4, true, Opening),
    ];
    for (name, rise, on_upper, kind) in four {
        project.add_map(name.into(), map(rise, on_upper, kind)?)?;
    }
    project.add_map("Step before a ramp".into(), step_before_ramp()?)?;
    for (name, rise, on_upper, kind) in more {
        project.add_map(name.into(), map(rise, on_upper, kind)?)?;
    }
    project.add_map("Ramp with walls and openings".into(), corridor(22)?)?;
    project.add_map("The same, from below".into(), corridor(23)?)?;
    project.add_map("Step under a balcony".into(), balcony()?)?;
    let out = std::env::args_os().nth(1).ok_or("Usage: fixture NEW_DIR")?;
    if let Some(warning) = project.create_graded_copy(std::path::Path::new(&out))?.1 {
        return Err(warning.into());
    }
    Ok(())
}
