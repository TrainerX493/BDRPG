use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, Link, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation};
use std::collections::BTreeMap;

#[test]
fn flat_walk_reports_the_first_overhead_slab_in_each_direction() {
    const WEST: NodeId = NodeId(11);
    const EAST: NodeId = NodeId(23);
    const WEST_ROOF: SurfaceId = SurfaceId(43);
    const EAST_ROOF: SurfaceId = SurfaceId(7);
    const WEST_CENTRE: [f64; 3] = [1.0, 0.0, 1.0];
    const EAST_CENTRE: [f64; 3] = [3.0, 0.0, 1.0];

    let base = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                elevation_mm: 250,
                body_width_mm: 500,
                body_height_mm: 1_800,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Layout(LayoutEdit::SetSubdivisions(8)),
            Edit::Paint(WEST, Cell::new(0, 0, 0)),
            Edit::Paint(EAST, Cell::new(1, 0, 0)),
            Edit::SetStart(Some(WEST)),
        ])
        .expect("two clear, same-level neighbours");

    // At 250 mm per subgrid unit, both roofs lie inside the walk, outside
    // either standing footprint. Their ID order is fixed; contact order reverses.
    let roof = |id, x0, x1| {
        Edit::Layout(LayoutEdit::AddSurface(
            id,
            Surface {
                min: [x0, 2],
                max: [x1, 6],
                level: Elevation::from_level(6),
            },
        ))
    };
    let blocked = base
        .edited(&[roof(EAST_ROOF, 9, 10), roof(WEST_ROOF, 6, 7)])
        .expect("valid overhead rectangles")
        .compile();
    let clear = base.compile();

    let directions = [
        (WEST, EAST, WEST_CENTRE, EAST_CENTRE, WEST_ROOF),
        (EAST, WEST, EAST_CENTRE, WEST_CENTRE, EAST_ROOF),
    ];
    let expected_links = BTreeMap::from(directions.map(|(from, to, ..)| {
        (
            LinkId::Neighbor(from, to),
            Link {
                from,
                to,
                travel: Travel::Walk,
            },
        )
    }));
    assert_eq!(blocked.links(), &expected_links);
    assert_eq!(clear.links(), &expected_links);

    let mut clear_preview = clear.try_preview().expect("clear authored Start");
    for (from, to, from_centre, to_centre, first) in directions {
        let key = LinkId::Neighbor(from, to);
        for map in [&blocked, &clear] {
            let route = map.walk_route(key).expect("ordinary flat walk route");
            assert_eq!(route.points(), &[from_centre, to_centre], "{key:?}");
            assert_eq!(map.standing_center(from), Some(from_centre), "{key:?}");
        }

        let cause = Obstruction::Surface(SurfaceRef::Custom(first));
        assert_eq!(blocked.traversal(key), Some(&Traversal::Blocked(cause)));
        let mut refused = blocked
            .try_preview_at(from)
            .expect("stationary body clears both roofs at this endpoint");
        assert_eq!(refused.current(), from);
        assert_eq!(
            refused.try_follow(key, |_| true),
            Err(FollowError::Blocked(cause))
        );
        assert_eq!(refused.current(), from);

        assert_eq!(clear.traversal(key), Some(&Traversal::Walk));
        assert_eq!(clear_preview.current(), from);
        assert_eq!(clear_preview.try_follow(key, |_| true), Ok(()));
        assert_eq!(clear_preview.current(), to);
    }
}
