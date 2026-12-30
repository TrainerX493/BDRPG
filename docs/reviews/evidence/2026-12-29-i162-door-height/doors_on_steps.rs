//! Makes the project for this evidence: a hall that goes north and up two steps, each through a
//! door painted on the lower tile, with walls painted beside the doors on the same tiles.
//! Copy it to examples/, then: cargo run --example doors_on_steps -- NEW_DIR
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind::*, Dungeon, Edit, NodeId};
use bdrpg::spatial::{Cell, Elevation, Side::*};

fn main() {
    let node = |x: i32, z: i32| NodeId((z * 3 + x + 1) as u64);
    // North is up: rows 0 to 2 at 0.7, rows 3 to 5 at 0.2, rows 6 to 9 at 0.
    let level = |z: i32| [70, 70, 70, 20, 20, 20, 0, 0, 0, 0][z as usize];
    let mut edits = Vec::new();
    for z in 0..10 {
        for x in 0..3 {
            let mut cell = Cell::new(x, z, 0);
            cell.level = Elevation::from_tenths(level(z)).unwrap();
            edits.push(Edit::Paint(node(x, z), cell));
        }
    }
    let mut id = 0;
    for z in [3, 6] {
        for (x, kind) in [(0, Wall), (1, Door), (2, Wall)] {
            id += 1;
            edits.push(Edit::SetBoundary(
                node(x, z),
                North,
                Boundary {
                    id: BoundaryId(id),
                    kind,
                },
            ));
        }
    }
    edits.push(Edit::SetStart(Some(node(1, 9))));
    let map = Dungeon::default().edited(&edits).expect("a valid map");
    let mut project = bdrpg::project::Project::default();
    project
        .add_map("Doors on steps".into(), map)
        .expect("a free map ID");
    let dir = std::env::args().nth(1).expect("a new folder");
    project
        .create_new(std::path::Path::new(&dir))
        .expect("a new project");
}
