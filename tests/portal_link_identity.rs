use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, Link, LinkId, Travel, Traversal};
use bdrpg::spatial::Cell;
use std::collections::BTreeMap;

#[test]
fn portal_selection_keeps_the_full_width_transition_id() {
    const START: NodeId = NodeId(23);
    const FIRST_LANDING: NodeId = NodeId(7);
    const SECOND_LANDING: NodeId = NodeId(61);
    // Both IDs are live; they differ above the low 32 bits.
    const FIRST_PORTAL: TransitionId = TransitionId(19);
    const SECOND_PORTAL: TransitionId = TransitionId(4_294_967_315);

    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                elevation_mm: 250,
                body_width_mm: 500,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(START, Cell::new(-4, 0, 0)),
            Edit::Paint(FIRST_LANDING, Cell::new(0, 4, 4)),
            Edit::Paint(SECOND_LANDING, Cell::new(4, -4, 8)),
            Edit::AddTransition(Transition {
                id: FIRST_PORTAL,
                from: START,
                to: FIRST_LANDING,
                kind: TransitionKind::Portal,
            }),
            Edit::AddTransition(Transition {
                id: SECOND_PORTAL,
                from: START,
                to: SECOND_LANDING,
                kind: TransitionKind::Portal,
            }),
            Edit::SetStart(Some(START)),
        ])
        .expect("valid authored start and two distinct portals")
        .compile();

    let first = LinkId::Transition(FIRST_PORTAL);
    let second = LinkId::Transition(SECOND_PORTAL);
    assert_eq!(
        map.links(),
        &BTreeMap::from([
            (
                first,
                Link {
                    from: START,
                    to: FIRST_LANDING,
                    travel: Travel::Transition(TransitionKind::Portal),
                },
            ),
            (
                second,
                Link {
                    from: START,
                    to: SECOND_LANDING,
                    travel: Travel::Transition(TransitionKind::Portal),
                },
            ),
        ])
    );

    // Each independent Preview begins at the same authored Start.
    for (key, landing, centre) in [
        (first, FIRST_LANDING, [1.0, 1.0, 9.0]),
        (second, SECOND_LANDING, [9.0, 2.0, -7.0]),
    ] {
        assert_eq!(map.traversal(key), Some(&Traversal::Portal), "{key:?}");
        let mut preview = map.try_preview().expect("clear authored Start");
        assert_eq!(preview.current(), START);
        assert!(preview.follow(key), "{key:?} should commit");
        let arrived = preview.current();
        assert_eq!(arrived, landing, "{key:?}");
        assert_eq!(map.standing_center(arrived), Some(centre), "{key:?}");
    }
}

#[test]
fn missing_full_width_portal_id_preserves_preview_position() {
    const START: NodeId = NodeId(23);
    const LANDING: NodeId = NodeId(7);
    const STORED: TransitionId = TransitionId(19);
    // Same low 32 bits as STORED, but this full ID is not authored.
    const MISSING: TransitionId = TransitionId(4_294_967_315);

    assert_eq!(MISSING.0 & u64::from(u32::MAX), STORED.0);
    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                elevation_mm: 250,
                body_width_mm: 500,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(START, Cell::new(-4, 0, 0)),
            Edit::Paint(LANDING, Cell::new(0, 4, 4)),
            Edit::AddTransition(Transition {
                id: STORED,
                from: START,
                to: LANDING,
                kind: TransitionKind::Portal,
            }),
            Edit::SetStart(Some(START)),
        ])
        .expect("valid authored start and one portal")
        .compile();

    let stored = LinkId::Transition(STORED);
    let missing = LinkId::Transition(MISSING);
    assert_eq!(
        map.links(),
        &BTreeMap::from([(
            stored,
            Link {
                from: START,
                to: LANDING,
                travel: Travel::Transition(TransitionKind::Portal),
            },
        )])
    );
    assert_eq!(map.traversal(stored), Some(&Traversal::Portal));

    let mut preview = map.try_preview().expect("clear authored Start");
    assert_eq!(preview.current(), START);
    assert_eq!(
        preview.try_follow(missing, |_| true),
        Err(FollowError::MissingLink(missing))
    );
    let stayed = preview.current();
    assert_eq!(stayed, START);
    assert_eq!(map.standing_center(stayed), Some([-7.0, 0.0, 1.0]));

    // The stored Portal still commits on the same Preview, without a reset.
    assert_eq!(preview.try_follow(stored, |_| true), Ok(()));
    let arrived = preview.current();
    assert_eq!(arrived, LANDING);
    assert_eq!(map.standing_center(arrived), Some([1.0, 1.0, 9.0]));
}
