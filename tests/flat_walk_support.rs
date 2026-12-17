use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{LinkId, Travel, Traversal};
use bdrpg::spatial::Cell;

#[test]
fn coplanar_walk_stays_on_both_floors_and_lands_at_the_destination() {
    const WEST: NodeId = NodeId(31);
    const EAST: NodeId = NodeId(47);
    const COLUMN: i32 = -7;
    const ROW: i32 = 11;
    const LEVEL: i16 = -3;
    const CELL_MM: u32 = 2_401;
    const BODY_WIDTH_MM: u32 = 1_201;
    const ELEVATION_MM: u32 = 251;

    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: CELL_MM,
                body_width_mm: BODY_WIDTH_MM,
                elevation_mm: ELEVATION_MM,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(WEST, Cell::new(COLUMN, ROW, LEVEL)),
            Edit::Paint(EAST, Cell::new(COLUMN + 1, ROW, LEVEL)),
        ])
        .expect("valid two-floor fixture")
        .compile();

    // Build the closed two-floor strip from the authored cells alone. In
    // doubled mm, the square body's half width is exactly BODY_WIDTH_MM.
    let tile = 2 * i64::from(CELL_MM);
    let half_body = i64::from(BODY_WIDTH_MM);
    let x0 = i64::from(COLUMN) * tile;
    let z0 = i64::from(ROW) * tile;
    let metres = |doubled_mm: i64| doubled_mm as f64 / 2_000.0;
    let plane = metres(2 * i64::from(LEVEL) * i64::from(ELEVATION_MM));
    let allowed_x = metres(x0 + half_body)..=metres(x0 + 2 * tile - half_body);
    let allowed_z = metres(z0 + half_body)..=metres(z0 + tile - half_body);
    let seam = metres(x0 + tile);
    let west_feet = [metres(x0 + tile / 2), plane, metres(z0 + tile / 2)];
    let east_feet = [metres(x0 + tile + tile / 2), plane, west_feet[2]];

    for (from, to, start, end) in [
        (WEST, EAST, west_feet, east_feet),
        (EAST, WEST, east_feet, west_feet),
    ] {
        let id = LinkId::Neighbor(from, to);
        assert_eq!(map.traversal(id), Some(&Traversal::Walk));
        assert_eq!(map.standing_center(from), Some(start));
        assert_eq!(map.standing_center(to), Some(end));

        let mut preview = map.try_preview_at(from).expect("start is admissible");
        let mut permits = 0;
        preview
            .try_follow(id, |link| {
                assert_eq!((link.from, link.to, link.travel), (from, to, Travel::Walk));
                permits += 1;
                true
            })
            .expect("ordinary supported walk is allowed");
        assert_eq!(permits, 1);
        assert_eq!(preview.current(), to);
        assert_eq!(
            map.try_preview_at(to)
                .expect("arrival is admissible")
                .current(),
            to
        );

        let route = map.walk_route(id).expect("compiled walk has a foot route");
        let points = route.points();
        assert_eq!(points.first(), Some(&start));
        assert_eq!(points.last(), Some(&end));

        // The strip inset by half a body on each side is convex. If both
        // vertices of each linear segment lie in it on the plane, the entire
        // square footprint stays supported throughout that segment.
        let mut crosses_seam = false;
        for (index, leg) in points.windows(2).enumerate() {
            for &[x, y, z] in leg {
                assert_eq!(
                    y, plane,
                    "foot leaves support plane on {id:?} segment {index}"
                );
                assert!(
                    allowed_x.contains(&x) && allowed_z.contains(&z),
                    "footprint leaves the authored strip on {id:?} segment {index}"
                );
            }
            let (a, b) = (leg[0][0], leg[1][0]);
            crosses_seam |= (a.min(b)..=a.max(b)).contains(&seam);
        }
        assert!(
            crosses_seam,
            "the positive route must cross the shared line"
        );
    }
}
