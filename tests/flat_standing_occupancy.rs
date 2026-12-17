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
