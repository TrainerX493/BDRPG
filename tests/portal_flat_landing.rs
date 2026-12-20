use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::layout::SurfaceRef;
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, Link, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::Cell;
use std::collections::BTreeMap;

#[test]
fn blocked_flat_portal_landing_leaves_start_available_for_the_clear_portal() {
    const START: NodeId = NodeId(29);
    const LOW_LANDING: NodeId = NodeId(8);
    const CEILING: NodeId = NodeId(113);
    const CLEAR_LANDING: NodeId = NodeId(72);
    const LOW_PORTAL: TransitionId = TransitionId(14);
    const CLEAR_PORTAL: TransitionId = TransitionId(35);

    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                elevation_mm: 250,
                body_width_mm: 500,
                body_height_mm: 1_800,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(START, Cell::new(-3, 2, 0)),
            Edit::Paint(LOW_LANDING, Cell::new(0, 4, 4)),
            Edit::Paint(CEILING, Cell::new(0, 4, 11)),
            Edit::Paint(CLEAR_LANDING, Cell::new(4, -3, 4)),
            Edit::AddTransition(Transition {
                id: LOW_PORTAL,
                from: START,
                to: LOW_LANDING,
                kind: TransitionKind::Portal,
            }),
            Edit::AddTransition(Transition {
                id: CLEAR_PORTAL,
                from: START,
                to: CLEAR_LANDING,
                kind: TransitionKind::Portal,
            }),
            Edit::SetStart(Some(START)),
        ])
        .expect("valid flat floors and two authored Portals from one Start")
        .compile();

    let low = LinkId::Transition(LOW_PORTAL);
    let clear = LinkId::Transition(CLEAR_PORTAL);
    assert_eq!(
        map.links(),
        &BTreeMap::from([
            (
                low,
                Link {
                    from: START,
                    to: LOW_LANDING,
                    travel: Travel::Transition(TransitionKind::Portal),
                },
            ),
            (
                clear,
                Link {
                    from: START,
                    to: CLEAR_LANDING,
                    travel: Travel::Transition(TransitionKind::Portal),
                },
            ),
        ])
    );

    // At the shared x/z centre of these two slabs, the feet would be at
    // 1.00 m and the head at 2.80 m. The slab at 2.75 m cuts that body.
    assert_eq!(map.standing_center(LOW_LANDING), Some([1.0, 1.0, 9.0]));
    assert_eq!(map.standing_center(CEILING), Some([1.0, 2.75, 9.0]));
    let obstruction = Obstruction::Surface(SurfaceRef::Floor(CEILING));
    assert_eq!(
        map.obstructed_floors(),
        &BTreeMap::from([(LOW_LANDING, obstruction)])
    );
    assert_eq!(map.traversal(low), Some(&Traversal::Blocked(obstruction)));
    assert_eq!(map.traversal(clear), Some(&Traversal::Portal));

    let mut preview = map.try_preview().expect("clear authored Start");
    assert_eq!(preview.current(), START);
    assert_eq!(
        map.standing_center(preview.current()),
        Some([-5.0, 0.0, 5.0])
    );
    assert_eq!(
        preview.try_follow(low, |_| true),
        Err(FollowError::Blocked(obstruction))
    );
    assert_eq!(preview.current(), START, "the low landing must not commit");

    // Use the same Preview, so the second departure depends on where the
    // first request actually left it. No reset or map change.
    assert_eq!(preview.try_follow(clear, |_| true), Ok(()));
    let arrived = preview.current();
    assert_eq!(arrived, CLEAR_LANDING);
    assert_eq!(map.standing_center(arrived), Some([9.0, 1.0, -5.0]));
}
