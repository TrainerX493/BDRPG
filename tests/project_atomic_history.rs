#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{Dungeon, Edit, EditOutcome, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::project::Project;
use bdrpg::spatial::Cell;

#[test]
fn valid_net_zero_dimension_batch_preserves_pending_redo() {
    let original = Dimensions {
        wall_height_mm: 3_000,
        door_height_mm: 2_200,
        ..Dimensions::default()
    };
    let transient = Dimensions {
        wall_height_mm: 3_375,
        ..original
    };
    let retained = Dimensions {
        wall_height_mm: 3_860,
        ..original
    };
    let seed = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(original),
            Edit::Paint(NodeId(13), Cell::new(1, 2, 0)),
        ])
        .unwrap();
    let mut project = Project::default();
    let map = project.add_map("Atomic edit".into(), seed.clone()).unwrap();

    assert_eq!(
        project
            .edit_map_with_outcome(map, &[Edit::SetDimensions(retained)])
            .unwrap(),
        EditOutcome::Changed
    );
    let future = project.maps()[&map].dungeon().clone();
    assert_eq!(future.dimensions(), retained);

    assert!(project.undo_map(map));
    assert_eq!(project.maps()[&map].dungeon(), &seed);
    assert!(!project.maps()[&map].can_undo());
    assert!(project.maps()[&map].can_redo());

    assert_eq!(
        project
            .edit_map_with_outcome(
                map,
                &[
                    Edit::SetDimensions(transient),
                    Edit::SetDimensions(original)
                ],
            )
            .unwrap(),
        EditOutcome::Unchanged
    );
    assert_eq!(project.maps()[&map].dungeon(), &seed);
    assert!(!project.maps()[&map].can_undo());
    assert!(project.maps()[&map].can_redo());

    assert!(project.redo_map(map));
    assert_eq!(project.maps()[&map].dungeon(), &future);
    assert!(project.maps()[&map].can_undo());
    assert!(!project.maps()[&map].can_redo());
}
