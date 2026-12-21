//! The authored #259 W600 fixture, shared by the integration and kernel unit tests.
use super::{Boundary, BoundaryId, BoundaryKind, Cell, Dimensions, Dungeon, Edit, NodeId, Side};

pub(super) fn authored() -> Dungeon {
    let west = NodeId(1);
    let east = NodeId(2);
    Dungeon::default()
        .edited(&[
            Edit::Paint(west, Cell::new(0, 0, 0)),
            Edit::Paint(east, Cell::new(1, 0, 0)),
            Edit::SetStart(Some(west)),
            Edit::SetDimensions(Dimensions {
                cell_mm: 2000,
                wall_height_mm: 3000,
                wall_thickness_mm: 600,
                elevation_mm: 250,
                door_width_mm: 1200,
                door_height_mm: 2200,
                step_mm: 250,
                eye_mm: 1650,
                body_height_mm: 1800,
                body_width_mm: 1500,
                tread_min_mm: 150,
            }),
            Edit::SetExteriorWalls(false),
            Edit::SetBoundary(
                east,
                Side::South,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Wall,
                },
            ),
        ])
        .expect("valid two-floor W600 fixture")
}
