// A vestibule opens east into the archive. A one-way return portal skips the long route.
use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::spatial::{Cell, Side};

pub fn map() -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), Cell::new(0, 1, 0)),
            Edit::Paint(NodeId(2), Cell::new(1, 1, 0)),
            Edit::Paint(NodeId(3), Cell::new(2, 1, 0)),
            Edit::Paint(NodeId(4), Cell::new(1, 0, 0)),
            Edit::Paint(NodeId(5), Cell::new(2, 0, 0)),
            Edit::SetBoundary(
                NodeId(1),
                Side::East,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::AddTransition(Transition {
                id: TransitionId(1),
                from: NodeId(5),
                to: NodeId(1),
                kind: TransitionKind::Portal,
            }),
            Edit::SetStart(Some(NodeId(1))),
        ])
        .expect("valid door and shortcut fixture")
}
