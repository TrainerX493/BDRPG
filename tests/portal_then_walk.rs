use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{Link, LinkId, Travel, Traversal};
use bdrpg::spatial::Cell;
use std::collections::BTreeMap;

#[test]
fn cross_elevation_portal_then_walk_reaches_expected_landings() {
    const START: NodeId = NodeId(23);
    const LANDING: NodeId = NodeId(7);
    const EXIT: NodeId = NodeId(61);
    const PORTAL: TransitionId = TransitionId(19);

    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                elevation_mm: 250,
                body_width_mm: 500,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(START, Cell::new(-2, 1, 0)),
            Edit::Paint(LANDING, Cell::new(3, -2, 4)),
            Edit::Paint(EXIT, Cell::new(4, -2, 4)),
            Edit::AddTransition(Transition {
                id: PORTAL,
                from: START,
                to: LANDING,
                kind: TransitionKind::Portal,
            }),
            Edit::SetStart(Some(START)),
        ])
        .expect("valid authored portal and flat landing wing")
        .compile();

    let portal = LinkId::Transition(PORTAL);
    let walk = LinkId::Neighbor(LANDING, EXIT);
    // The authored transition is one-way. Only the two wing cells share
    // a cardinal edge, so only their Walk has a reciprocal link.
    let expected_links = BTreeMap::from([
        (
            portal,
            Link {
                from: START,
                to: LANDING,
                travel: Travel::Transition(TransitionKind::Portal),
            },
        ),
        (
            walk,
            Link {
                from: LANDING,
                to: EXIT,
                travel: Travel::Walk,
            },
        ),
        (
            LinkId::Neighbor(EXIT, LANDING),
            Link {
                from: EXIT,
                to: LANDING,
                travel: Travel::Walk,
            },
        ),
    ]);
    assert_eq!(map.links(), &expected_links);

    let mut preview = map.try_preview().expect("clear authored Start");
    assert_eq!(preview.current(), START);
    assert_eq!(map.standing_center(START), Some([-3.0, 0.0, 3.0]));
    // One Preview commits both steps. Centre literals follow from the
    // authored 2 m grid and 0.25 m levels, not from a compiled readback.
    for (link, verdict, expected_id, expected_center) in [
        (portal, Traversal::Portal, LANDING, [7.0, 1.0, -3.0]),
        (walk, Traversal::Walk, EXIT, [9.0, 1.0, -3.0]),
    ] {
        assert_eq!(map.traversal(link), Some(&verdict), "{link:?}");
        assert!(preview.follow(link), "{link:?} should commit");
        let arrived = preview.current();
        assert_eq!(arrived, expected_id, "{link:?}");
        assert_eq!(
            map.standing_center(arrived),
            Some(expected_center),
            "{link:?}"
        );
        // A separate standing query does not move or replace the Preview
        // that just committed the step.
        assert_eq!(
            map.try_preview_at(arrived)
                .map(|standing| standing.current()),
            Ok(expected_id),
            "{link:?} landing should admit standing"
        );
    }
}
