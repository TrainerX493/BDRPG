use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, Link, LinkId, Travel, Traversal};
use bdrpg::spatial::Cell;
use std::collections::BTreeMap;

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

#[test]
fn ordinary_flat_walk_rejects_reverse_link_from_the_wrong_origin() {
    // These IDs remain distinct as u64 but would round to the same
    // binary64 number. Their numeric order opposes west-to-east travel.
    const WEST: NodeId = NodeId((1_u64 << 53) + 4);
    const EAST: NodeId = NodeId((1_u64 << 53) + 3);
    const WEST_FEET: [f64; 3] = [-3.0, 0.0, 9.0];
    const EAST_FEET: [f64; 3] = [-1.0, 0.0, 9.0];

    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                body_width_mm: 500,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(EAST, Cell::new(-1, 4, 0)),
            Edit::Paint(WEST, Cell::new(-2, 4, 0)),
        ])
        .expect("valid ordinary two-floor fixture")
        .compile();
    let forward = LinkId::Neighbor(WEST, EAST);
    let reverse = LinkId::Neighbor(EAST, WEST);
    for (id, from, to, feet) in [
        (forward, WEST, EAST, [WEST_FEET, EAST_FEET]),
        (reverse, EAST, WEST, [EAST_FEET, WEST_FEET]),
    ] {
        let link = map.links().get(&id).expect("both directed links exist");
        assert_eq!((link.from, link.to, link.travel), (from, to, Travel::Walk));
        assert_eq!(map.traversal(id), Some(&Traversal::Walk));
        assert_eq!(
            map.walk_route(id).expect("ordinary route").points(),
            feet.as_slice()
        );
    }

    let mut preview = map.try_preview_at(WEST).expect("west is admissible");
    let mut wrong_origin_callbacks = 0;
    assert_eq!(
        preview.try_follow(reverse, |_| {
            wrong_origin_callbacks += 1;
            true
        }),
        Err(FollowError::WrongOrigin)
    );
    assert_eq!(wrong_origin_callbacks, 0);
    assert_eq!(preview.current(), WEST);

    let mut permitted_link = None;
    preview
        .try_follow(forward, |link| {
            permitted_link = Some((link.from, link.to, link.travel));
            true
        })
        .expect("the correctly addressed clear walk succeeds");
    assert_eq!(permitted_link, Some((WEST, EAST, Travel::Walk)));
    assert_eq!(preview.current(), EAST);
}

#[test]
fn ordinary_flat_walk_round_trip_reaches_each_standing_center() {
    const HOME: NodeId = NodeId(82);
    const AWAY: NodeId = NodeId(41);
    const LEVEL: i16 = -3;

    // The feet are the midpoints of authored 2,401 mm squares at -753 mm.
    // The last pair shifts the north/south walk one row so it crosses z = 0.
    for (case, [home, away], [home_feet, away_feet]) in [
        (
            "east/west",
            [Cell::new(-2, 4, LEVEL), Cell::new(-1, 4, LEVEL)],
            [[-3.6015, -0.753, 10.8045], [-1.2005, -0.753, 10.8045]],
        ),
        (
            "south/north",
            [Cell::new(4, -2, LEVEL), Cell::new(4, -1, LEVEL)],
            [[10.8045, -0.753, -3.6015], [10.8045, -0.753, -1.2005]],
        ),
        (
            "south/north across zero",
            [Cell::new(4, -1, LEVEL), Cell::new(4, 0, LEVEL)],
            [[10.8045, -0.753, -1.2005], [10.8045, -0.753, 1.2005]],
        ),
    ] {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    cell_mm: 2_401,
                    body_width_mm: 1_201,
                    elevation_mm: 251,
                    ..Dimensions::default()
                }),
                Edit::SetExteriorWalls(false),
                Edit::Paint(HOME, home),
                Edit::Paint(AWAY, away),
            ])
            .expect("valid ordinary two-floor fixture")
            .compile();

        // Keep the same Preview for the return; do not restart it at AWAY.
        let mut preview = map.try_preview_at(HOME).expect("home is admissible");
        for (from, to, start, end) in [
            (HOME, AWAY, home_feet, away_feet),
            (AWAY, HOME, away_feet, home_feet),
        ] {
            let id = LinkId::Neighbor(from, to);
            assert_eq!(map.traversal(id), Some(&Traversal::Walk), "{case} {id:?}");
            let route = map.walk_route(id).expect("ordinary walk has a foot route");
            assert_eq!(route.points().first(), Some(&start), "{case} {id:?}");
            assert_eq!(route.points().last(), Some(&end), "{case} {id:?}");

            let mut permitted = None;
            preview
                .try_follow(id, |link| {
                    permitted = Some((link.from, link.to, link.travel));
                    true
                })
                .unwrap_or_else(|err| panic!("{case} {id:?} refused: {err:?}"));
            assert_eq!(permitted, Some((from, to, Travel::Walk)), "{case} {id:?}");
            let arrived = preview.current();
            assert_eq!(arrived, to, "{case} {id:?}");
            assert_eq!(map.standing_center(arrived), Some(end), "{case} {id:?}");
            assert_eq!(map.try_preview_at(arrived).err(), None, "{case} {id:?}");
        }
    }
}

#[test]
fn four_way_flat_corner_requires_two_walks() {
    const ENTRY: NodeId = NodeId(37);
    const CORNER: NodeId = NodeId(11);
    const EXIT: NodeId = NodeId(73);
    const LEVEL: i16 = -3;

    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                body_width_mm: 500,
                elevation_mm: 250,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(EXIT, Cell::new(-3, 1, LEVEL)),
            Edit::Paint(ENTRY, Cell::new(-4, 2, LEVEL)),
            Edit::Paint(CORNER, Cell::new(-3, 2, LEVEL)),
        ])
        .expect("three valid ordinary flat floors")
        .compile();

    // Two shared edges in this authored L; entry and exit touch only at
    // a vertex. Expect the complete directed graph, not just a link count.
    let expected: BTreeMap<_, _> = [
        (ENTRY, CORNER),
        (CORNER, ENTRY),
        (CORNER, EXIT),
        (EXIT, CORNER),
    ]
    .into_iter()
    .map(|(from, to)| {
        (
            LinkId::Neighbor(from, to),
            Link {
                from,
                to,
                travel: Travel::Walk,
            },
        )
    })
    .collect();
    assert_eq!(map.links(), &expected, "only the two shared edges link");

    let clear_walks: BTreeMap<_, _> = expected.keys().map(|&id| (id, Traversal::Walk)).collect();
    assert_eq!(map.traversals(), &clear_walks, "all four walks are clear");

    // These authored cells have no direct diagonal link on today's four-way
    // grid. This is a missing link, not a blocked walk or a rule for future
    // angled or diagonal links. Keep this Preview for both moves.
    let mut preview = map.try_preview_at(ENTRY).expect("entry is admissible");
    let diagonal = LinkId::Neighbor(ENTRY, EXIT);
    assert!(
        map.walk_route(diagonal).is_none(),
        "missing link has no walk route"
    );
    assert_eq!(
        preview.try_follow(diagonal, |link| panic!(
            "absent link reached the caller: {link:?}"
        )),
        Err(FollowError::MissingLink(diagonal))
    );
    assert_eq!(preview.current(), ENTRY);

    // Independent midpoints of the authored 2 m squares at -0.75 m.
    let entry = [-7.0, -0.75, 5.0];
    let corner = [-5.0, -0.75, 5.0];
    let exit = [-5.0, -0.75, 3.0];
    for (from, to, start, end) in [(ENTRY, CORNER, entry, corner), (CORNER, EXIT, corner, exit)] {
        let id = LinkId::Neighbor(from, to);
        let route = map.walk_route(id).expect("ordinary walk has a foot route");
        assert_eq!(route.points().first(), Some(&start), "{id:?}");
        assert_eq!(route.points().last(), Some(&end), "{id:?}");

        assert_eq!(preview.current(), from, "{id:?}");
        assert_eq!(preview.try_follow(id, |_| true), Ok(()), "{id:?}");
        let arrived = preview.current();
        assert_eq!(arrived, to, "{id:?}");
        assert_eq!(map.standing_center(arrived), Some(end), "{id:?}");
        assert_eq!(map.obstructed_floors().get(&arrived), None, "{id:?}");
    }
}
