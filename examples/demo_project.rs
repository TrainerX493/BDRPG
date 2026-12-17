//! cargo run --example demo_project -- NEW_DIR

#[cfg(not(target_family = "wasm"))]
#[path = "support/painted_perimeter.rs"]
mod painted_perimeter;

#[cfg(not(target_family = "wasm"))]
fn lantern_abbey() -> bdrpg::dungeon::Dungeon {
    use bdrpg::dungeon::{
        Boundary, BoundaryId, BoundaryKind::*, Dungeon, Edit, NodeId, Transition, TransitionId,
        TransitionKind,
    };
    use bdrpg::spatial::{Cell, Side::*};

    const PLAN: [&[u8; 23]; 13] = [
        b"          ...          ",
        b" ....    .....    .... ",
        b" ....      .     ..... ",
        b" ....   .......   .... ",
        b"   .   .........   .   ",
        b"   .......+++.......   ",
        b"   .   ...+++...   .   ",
        b" ..... ...+++...  ...  ",
        b" ..... ......... ..... ",
        b" .....  .......  ..... ",
        b"   .       .       .   ",
        b"   .................   ",
        b"         .....         ",
    ];
    let node = |x: usize, z: usize| NodeId((z * PLAN[0].len() + x + 1) as u64);
    let mut edits = Vec::new();
    for (z, row) in PLAN.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let level = match tile {
                b'.' => 0,
                b'+' => 4,
                _ => continue,
            };
            edits.push(Edit::Paint(
                node(x, z),
                Cell::new(x as i32, z as i32, level),
            ));
        }
    }
    edits.push(Edit::SetStart(Some(node(11, 12))));

    let foot = node(11, 8);
    let landing = node(11, 7);
    let boundaries = [
        (node(11, 10), North, Door),
        (node(11, 2), North, Door),
        (node(3, 3), South, Door),
        (node(19, 3), South, Door),
        (node(7, 6), South, Wall),
        (node(8, 6), South, Door),
        (node(9, 6), South, Wall),
        (node(13, 6), South, Wall),
        (node(14, 6), South, Door),
        (node(15, 6), South, Wall),
        (foot, North, Opening),
        (landing, South, Opening),
    ];
    for (i, (floor, side, kind)) in boundaries.into_iter().enumerate() {
        let id = BoundaryId(i as u64 + 1);
        edits.push(Edit::SetBoundary(floor, side, Boundary { id, kind }));
    }
    for (id, from, to) in [(1, foot, landing), (2, landing, foot)] {
        let id = TransitionId(id);
        edits.push(Edit::AddTransition(Transition {
            id,
            from,
            to,
            kind: TransitionKind::Stair,
        }));
        edits.push(Edit::SetStairRun(id, true));
    }
    let plan = Dungeon::default().edited(&edits).expect("valid abbey plan");
    painted_perimeter::with_authored_perimeter(&plan)
}

#[cfg(not(target_family = "wasm"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use bdrpg::project::Project;
    use std::path::PathBuf;

    let mut args = std::env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        return Err("Usage: demo_project NEW_DIR".into());
    };
    let directory = PathBuf::from(path);
    let mut project = Project::default();
    project.add_map("Lantern Abbey".into(), lantern_abbey())?;
    std::fs::create_dir(&directory).map_err(|e| format!("{}: {e}", directory.display()))?;
    project.save(&directory)?;
    println!("Created {} with map 1 (Lantern Abbey)", directory.display());
    Ok(())
}

#[cfg(target_family = "wasm")]
fn main() -> Result<(), &'static str> {
    Err("projects are native only")
}
