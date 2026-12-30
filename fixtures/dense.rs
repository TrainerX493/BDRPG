// A filled square with explicit exterior walls: the dense case for compile and editor costs.
#[path = "explicit_perimeter.rs"]
mod explicit_perimeter;

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::navigation::DEFAULT_ORDINARY_STEP_TICKS;
use bdrpg::spatial::Cell;

pub fn map(size: i32) -> Dungeon {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    for z in 0..size {
        for x in 0..size {
            edits.push(Edit::Paint(
                NodeId((1 + x + z * size) as u64),
                Cell::new(x, z, 0),
            ));
        }
    }
    edits.push(Edit::SetStart(Some(NodeId(1))));
    explicit_perimeter::with_perimeter(
        &Dungeon::default().edited(&edits).expect("valid map"),
        DEFAULT_ORDINARY_STEP_TICKS,
    )
}
