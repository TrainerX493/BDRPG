use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::Obstruction;
use bdrpg::spatial::{Cell, Side};

#[test]
fn flat_standing_pose_and_clearance_at_one_authored_wall() {
    const FLOOR: NodeId = NodeId(17);
    const WALL: BoundaryId = BoundaryId(43);
    const X: i32 = -2;
    const Z: i32 = 3;
    const LEVEL: i16 = 2;
    const CELL_MM: u32 = 2_000;
    const ELEVATION_MM: u32 = 250;
    const WALL_MM: u32 = 800;

    // The authored slab supports the whole footprint at its own flat level:
    // each body is strictly inside the tile, with its feet at that height.
    // The compiler exposes pose and obstruction, not a separate support verdict.
    let length = i64::from(CELL_MM);
    let center = [
        i64::from(X) * length + length / 2,
        i64::from(LEVEL) * i64::from(ELEVATION_MM),
        i64::from(Z) * length + length / 2,
    ];
    let expected_pose = center.map(|mm| mm as f64 / 1000.0);
    let east = i64::from(X) + 1;
    let z = i64::from(Z);
    let expected_wall_endpoints = [[east, z], [east, z + 1]];
    let wall_inner_x = east * length - i64::from(WALL_MM) / 2;

    // Same wall and tile in both cases: a 350 mm gap or a 250 mm overlap.
    // Neither verdict depends on a just-touching wall boundary.
    for (body_width_mm, wall_overlap_mm) in [(500, -350), (1_700, 250)] {
        let half_width = i64::from(body_width_mm) / 2;
        assert!(0 < half_width && half_width < length / 2);
        assert_eq!(center[0] + half_width - wall_inner_x, wall_overlap_mm);

        let compiled = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    cell_mm: CELL_MM,
                    elevation_mm: ELEVATION_MM,
                    wall_thickness_mm: WALL_MM,
                    body_width_mm,
                    ..Dimensions::default()
                }),
                Edit::SetExteriorWalls(false),
                Edit::Paint(FLOOR, Cell::new(X, Z, LEVEL)),
                Edit::SetBoundary(
                    FLOOR,
                    Side::East,
                    Boundary {
                        id: WALL,
                        kind: BoundaryKind::Wall,
                    },
                ),
            ])
            .expect("valid single-floor fixture")
            .compile();

        assert_eq!(compiled.standing_center(FLOOR), Some(expected_pose));
        let obstructions = compiled.obstructed_floors();
        if wall_overlap_mm < 0 {
            assert!(obstructions.is_empty(), "{obstructions:?}");
        } else {
            assert_eq!(obstructions.len(), 1, "{obstructions:?}");
            let Some(&Obstruction::AuthoredBoundary(edge, id)) = obstructions.get(&FLOOR) else {
                panic!("expected the authored wall to obstruct standing: {obstructions:?}");
            };
            assert_eq!(id, WALL);
            assert_eq!(edge.endpoints(), expected_wall_endpoints);
            assert_eq!(edge.level().tenths(), i32::from(LEVEL) * 10);
        }
    }
}

#[test]
fn separated_flat_standing_queries_keep_authored_wall_sources() {
    const NORTH_TILE: NodeId = NodeId(61);
    const WEST_TILE: NodeId = NodeId(83);
    const NORTH_CELL: [i32; 2] = [-19, 11];
    const WEST_CELL: [i32; 2] = [23, -37];
    // Equal low 32 bits, distinct authored IDs.
    const NORTH_WALL: BoundaryId = BoundaryId(0x1_0000_002b);
    const WEST_WALL: BoundaryId = BoundaryId(0x2_0000_002b);
    const LEVEL: i16 = -3;
    const CELL_MM: u32 = 2_401;
    const ELEVATION_MM: u32 = 251;
    const WALL_MM: u32 = 701;

    let [nx, nz] = NORTH_CELL.map(i64::from);
    let [wx, wz] = WEST_CELL.map(i64::from);
    let north = ([[nx, nz], [nx + 1, nz]], NORTH_WALL);
    let west = ([[wx, wz], [wx, wz + 1]], WEST_WALL);
    let length = i64::from(CELL_MM);
    let elevation_tenths = i32::from(LEVEL) * 10;

    // These tiles are 42 columns and 48 rows apart. Neither is a cardinal
    // neighbor of the other, and each Wall spans only one edge of its tile.
    // Margins are in doubled millimeters: 249.5 mm clear or 200.5 mm overlap.
    for (body_width_mm, add_west_wall, overlap_mm2) in
        [(1_201, true, -499), (2_101, true, 401), (2_101, false, 401)]
    {
        assert_eq!(
            i64::from(body_width_mm) + i64::from(WALL_MM) - length,
            overlap_mm2
        );
        let mut edits = vec![
            Edit::SetDimensions(Dimensions {
                cell_mm: CELL_MM,
                elevation_mm: ELEVATION_MM,
                wall_thickness_mm: WALL_MM,
                body_width_mm,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(NORTH_TILE, Cell::new(NORTH_CELL[0], NORTH_CELL[1], LEVEL)),
            Edit::Paint(WEST_TILE, Cell::new(WEST_CELL[0], WEST_CELL[1], LEVEL)),
            Edit::SetBoundary(
                NORTH_TILE,
                Side::North,
                Boundary {
                    id: NORTH_WALL,
                    kind: BoundaryKind::Wall,
                },
            ),
        ];
        if add_west_wall {
            edits.push(Edit::SetBoundary(
                WEST_TILE,
                Side::West,
                Boundary {
                    id: WEST_WALL,
                    kind: BoundaryKind::Wall,
                },
            ));
        }

        let compiled = Dungeon::default()
            .edited(&edits)
            .expect("valid separated flat-floor fixture")
            .compile();
        let expected = [
            (NORTH_TILE, [nx, nz], (overlap_mm2 > 0).then_some(north)),
            (
                WEST_TILE,
                [wx, wz],
                (overlap_mm2 > 0 && add_west_wall).then_some(west),
            ),
        ];
        let blocked = compiled.obstructed_floors();
        assert_eq!(
            blocked.len(),
            expected
                .iter()
                .filter(|(_, _, wall)| wall.is_some())
                .count(),
            "width {body_width_mm}, west wall {add_west_wall}: {blocked:?}"
        );
        for (tile, [x, z], wall) in expected {
            // Integer doubled coordinates retain the half millimeter of odd cells.
            let pose = [
                (2 * x + 1) * length,
                2 * i64::from(LEVEL) * i64::from(ELEVATION_MM),
                (2 * z + 1) * length,
            ]
            .map(|mm2| mm2 as f64 / 2_000.0);
            assert_eq!(compiled.standing_center(tile), Some(pose));

            let observed = blocked.get(&tile).map(|cause| match *cause {
                Obstruction::AuthoredBoundary(edge, id) => {
                    (edge.endpoints(), edge.level().tenths(), id)
                }
                other => panic!("expected an authored Wall for {tile:?}, found {other:?}"),
            });
            assert_eq!(
                observed,
                wall.map(|(edge, id)| (edge, elevation_tenths, id)),
                "{tile:?}, width {body_width_mm}, west wall {add_west_wall}"
            );
        }
    }
}
