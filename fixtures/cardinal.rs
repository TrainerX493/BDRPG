// A three-square corridor turns north into the reading nook.
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::spatial::{Cell, Side};

pub fn map() -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(10), Cell::new(-1, 0, 0)),
            Edit::Paint(NodeId(20), Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(30), Cell::new(1, 0, 0)),
            Edit::Paint(NodeId(40), Cell::new(1, -1, 0)),
            Edit::SetBoundary(
                NodeId(30),
                Side::East,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Wall,
                },
            ),
            Edit::SetStart(Some(NodeId(10))),
        ])
        .expect("valid cardinal dungeon fixture")
}
