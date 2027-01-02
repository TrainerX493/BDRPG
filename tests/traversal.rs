use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, Link, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};

#[path = "../fixtures/explicit_perimeter.rs"]
mod explicit_perimeter;
#[path = "common/w600.rs"]
mod w600;

const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const EDGE: LinkId = LinkId::Neighbor(A, B);

fn pair(from: Cell, to: Cell) -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(A, from),
            Edit::Paint(B, to),
            Edit::SetStart(Some(A)),
        ])
        .unwrap()
}

fn boundary(kind: BoundaryKind) -> Boundary {
    Boundary {
        id: BoundaryId(1),
        kind,
    }
}

// Exact tenths of a millimeter from the public, meter-scaled compiled geometry.
fn block_top_mm10(block: &bdrpg::navigation::Block) -> i64 {
    (block.max[1] * 10_000.0).round() as i64
}

fn ticks(x: i32, z: i32, level: i32) -> Cell {
    Cell {
        x,
        z,
        level: Elevation::from_tenths(level).unwrap(),
    }
}

#[test]
fn authored_wall_cap_uses_the_lowest_qualifying_incident_floor() {
    // Each case starts with the same one authored edge. Levels are saved ticks;
    // with default dimensions a tick is 25 mm.
    for (extra, expected) in [
        (vec![], 120),
        (vec![(0, 0, -1), (0, 1, 1), (1, 1, 2)], 120),
        (vec![(1, 0, 70)], 120),
        (vec![(1, 0, 70), (1, 0, 71), (1, 0, 90)], 71),
        (vec![(0, 0, 70), (1, 0, 71)], 70),
        (vec![(0, 0, 71)], 71),
        (vec![(0, 0, 90), (1, 0, 80)], 80),
        (vec![(1, 0, 0), (1, 0, 1), (0, 0, 80)], 1),
        (vec![(1, 0, 0), (0, 0, 1)], 1),
        (vec![(1, 0, 121), (0, 0, 121)], 120),
    ] {
        let owner = ticks(0, 0, 0);
        let mut edits = vec![Edit::Paint(A, owner)];
        // IDs and insertion order do not select the roof. In particular, the
        // farther roof in a stack may have the lower ID.
        edits.extend(
            extra
                .iter()
                .rev()
                .zip(2..)
                .map(|(&(x, z, level), id)| Edit::Paint(NodeId(id), ticks(x, z, level))),
        );
        edits.push(Edit::SetBoundary(
            A,
            Side::East,
            boundary(BoundaryKind::Wall),
        ));
        let dungeon = Dungeon::default().edited(&edits).unwrap();
        for graph_limit in [0, 250, 3000] {
            let compiled = dungeon.compile_with_ordinary_step_mm(graph_limit);
            let wall = &compiled.boundaries()[0];
            assert_eq!(
                (wall.edge, wall.boundary),
                (owner.edge(Side::East), boundary(BoundaryKind::Wall))
            );
            assert_eq!(wall.blocks.len(), 1);
            assert_eq!(wall.blocks[0].min[1], 0.0);
            assert_eq!(
                block_top_mm10(&wall.blocks[0]),
                i64::from(expected) * 250,
                "extra={extra:?}, graph limit={graph_limit}"
            );
            assert_eq!(compiled.boundaries().len(), 1);
        }
    }
}

#[test]
fn shared_wall_cap_is_independent_of_which_floor_authored_it() {
    let left = ticks(-2, -3, -10);
    for side in Side::ALL {
        let right = left.neighbor(side).unwrap();
        let below = pair(left, right)
            .edited(&[
                Edit::Paint(
                    NodeId(3),
                    Cell {
                        level: Elevation::from_tenths(80).unwrap(),
                        ..left
                    },
                ),
                Edit::Paint(
                    NodeId(4),
                    Cell {
                        level: Elevation::from_tenths(30).unwrap(),
                        ..right
                    },
                ),
            ])
            .unwrap();
        let a = below
            .edited(&[Edit::SetBoundary(A, side, boundary(BoundaryKind::Wall))])
            .unwrap()
            .compile();
        let b = below
            .edited(&[Edit::SetBoundary(
                B,
                side.opposite(),
                boundary(BoundaryKind::Wall),
            )])
            .unwrap()
            .compile();
        assert_eq!(a.boundaries(), b.boundaries());
        assert_eq!(a.boundaries()[0].edge, left.edge(side));
        assert_eq!(block_top_mm10(&a.boundaries()[0].blocks[0]), 30 * 250);
    }
}

#[test]
fn wall_cap_ignores_custom_surfaces_and_keeps_nominal_dimensions() {
    let dims = Dimensions {
        elevation_mm: 137,
        wall_height_mm: 2000,
        ..Dimensions::default()
    };
    // Change only valid dimensions: door opening height must remain below
    // nominal height, even though this fixture paints a Wall rather than Door.
    let dims = Dimensions {
        door_height_mm: 1800,
        ..dims
    };
    let owner = ticks(0, 0, -10);
    let base = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(dims),
            Edit::Paint(A, owner),
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(1),
                Surface {
                    min: [0, 0],
                    max: [4, 4],
                    level: Elevation::from_tenths(-9).unwrap(),
                },
            )),
            Edit::SetBoundary(A, Side::East, boundary(BoundaryKind::Wall)),
        ])
        .unwrap();
    let nominal = base.compile();
    assert_eq!(
        block_top_mm10(&nominal.boundaries()[0].blocks[0]),
        -10 * 137 + 20_000
    );
    let capped = base.edited(&[Edit::Paint(B, ticks(0, 0, -8))]).unwrap();
    assert_eq!(capped.dimensions(), dims);
    assert_eq!(
        block_top_mm10(&capped.compile().boundaries()[0].blocks[0]),
        -8 * 137
    );
}

#[test]
fn capped_wall_handles_extreme_cells_and_signed_elevations() {
    for (x, z, side) in [
        (i32::MIN, 0, Side::West),
        (i32::MAX, 0, Side::East),
        (0, i32::MIN, Side::North),
        (0, i32::MAX, Side::South),
    ] {
        for (base, top) in [
            (Elevation::MIN_TENTHS, Elevation::MIN_TENTHS + 1),
            (Elevation::MAX_TENTHS - 1, Elevation::MAX_TENTHS),
        ] {
            let owner = ticks(x, z, base);
            let compiled = Dungeon::default()
                .edited(&[
                    Edit::Paint(A, owner),
                    Edit::Paint(B, ticks(x, z, top)),
                    Edit::SetBoundary(A, side, boundary(BoundaryKind::Wall)),
                ])
                .unwrap()
                .compile();
            let wall = &compiled.boundaries()[0];
            assert_eq!(wall.edge, owner.edge(side));
            assert_eq!(block_top_mm10(&wall.blocks[0]), i64::from(top) * 250);
            assert_eq!(
                (wall.blocks[0].min[1] * 10_000.0).round() as i64,
                i64::from(base) * 250
            );
        }
    }
}

#[test]
fn door_uses_the_wall_cap_without_new_lintel_or_opening_geometry() {
    // The level door's nominal lintel begins at 88 ticks. A qualifying
    // ordinary floor at exactly that height must not create a zero-height bar.
    for (roof, parts) in [(70, 2), (88, 2), (89, 3), (120, 3)] {
        let base = pair(ticks(0, 0, 0), ticks(1, 0, 0))
            .edited(&[
                Edit::Paint(NodeId(3), ticks(0, 0, roof)),
                Edit::SetBoundary(A, Side::East, boundary(BoundaryKind::Door)),
            ])
            .unwrap();
        let compiled = base.compile();
        let frame = &compiled.boundaries()[0];
        assert_eq!(frame.boundary, boundary(BoundaryKind::Door));
        assert_eq!(frame.blocks.len(), parts);
        for block in &frame.blocks {
            assert_eq!(block_top_mm10(block), i64::from(roof) * 250);
        }
        if parts == 3 {
            assert_eq!(frame.blocks[2].min[1], 2.2);
        }
        let opening = base.edited(&[Edit::Open(A, Side::East)]).unwrap().compile();
        assert_eq!(
            opening.boundaries()[0].boundary,
            boundary(BoundaryKind::Opening)
        );
        assert!(opening.boundaries()[0].blocks.is_empty());
    }
}

#[test]
fn a_capped_lower_wall_still_blocks_an_asymmetric_upper_link() {
    let lower = ticks(0, 0, 0);
    let from = ticks(1, 0, 30);
    let to = ticks(0, 0, 90);
    let base = pair(from, to)
        .edited(&[
            Edit::Paint(NodeId(3), lower),
            Edit::SetBoundary(NodeId(3), Side::East, boundary(BoundaryKind::Wall)),
        ])
        .unwrap();
    let compiled = base.compile();
    let wall = &compiled.boundaries()[0];
    assert_eq!(block_top_mm10(&wall.blocks[0]), 90 * 250);
    let cause = Obstruction::AuthoredBoundary(lower.edge(Side::East), BoundaryId(1));
    for id in [EDGE, LinkId::Neighbor(B, A)] {
        assert_eq!(compiled.links()[&id].travel, Travel::Walk);
        assert_eq!(compiled.traversal(id), Some(&Traversal::Blocked(cause)));
    }
    let opened = base
        .edited(&[Edit::Open(NodeId(3), Side::East)])
        .unwrap()
        .compile();
    assert_eq!(opened.traversal(EDGE), Some(&Traversal::Walk));
    assert_eq!(
        opened.traversal(LinkId::Neighbor(B, A)),
        Some(&Traversal::Walk)
    );
}

#[test]
fn upper_walk_crosses_lower_wall_only_when_clear() {
    let lower = Cell::new(0, 0, 0);
    let cause = Obstruction::AuthoredBoundary(lower.edge(Side::East), BoundaryId(1));
    let back = LinkId::Neighbor(B, A);
    // These two original level walks now clear the wall: its supporting
    // column supplies the upper floor (1 m and the nominal 3 m respectively).
    for level in [4, 12] {
        let map = pair(Cell::new(0, 0, level), Cell::new(1, 0, level))
            .edited(&[
                Edit::Paint(NodeId(3), lower),
                Edit::SetBoundary(NodeId(3), Side::East, boundary(BoundaryKind::Wall)),
            ])
            .unwrap()
            .compile();
        assert_eq!(
            map.boundaries()[0].blocks[0].max[1],
            f64::from(level) * 0.25
        );
        for id in [EDGE, back] {
            assert_eq!(map.links()[&id].travel, Travel::Walk);
            assert_eq!(map.traversal(id), Some(&Traversal::Walk));
        }
        assert_eq!(map.traversals().len(), map.links().len());
        for &id in map.links().keys() {
            assert_eq!(map.traversals().get(&id), map.traversal(id));
        }
        let mut player = map.try_preview().unwrap();
        assert!(player.follow(EDGE));
        assert!(player.follow(back));
    }

    // The opposing 0.30 floor does not cap this wall; the own-column
    // 0.90 floor does. The step still intersects the shorter wall.
    let from = Cell {
        level: Elevation::from_tenths(30).unwrap(),
        ..Cell::new(1, 0, 0)
    };
    let to = Cell {
        level: Elevation::from_tenths(90).unwrap(),
        ..lower
    };
    let map = pair(from, to)
        .edited(&[
            Edit::Paint(NodeId(3), lower),
            Edit::SetBoundary(NodeId(3), Side::East, boundary(BoundaryKind::Wall)),
        ])
        .unwrap()
        .compile();
    assert_eq!(map.boundaries()[0].blocks[0].max[1], 2.25);
    assert_eq!(map.traversals().len(), map.links().len());
    for &id in map.links().keys() {
        assert_eq!(map.traversals().get(&id), map.traversal(id));
    }
    for (id, start) in [(EDGE, A), (back, B)] {
        assert_eq!(map.links()[&id].travel, Travel::Walk);
        assert_eq!(map.traversal(id), Some(&Traversal::Blocked(cause)));
        let mut player = map.try_preview_at(start).expect("standing is clear");
        assert_eq!(
            player.try_follow(id, |_| panic!("physical check precedes permission")),
            Err(FollowError::Blocked(cause))
        );
        assert_eq!(player.current(), start);
    }
}

#[test]
fn a_floor_can_be_obstructed_without_a_start_or_link_on_it() {
    let roof = NodeId(3);
    let map = pair(Cell::new(0, 0, 0), Cell::new(3, -1, 0))
        .edited(&[Edit::Paint(roof, Cell::new(3, -1, 7))])
        .unwrap();
    let blocked = map.compile();
    assert!(blocked.links().is_empty());
    let cause = Obstruction::Surface(SurfaceRef::Floor(roof));
    assert_eq!(blocked.obstructed_floors().len(), 1);
    assert_eq!(blocked.obstructed_floors()[&B], cause);
    assert_eq!(
        blocked.try_preview_at(B).err(),
        Some(FollowError::Blocked(cause))
    );
    assert_eq!(
        blocked.try_preview_at(NodeId(4)).err(),
        Some(FollowError::MissingStart)
    );
    assert_eq!(blocked.try_preview_at(roof).unwrap().current(), roof);
    assert_eq!(blocked.try_preview().unwrap().current(), A);
    let clear = map
        .edited(&[Edit::Move(roof, Cell::new(3, -1, 8))])
        .unwrap();
    assert!(clear.compile().obstructed_floors().is_empty());
}

#[test]
fn custom_and_cardinal_overhead_surfaces_are_physical() {
    let base = pair(Cell::new(0, 0, 0), Cell::new(1, 0, 0));
    let custom = SurfaceId(1);
    let roof = |level| {
        Edit::Layout(LayoutEdit::AddSurface(
            custom,
            Surface {
                min: [3, 1],
                max: [5, 3],
                level: Elevation::from_level(level),
            },
        ))
    };
    let obstructed = base.edited(&[roof(7)]).unwrap().compile();
    assert_eq!(
        obstructed.traversal(EDGE),
        Some(&Traversal::Blocked(Obstruction::Surface(
            SurfaceRef::Custom(custom)
        )))
    );
    assert!(obstructed.try_preview().is_ok());
    let clear = base.edited(&[roof(8)]).unwrap().compile();
    assert!(clear.try_preview().unwrap().follow(EDGE));
    let cardinal = base
        .edited(&[Edit::Paint(NodeId(3), Cell::new(0, 0, 7))])
        .unwrap()
        .compile();
    assert!(matches!(
        cardinal.try_preview(),
        Err(FollowError::Blocked(Obstruction::Surface(
            SurfaceRef::Floor(NodeId(3))
        )))
    ));
}

#[test]
fn doorway_uses_configured_geometry_and_separate_runtime_permission() {
    let base = pair(Cell::new(0, 0, 0), Cell::new(1, 0, 0))
        .edited(&[Edit::SetBoundary(
            A,
            Side::East,
            boundary(BoundaryKind::Door),
        )])
        .unwrap();
    let normal = base.compile();
    let blocks = &normal.boundaries()[0].blocks;
    assert_eq!(blocks[0].min, [1.9, 0.0, 0.0]);
    assert_eq!(blocks[0].max, [2.1, 3.0, 0.4]);
    assert_eq!(blocks[2].min, [1.9, 2.2, 0.4]);
    assert_eq!(blocks[2].max, [2.1, 3.0, 1.6]);
    let mut player = normal.try_preview().unwrap();
    assert_eq!(
        player.try_follow(EDGE, |link| link.travel != Travel::Door(BoundaryId(1))),
        Err(FollowError::Denied)
    );
    assert_eq!(player.current(), A);
    assert!(player.follow(EDGE));

    let custom = Dimensions {
        cell_mm: 3000,
        wall_height_mm: 2600,
        wall_thickness_mm: 300,
        door_width_mm: 500,
        door_height_mm: 1800,
        ..Dimensions::default()
    };
    let exact = base
        .edited(&[Edit::SetDimensions(custom)])
        .unwrap()
        .compile();
    assert_eq!(exact.boundaries()[0].blocks[2].min, [2.85, 1.8, 1.25]);
    assert_eq!(exact.boundaries()[0].blocks[2].max, [3.15, 2.6, 1.75]);
    assert_eq!(exact.traversal(EDGE), Some(&Traversal::Walk));
    for dims in [
        Dimensions {
            door_width_mm: 499,
            ..custom
        },
        Dimensions {
            door_height_mm: 1799,
            ..custom
        },
    ] {
        let map = base.edited(&[Edit::SetDimensions(dims)]).unwrap().compile();
        assert!(matches!(
            map.traversal(EDGE),
            Some(Traversal::Blocked(Obstruction::AuthoredBoundary(
                _,
                BoundaryId(1)
            )))
        ));
    }
}

#[test]
fn ordinary_lower_exterior_wall_can_be_opened() {
    let lower = Cell::new(0, 0, 0);
    let edge = lower.edge(Side::East);
    let from = Cell {
        level: Elevation::from_tenths(30).unwrap(),
        ..Cell::new(1, 0, 0)
    };
    let to = Cell {
        level: Elevation::from_tenths(90).unwrap(),
        ..lower
    };
    let base = pair(from, to)
        .edited(&[
            Edit::Paint(NodeId(3), lower),
            Edit::SetExteriorWalls(true),
            Edit::SetBoundary(NodeId(3), Side::East, boundary(BoundaryKind::Wall)),
        ])
        .unwrap();
    assert!(base.exterior_walls());
    let walled = base.compile();
    let wall = &walled.boundaries()[0];
    assert_eq!(
        (wall.edge, wall.boundary),
        (edge, boundary(BoundaryKind::Wall))
    );
    assert_eq!(wall.blocks[0].min[0], 1.9);
    assert_eq!(wall.blocks[0].max[1], 2.25);
    let back = LinkId::Neighbor(B, A);
    for id in [EDGE, back] {
        assert_eq!(walled.links()[&id].travel, Travel::Walk);
        assert_eq!(
            walled.traversal(id),
            Some(&Traversal::Blocked(Obstruction::AuthoredBoundary(
                edge,
                BoundaryId(1)
            )))
        );
    }
    let opened = base.edited(&[Edit::Open(NodeId(3), Side::East)]).unwrap();
    assert!(opened.exterior_walls());
    assert_eq!(opened.boundaries()[&edge], boundary(BoundaryKind::Opening));
    let open = opened.compile();
    assert_eq!(
        open.boundaries()[0].boundary,
        boundary(BoundaryKind::Opening)
    );
    assert!(open.boundaries()[0].blocks.is_empty());
    let mut player = open.try_preview().unwrap();
    assert!(player.follow(EDGE));
    assert!(player.follow(back));
}

/// A 0.30-to-0.90 step meets a slab at x=1.25 m, then the wall at x=1.65 m.
/// On the initial horizontal leg the head is at 2.55 m; the slab is at 2 m
/// and the capped wall ends at 2.25 m. Both are real obstructions, despite
/// compile inserting the wall before the slab.
#[test]
fn a_blocked_walk_reports_the_obstruction_it_meets_first() {
    let lower = Cell::new(1, 0, 0);
    let slab = SurfaceId(1);
    let from = Cell {
        level: Elevation::from_tenths(30).unwrap(),
        ..Cell::new(0, 0, 0)
    };
    let to = Cell {
        level: Elevation::from_tenths(90).unwrap(),
        ..lower
    };
    let base = pair(from, to)
        .edited(&[Edit::Paint(NodeId(3), lower)])
        .unwrap();
    let wall = Edit::SetBoundary(NodeId(3), Side::West, boundary(BoundaryKind::Wall));
    let roof = Edit::Layout(LayoutEdit::AddSurface(
        slab,
        Surface {
            min: [3, 0],
            max: [5, 4],
            level: Elevation::from_tenths(80).unwrap(),
        },
    ));
    let wall_cause = Obstruction::AuthoredBoundary(lower.edge(Side::West), BoundaryId(1));
    let slab_cause = Obstruction::Surface(SurfaceRef::Custom(slab));
    let clear = base.compile();
    assert_eq!(clear.traversal(EDGE), Some(&Traversal::Walk));
    for (edits, expected) in [
        (vec![wall.clone()], wall_cause),
        (vec![roof.clone()], slab_cause),
        (vec![wall, roof], slab_cause),
    ] {
        let map = base.edited(&edits).unwrap().compile();
        assert_eq!(map.links()[&EDGE].travel, Travel::Walk);
        assert!(map.try_preview_at(B).is_ok(), "arrival standing is clear");
        let mut player = map.try_preview().expect("start standing is clear");
        assert_eq!(map.traversal(EDGE), Some(&Traversal::Blocked(expected)));
        assert_eq!(
            player.try_follow(EDGE, |_| panic!("physical check precedes permission")),
            Err(FollowError::Blocked(expected))
        );
        assert_eq!(player.current(), A);
    }
}

#[test]
fn eligible_lower_face_without_wall_does_not_hide_the_roof() {
    let lower = Cell::new(0, 0, 0);
    let bottom = NodeId(3);
    let edge = lower.edge(Side::East);
    let slab = SurfaceId(1);
    let base = pair(Cell::new(0, 0, 4), Cell::new(1, 0, 4))
        .edited(&[Edit::Paint(bottom, lower), Edit::SetExteriorWalls(true)])
        .unwrap();
    let map = base.compile();
    for id in [LinkId::Neighbor(bottom, B), LinkId::Neighbor(B, bottom)] {
        assert!(map.links().contains_key(&id));
    }
    // A graph limit controls links, not authored geometry. Neither compile can
    // invent a wall on a genuinely absent boundary even with Auto Wall enabled.
    assert!(base
        .compile_with_ordinary_step_mm(250)
        .boundaries()
        .is_empty());
    assert!(map.boundaries().iter().all(|b| b.edge != edge));
    assert_eq!(map.traversal(EDGE), Some(&Traversal::Walk));
    assert!(map.try_preview().unwrap().follow(EDGE));

    let roofed = base
        .edited(&[Edit::Layout(LayoutEdit::AddSurface(
            slab,
            Surface {
                min: [3, 0],
                max: [5, 4],
                level: Elevation::from_level(9),
            },
        ))])
        .unwrap()
        .compile();
    assert!(roofed.boundaries().iter().all(|b| b.edge != edge));
    assert_eq!(
        roofed.traversal(EDGE),
        Some(&Traversal::Blocked(Obstruction::Surface(
            SurfaceRef::Custom(slab)
        )))
    );
}

#[test]
fn a_portal_bypasses_the_walls_between_its_floors_but_not_a_blocked_arrival() {
    let portal = LinkId::Transition(TransitionId(1));
    let base = pair(Cell::new(0, 0, 0), Cell::new(1, 0, 4))
        .edited(&[Edit::AddTransition(Transition {
            id: TransitionId(1),
            from: A,
            to: B,
            kind: TransitionKind::Portal,
        })])
        .unwrap();
    let walled = base
        .edited(&[Edit::SetBoundary(
            A,
            Side::East,
            boundary(BoundaryKind::Wall),
        )])
        .unwrap()
        .compile();
    assert!(walled.try_preview().unwrap().follow(portal));

    let blocked_arrival = base
        .edited(&[Edit::Paint(NodeId(3), Cell::new(1, 0, 6))])
        .unwrap()
        .compile();
    assert_eq!(
        blocked_arrival.traversal(portal),
        Some(&Traversal::Blocked(Obstruction::Surface(
            SurfaceRef::Floor(NodeId(3))
        )))
    );
}

#[test]
fn dimensions_reject_unbounded_or_zero_lengths() {
    use bdrpg::metrics::MAX_DIMENSION_MM;
    let base = Dimensions::default();
    let too_long = MAX_DIMENSION_MM + 1;
    for dims in [
        Dimensions {
            wall_height_mm: too_long,
            ..base
        },
        Dimensions {
            elevation_mm: too_long,
            ..base
        },
        Dimensions {
            step_mm: too_long,
            ..base
        },
        Dimensions { step_mm: 0, ..base },
        Dimensions {
            body_height_mm: too_long,
            ..base
        },
        Dimensions {
            elevation_mm: u32::MAX,
            step_mm: 1,
            ..base
        },
    ] {
        assert!(dims.validate().is_err(), "{dims:?}");
        assert!(matches!(
            Dungeon::default().edited(&[Edit::SetDimensions(dims)]),
            Err(bdrpg::dungeon::EditError::InvalidDimensions(_))
        ));
    }
    assert!(Dimensions {
        elevation_mm: MAX_DIMENSION_MM,
        ..base
    }
    .validate()
    .is_ok());
}

#[test]
fn lower_wall_blocks_an_upper_walk_at_extreme_cells() {
    for (x, z) in [(i32::MIN, i32::MIN), (i32::MAX - 1, i32::MAX)] {
        let lower = Cell::new(x, z, 0);
        let cause = Obstruction::AuthoredBoundary(lower.edge(Side::East), BoundaryId(1));
        let back = LinkId::Neighbor(B, A);
        for level in [4, 12] {
            let map = pair(Cell::new(x, z, level), Cell::new(x + 1, z, level))
                .edited(&[
                    Edit::Paint(NodeId(3), lower),
                    Edit::SetBoundary(NodeId(3), Side::East, boundary(BoundaryKind::Wall)),
                ])
                .unwrap()
                .compile();
            for id in [EDGE, back] {
                assert_eq!(
                    map.traversal(id),
                    Some(&Traversal::Walk),
                    "{lower:?} at {level}"
                );
            }
        }

        let from = Cell {
            level: Elevation::from_tenths(30).unwrap(),
            ..Cell::new(x + 1, z, 0)
        };
        let to = Cell {
            level: Elevation::from_tenths(90).unwrap(),
            ..lower
        };
        let map = pair(from, to)
            .edited(&[
                Edit::Paint(NodeId(3), lower),
                Edit::SetBoundary(NodeId(3), Side::East, boundary(BoundaryKind::Wall)),
            ])
            .unwrap()
            .compile();
        assert_eq!(map.boundaries()[0].blocks[0].max[1], 2.25);
        for id in [EDGE, back] {
            assert_eq!(map.links()[&id].travel, Travel::Walk);
            assert_eq!(
                map.traversal(id),
                Some(&Traversal::Blocked(cause)),
                "{lower:?} {id:?}"
            );
        }
    }
}

#[test]
fn a_slab_beside_a_walk_grazes_at_exactly_half_the_body_width() {
    // One subgrid unit is 1 mm; the walk runs along x at z = 1000 mm.
    let slab = SurfaceId(1);
    let beside = |near_z| {
        pair(Cell::new(0, 0, 0), Cell::new(1, 0, 0))
            .edited(&[
                Edit::Layout(LayoutEdit::SetSubdivisions(2000)),
                Edit::Layout(LayoutEdit::AddSurface(
                    slab,
                    Surface {
                        min: [0, near_z],
                        max: [4000, 2000],
                        level: Elevation::from_level(4),
                    },
                )),
            ])
            .unwrap()
            .compile()
            .traversal(EDGE)
            .copied()
    };
    let half = i64::from(Dimensions::default().body_width_mm / 2);
    assert_eq!(beside(1000 + half), Some(Traversal::Walk));
    assert_eq!(
        beside(1000 + half - 1),
        Some(Traversal::Blocked(Obstruction::Surface(
            SurfaceRef::Custom(slab)
        )))
    );
}

#[test]
fn a_fractional_custom_surface_allows_exact_grazing_arrival_standing_and_return() {
    #[derive(Debug, PartialEq)]
    struct Walk {
        start: NodeId,
        outbound: (Result<(), FollowError>, NodeId),
        back: Option<(Result<(), FollowError>, NodeId)>,
        permit_calls: Vec<Link>,
    }

    #[derive(Debug, PartialEq)]
    struct Observation {
        centers: [Option<[f64; 3]>; 2],
        links: [Option<Link>; 2],
        traversals: [Option<Traversal>; 2],
        stand_at_b: Result<NodeId, FollowError>,
        start_at_b: Result<Result<NodeId, FollowError>, EditError>,
        walk: Result<Walk, FollowError>,
    }

    let surface = SurfaceId(1);
    let reverse = LinkId::Neighbor(B, A);
    let directions = [EDGE, reverse];
    let variants = [
        ("origin", 0_i32, false),
        ("two cells east", 2, false),
        ("X/Z transpose", 0, true),
        ("distant", 1_500_000_000, false),
    ];

    // B's footprint ends at 1920 mm relative to its near edge.
    // On the 66-subdivision lattice, the slab's x=44 face is exactly there.
    let observed = variants.map(|(placement, b, transpose)| {
        let orient = |[x, z]: [i64; 2]| if transpose { [z, x] } else { [x, z] };
        let cell = |x| {
            if transpose {
                Cell::new(0, x, 0)
            } else {
                Cell::new(x, 0, 0)
            }
        };
        let base = Dungeon::default().edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_880,
                body_width_mm: 960,
                body_height_mm: 1_800,
                elevation_mm: 250,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Layout(LayoutEdit::SetSubdivisions(66)),
            Edit::Paint(A, cell(b - 1)),
            Edit::Paint(B, cell(b)),
            Edit::SetStart(Some(A)),
        ]);
        let start = i64::from(b) * 66;
        let far_foot = i64::from(b) * 2_880 + 1_920;
        let rows = [("overlap", 43), ("touch", 44), ("clear", 45)].map(|(label, min_x)| {
            let result = base
                .as_ref()
                .map_err(|error| *error)
                .and_then(|base| {
                    base.edited(&[Edit::Layout(LayoutEdit::AddSurface(
                        surface,
                        Surface {
                            min: orient([start + min_x, 0]),
                            max: orient([start + 66, 66]),
                            level: Elevation::from_level(1),
                        },
                    ))])
                })
                .map(|dungeon| {
                    let map = dungeon.compile();
                    let stand_at_b = map.try_preview_at(B).map(|preview| preview.current());
                    let start_at_b = dungeon.edited(&[Edit::SetStart(Some(B))]).map(|copy| {
                        copy.compile()
                            .try_preview()
                            .map(|preview| preview.current())
                    });
                    let walk = map.try_preview().map(|mut preview| {
                        let start = preview.current();
                        let mut permit_calls = Vec::new();
                        let mut permit = |link: &Link| {
                            permit_calls.push(*link);
                            true
                        };
                        let result = preview.try_follow(EDGE, &mut permit);
                        let outbound = (result, preview.current());
                        // Still attempt the actual return if either fresh standing check failed.
                        let back = result.is_ok().then(|| {
                            let result = preview.try_follow(reverse, &mut permit);
                            (result, preview.current())
                        });
                        Walk {
                            start,
                            outbound,
                            back,
                            permit_calls,
                        }
                    });
                    Observation {
                        centers: [A, B].map(|id| map.standing_center(id)),
                        links: directions.map(|id| map.links().get(&id).copied()),
                        traversals: directions.map(|id| map.traversal(id).copied()),
                        stand_at_b,
                        start_at_b,
                        walk,
                    }
                });
            // Exact gap numerator in mm over 66, independent of the compiler.
            (
                label,
                min_x,
                (start + min_x) * 2_880 - far_foot * 66,
                result,
            )
        });
        (placement, rows)
    });

    let [forward_link, back_link] = [(A, B), (B, A)].map(|(from, to)| Link {
        from,
        to,
        travel: Travel::Walk,
    });
    let cause = Obstruction::Surface(SurfaceRef::Custom(surface));
    let blocked = FollowError::Blocked(cause);
    let expected = variants.map(|(placement, b, transpose)| {
        let centers = [b - 1, b].map(|x| {
            let center = (i64::from(x) * 2_880 + 1_440) as f64 / 1_000.0;
            Some(if transpose {
                [1.44, 0.0, center]
            } else {
                [center, 0.0, 1.44]
            })
        });
        let row = |space| -> Result<Observation, EditError> {
            let (traversal, stand, outbound, back, permit_calls) = if space {
                (
                    Traversal::Walk,
                    Ok(B),
                    (Ok(()), B),
                    Some((Ok(()), A)),
                    vec![forward_link, back_link],
                )
            } else {
                (
                    Traversal::Blocked(cause),
                    Err(blocked),
                    (Err(blocked), A),
                    None,
                    vec![],
                )
            };
            Ok(Observation {
                centers,
                links: [Some(forward_link), Some(back_link)],
                traversals: [Some(traversal); 2],
                stand_at_b: stand,
                start_at_b: Ok(stand),
                walk: Ok(Walk {
                    start: A,
                    outbound,
                    back,
                    permit_calls,
                }),
            })
        };
        (
            placement,
            [
                ("overlap", 43, -2_880, row(false)),
                ("touch", 44, 0, row(true)),
                ("clear", 45, 2_880, row(true)),
            ],
        )
    });
    assert_eq!(
        observed, expected,
        "all three authored faces per placement (gap in mm over 66), observed before checking",
    );
}

#[test]
fn an_aligned_custom_surface_keeps_the_earlier_overhead_floor_first() {
    let overhead = NodeId(3);
    let surface = SurfaceId(1);
    let base = pair(Cell::new(-6, 0, 0), Cell::new(-5, 0, 0))
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_880,
                body_width_mm: 960,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Layout(LayoutEdit::SetSubdivisions(66)),
            Edit::Paint(overhead, Cell::new(-5, 0, 4)),
        ])
        .unwrap();
    let duplicate = base
        .edited(&[Edit::Layout(LayoutEdit::AddSurface(
            surface,
            Surface {
                // Both X edges are aligned with the overhead floor, so both must be
                // at -14400 mm. -330 * (2880 / 66) rounds toward zero: with only the
                // floor there, the duplicate would be hit first.
                min: [-330, 0],
                max: [-264, 66],
                level: Elevation::from_level(4),
            },
        ))])
        .unwrap();
    let cause = Obstruction::Surface(SurfaceRef::Floor(overhead));
    for authored in [base, duplicate] {
        let map = authored.compile();
        assert_eq!(map.links()[&EDGE].travel, Travel::Walk);
        assert_eq!(map.traversal(EDGE), Some(&Traversal::Blocked(cause)));
        let mut preview = map.try_preview().expect("A is clear");
        let mut calls = 0;
        let outcome = preview.try_follow(EDGE, |_| {
            calls += 1;
            true
        });
        assert_eq!(
            (outcome, calls, preview.current()),
            (Err(FollowError::Blocked(cause)), 0, A)
        );
    }
}

/// The next Tile Space has a low roof and, on one side, a wall thick enough to be in the way.
/// Both begin at its near edge, so the body meets them at once, and walls come first. Tried
/// with 4 subdivisions and with three numbers whose size is rounded, close to the middle and
/// near both ends of the largest map.
#[test]
fn a_wall_and_a_roof_on_one_tile_edge_tie_with_rounded_subdivisions() {
    let dimensions = Dimensions {
        wall_thickness_mm: 1600,
        ..Dimensions::default()
    };
    // At 7, the edges are at 14 and 16 m, where an error in the last digit survives adding half
    // the body's width. At 2 m that rounds it away. Near the ends, the distance in millimeters
    // times 480 is past 2^50, where doubles are too coarse for some corners inside a Tile
    // Space, but not for its edges.
    for at in [7, 2_147_483_640, -2_147_483_640] {
        let from = Cell::new(at, at, 0);
        // An edge worked out from the rounded size of a subdivision is too far from the middle
        // with 30 and 480 and, but for the one at 14 m, too close to it with 38. So on every
        // side, one of them puts the roof before the wall.
        for subdivisions in [4, 30, 38, 480] {
            for side in Side::ALL {
                let to = from.neighbor(side).unwrap();
                let flank = match side {
                    Side::North | Side::South => Side::West,
                    Side::East | Side::West => Side::North,
                };
                // Under the head, and out of reach for a step.
                let level = Elevation::from_tenths(71).unwrap();
                let s = i64::from(subdivisions);
                let min = [i64::from(to.x) * s, i64::from(to.z) * s];
                let surface = Surface {
                    min,
                    max: min.map(|v| v + s),
                    level,
                };
                for roof in [
                    Edit::Paint(NodeId(3), Cell { level, ..to }),
                    Edit::Layout(LayoutEdit::AddSurface(SurfaceId(1), surface)),
                ] {
                    let map = pair(from, to)
                        .edited(&[
                            Edit::SetDimensions(dimensions),
                            Edit::Layout(LayoutEdit::SetSubdivisions(subdivisions)),
                            Edit::SetBoundary(B, flank, boundary(BoundaryKind::Wall)),
                            roof.clone(),
                        ])
                        .unwrap()
                        .compile();
                    let wall = Obstruction::AuthoredBoundary(to.edge(flank), BoundaryId(1));
                    assert_eq!(
                        map.traversal(EDGE),
                        Some(&Traversal::Blocked(wall)),
                        "{at} {subdivisions} {side:?} {roof:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_custom_surface_that_only_touches_the_body_leaves_a_fractional_walk_clear() {
    let map = pair(Cell::new(-1, 0, 0), Cell::new(0, 0, 0))
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_880,
                body_width_mm: 960,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Layout(LayoutEdit::SetSubdivisions(66)),
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(1),
                Surface {
                    min: [-66, 44],
                    max: [264, 66],
                    level: Elevation::from_level(7),
                },
            )),
        ])
        .unwrap()
        .compile();
    assert_eq!(map.traversal(EDGE), Some(&Traversal::Walk));
    assert!(map.try_preview_at(B).is_ok());
    let mut preview = map.try_preview().unwrap();
    assert_eq!(preview.try_follow(EDGE, |_| true), Ok(()));
    assert_eq!(preview.current(), B);
}

#[test]
fn floors_within_the_step_allowance_link_both_ways_and_walk() {
    let foot = Cell::new(0, 0, 0);
    for side in Side::ALL {
        for rise in [1, -1] {
            let mut next = foot.neighbor(side).unwrap();
            next.level = Elevation::from_level(rise);
            let map = pair(foot, next).compile_with_ordinary_step_mm(250);
            for link in [EDGE, LinkId::Neighbor(B, A)] {
                assert_eq!(map.links()[&link].travel, Travel::Walk, "{side:?} {rise}");
                assert_eq!(
                    map.traversal(link),
                    Some(&Traversal::Walk),
                    "{side:?} {rise}"
                );
            }
            let mut player = map.try_preview().unwrap();
            assert!(player.follow(EDGE) && player.follow(LinkId::Neighbor(B, A)));
            next.level = Elevation::from_level(2 * rise);
            assert!(
                pair(foot, next)
                    .compile_with_ordinary_step_mm(250)
                    .links()
                    .is_empty(),
                "{side:?} {rise}"
            );
        }
    }
}

#[test]
fn a_custom_step_allowance_changes_which_neighbours_link() {
    let linked = |step_mm, rise| {
        pair(Cell::new(0, 0, 0), Cell::new(1, 0, rise))
            .edited(&[Edit::SetDimensions(Dimensions {
                step_mm,
                ..Dimensions::default()
            })])
            .unwrap()
            .compile_with_ordinary_step_mm(step_mm)
            .traversal(EDGE)
            .copied()
    };
    assert_eq!(linked(249, 1), None);
    assert_eq!(linked(250, 1), Some(Traversal::Walk));
    assert_eq!(linked(499, 2), None);
    assert_eq!(linked(500, 2), Some(Traversal::Walk));
    assert_eq!(linked(500, -2), Some(Traversal::Walk));
}

#[test]
fn ordinary_admission_uses_exact_toolbar_ticks_not_the_stored_step_size() {
    assert_eq!(Dimensions::default().step_mm, 250);
    let dims = Dimensions {
        elevation_mm: 251,
        step_mm: 249,
        ..Dimensions::default()
    };
    let low = Cell::new(0, 0, 0);
    for delta in [70, 71, -70, -71] {
        let high = Cell {
            level: Elevation::from_tenths(delta).unwrap(),
            ..Cell::new(1, 0, 0)
        };
        let dungeon = pair(low, high)
            .edited(&[Edit::SetDimensions(dims)])
            .unwrap();
        let native = dungeon.compile();
        let admitted = delta == 70 || delta == -70;
        assert_eq!(native.allows_ordinary_step(low.level, high.level), admitted);
        assert_eq!(native.ordinary_rise_exceeded(A, Side::East), !admitted);
        assert_eq!(native.ordinary_rise_exceeded(B, Side::West), !admitted);
        assert!(!native.ordinary_rise_exceeded(A, Side::West));
        for id in [EDGE, LinkId::Neighbor(B, A)] {
            assert_eq!(
                native.traversal(id),
                admitted.then_some(&Traversal::Walk),
                "{delta} {id:?}"
            );
        }
        let lower = dungeon.compile_with_ordinary_step_mm(dims.step_mm);
        assert!(lower.links().is_empty());
        assert!(lower.ordinary_rise_exceeded(A, Side::East));
        assert!(lower.ordinary_rise_exceeded(B, Side::West));
        assert_eq!(native.dimensions(), dims);
        assert_eq!(lower.dimensions(), dims);
    }
}

#[test]
fn boundaries_on_either_face_of_a_step_follow_level_edge_rules() {
    let step = pair(Cell::new(0, 0, 0), Cell::new(1, 0, 1));
    let faces = [(A, Side::East), (B, Side::West)];
    let both = [EDGE, LinkId::Neighbor(B, A)];
    let with = |edits: &[Edit]| step.edited(edits).unwrap().compile();
    let set = |(node, side): (NodeId, Side), id, kind| {
        Edit::SetBoundary(
            node,
            side,
            Boundary {
                id: BoundaryId(id),
                kind,
            },
        )
    };
    for face in faces {
        let walled = with(&[set(face, 1, BoundaryKind::Wall)]);
        assert!(walled.links().is_empty(), "{face:?}");
        for (kind, travel) in [
            (BoundaryKind::Door, Travel::Door(BoundaryId(1))),
            (BoundaryKind::Opening, Travel::Walk),
        ] {
            let map = with(&[set(face, 1, kind)]);
            for link in both {
                assert_eq!(map.links()[&link].travel, travel, "{face:?} {kind:?}");
                assert_eq!(
                    map.traversal(link),
                    Some(&Traversal::Walk),
                    "{face:?} {kind:?}"
                );
            }
        }
    }
    let opened_and_walled = with(&[
        set(faces[0], 1, BoundaryKind::Opening),
        set(faces[1], 2, BoundaryKind::Wall),
    ]);
    assert!(opened_and_walled.links().is_empty());
    let opened_and_doored = with(&[
        set(faces[0], 1, BoundaryKind::Opening),
        set(faces[1], 2, BoundaryKind::Door),
    ]);
    for link in both {
        assert_eq!(
            opened_and_doored.links()[&link].travel,
            Travel::Door(BoundaryId(2))
        );
    }
    let two_doors = with(&[
        set(faces[1], 2, BoundaryKind::Door),
        set(faces[0], 3, BoundaryKind::Door),
    ]);
    for link in both {
        assert_eq!(two_doors.links()[&link].travel, Travel::Door(BoundaryId(3)));
    }
}

/// A slab over the last half meter before the riser: the body clears it standing below
/// (head at 1.8 m) but not after rising 0.25 m, unless the slab is one level higher.
#[test]
fn a_step_needs_headroom_where_it_rises() {
    let ceiling = SurfaceRef::Custom(SurfaceId(1));
    for (level, expected) in [
        (8, Traversal::Blocked(Obstruction::Surface(ceiling))),
        (9, Traversal::Walk),
    ] {
        let map = pair(Cell::new(0, 0, 0), Cell::new(1, 0, 1))
            .edited(&[Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(1),
                Surface {
                    min: [3, 0],
                    max: [4, 4],
                    level: Elevation::from_level(level),
                },
            ))])
            .unwrap()
            .compile();
        assert!(map.try_preview().is_ok());
        for link in [EDGE, LinkId::Neighbor(B, A)] {
            assert_eq!(map.traversal(link), Some(&expected), "{level} {link:?}");
        }
    }
}

#[test]
fn explicit_perimeter_remains_identical_when_compiled_or_toggled() {
    let (a, b, c) = (Cell::new(0, 0, 0), Cell::new(1, 0, 1), Cell::new(0, 1, 8));
    let raw = pair(a, b)
        .edited(&[Edit::Paint(NodeId(3), c), Edit::SetExteriorWalls(true)])
        .unwrap();
    assert!(raw.compile().boundaries().is_empty());
    let base = explicit_perimeter::with_perimeter(&raw, 70);
    let mut expected = vec![
        a.edge(Side::North),
        a.edge(Side::West),
        a.edge(Side::South),
        b.edge(Side::North),
        b.edge(Side::East),
        b.edge(Side::South),
        c.edge(Side::North),
        c.edge(Side::East),
        c.edge(Side::South),
        c.edge(Side::West),
    ];
    expected.sort();
    let edges = |map: &Dungeon| {
        map.compile()
            .boundaries()
            .iter()
            .map(|b| b.edge)
            .collect::<Vec<_>>()
    };
    assert_eq!(edges(&base), expected);
    let off = base.edited(&[Edit::SetExteriorWalls(false)]).unwrap();
    assert_eq!(off.boundaries(), base.boundaries());
    assert_eq!(off.compile(), base.compile());
    let wall = Boundary {
        id: base.next_boundary_id().unwrap(),
        kind: BoundaryKind::Wall,
    };
    let walled = base
        .edited(&[Edit::SetBoundary(A, Side::East, wall)])
        .unwrap();
    assert!(walled.compile().links().is_empty());
    expected.push(a.edge(Side::East));
    expected.sort();
    assert_eq!(edges(&walled), expected);
}

/// Two floors 0.25 m apart beside A: the lower one is under the upper one's slab.
#[test]
fn stacked_candidates_each_get_their_own_link_and_verdict() {
    let c = NodeId(3);
    let map = pair(Cell::new(0, 0, 0), Cell::new(1, 0, 0))
        .edited(&[Edit::Paint(c, Cell::new(1, 0, 1))])
        .unwrap()
        .compile();
    assert_eq!(
        map.traversal(EDGE),
        Some(&Traversal::Blocked(Obstruction::Surface(
            SurfaceRef::Floor(c)
        )))
    );
    assert_eq!(
        map.traversal(LinkId::Neighbor(A, c)),
        Some(&Traversal::Walk)
    );
    assert_eq!(
        map.traversal(LinkId::Neighbor(c, A)),
        Some(&Traversal::Walk)
    );
}

#[test]
fn steps_link_at_extreme_cells_levels_and_allowances() {
    let (min, max) = (i32::MIN, i32::MAX);
    let (low, high) = (i16::MIN, i16::MAX);
    let tall = Dimensions {
        elevation_mm: 1,
        step_mm: 100_000,
        ..Dimensions::default()
    };
    for (dims, from, to) in [
        (
            Dimensions::default(),
            Cell::new(min, min, low),
            Cell::new(min + 1, min, low + 1),
        ),
        (
            Dimensions::default(),
            Cell::new(max, max - 1, high - 1),
            Cell::new(max, max, high),
        ),
        (tall, Cell::new(0, 0, low), Cell::new(1, 0, high)),
    ] {
        let map = pair(from, to)
            .edited(&[Edit::SetDimensions(dims)])
            .unwrap()
            .compile_with_ordinary_step_mm(dims.step_mm);
        for link in [EDGE, LinkId::Neighbor(B, A)] {
            assert_eq!(
                map.traversal(link),
                Some(&Traversal::Walk),
                "{from:?} {to:?}"
            );
        }
    }
}

/// A 2.0 m beam over the lower floor whose widened box ends exactly at the rise: the
/// head (1.8 m) passes under it and rises 0.25 m only past it. A 2.0 m doorway leaves room
/// for the raised head on either face, because it counts from the upper floor.
#[test]
fn a_step_rises_half_a_body_width_short_of_the_upper_floor() {
    let foot = Cell::new(0, 0, 0);
    let both = [EDGE, LinkId::Neighbor(B, A)];
    for side in Side::ALL {
        let mut head = foot.neighbor(side).unwrap();
        head.level = Elevation::from_level(1);
        let (min, max) = match side {
            Side::East => ([0, 0], [3, 4]),
            Side::West => ([1, 0], [4, 4]),
            Side::South => ([0, 0], [4, 3]),
            Side::North => ([0, 1], [4, 4]),
        };
        let beam = Surface {
            min,
            max,
            level: Elevation::from_level(8),
        };
        let map = pair(foot, head)
            .edited(&[Edit::Layout(LayoutEdit::AddSurface(SurfaceId(1), beam))])
            .unwrap()
            .compile();
        for link in both {
            assert_eq!(
                map.traversal(link),
                Some(&Traversal::Walk),
                "{side:?} {link:?}"
            );
        }
    }
    let low_door = Edit::SetDimensions(Dimensions {
        door_height_mm: 2000,
        ..Dimensions::default()
    });
    let head = Cell::new(1, 0, 1);
    for (node, side) in [(A, Side::East), (B, Side::West)] {
        let map = pair(foot, head)
            .edited(&[
                low_door.clone(),
                Edit::SetBoundary(node, side, boundary(BoundaryKind::Door)),
            ])
            .unwrap()
            .compile();
        for link in both {
            assert_eq!(
                map.traversal(link),
                Some(&Traversal::Walk),
                "{side:?} {link:?}"
            );
        }
    }
}

/// One low ceiling over the rise, another over the far half of the upper floor:
/// each direction reports the one it meets first.
#[test]
fn a_step_down_reports_the_obstruction_it_meets_first() {
    let ceiling = |id, min, max| {
        Edit::Layout(LayoutEdit::AddSurface(
            SurfaceId(id),
            Surface {
                min,
                max,
                level: Elevation::from_level(8),
            },
        ))
    };
    let map = pair(Cell::new(0, 0, 0), Cell::new(1, 0, 1))
        .edited(&[ceiling(1, [3, 0], [4, 4]), ceiling(2, [6, 0], [8, 4])])
        .unwrap()
        .compile();
    let blocked = |id| {
        Some(Traversal::Blocked(Obstruction::Surface(
            SurfaceRef::Custom(SurfaceId(id)),
        )))
    };
    assert_eq!(map.traversal(EDGE).copied(), blocked(1));
    assert_eq!(map.traversal(LinkId::Neighbor(B, A)).copied(), blocked(2));
}

#[test]
fn an_authored_side_wall_allows_grazing_arrival_standing_and_return() {
    for (x, z) in [(0, 0), (2, 3)] {
        // In metres: 2 m cells, a 0.5 m wall centered on B's south edge,
        // and a 1.5 m body. Its south face and the wall's inner face both
        // lie 1.75 m south of the tiles' north edge.
        let map = pair(Cell::new(x, z, 0), Cell::new(x + 1, z, 0))
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    cell_mm: 2000,
                    wall_thickness_mm: 500,
                    body_width_mm: 1500,
                    ..Dimensions::default()
                }),
                Edit::SetExteriorWalls(false),
                Edit::SetBoundary(B, Side::South, boundary(BoundaryKind::Wall)),
            ])
            .unwrap()
            .compile();
        let north = f64::from(z) * 2.0;
        let a_center = [f64::from(x) * 2.0 + 1.0, 0.0, north + 1.0];
        let b_center = [a_center[0] + 2.0, 0.0, a_center[2]];
        assert_eq!(map.boundaries().len(), 1);
        assert_eq!(map.boundaries()[0].blocks[0].min[2], north + 1.75);

        let mut preview = map.try_preview().expect("A must admit standing");
        assert_eq!(preview.current(), A);
        assert_eq!(map.traversal(EDGE), Some(&Traversal::Walk));
        assert!(preview.follow(EDGE), "B must admit grazing arrival");
        assert_eq!(preview.current(), B);
        assert_eq!(map.standing_center(B), Some(b_center));
        assert!(map.try_preview_at(B).is_ok(), "B must admit standing");

        let back = LinkId::Neighbor(B, A);
        assert_eq!(map.traversal(back), Some(&Traversal::Walk));
        assert!(preview.follow(back), "return on the same Preview");
        assert_eq!(preview.current(), A);
        assert_eq!(map.standing_center(A), Some(a_center));
    }
}

#[test]
fn an_authored_side_wall_blocks_strict_overlap_without_moving_the_player() {
    // In millimetres: B's south edge is at z=2000. The 600 mm Wall
    // begins at z=1700, inside the footprint whose south edge is z=1750.
    // A is clear: its eastern footprint edge (x=1750) precedes the Wall
    // (x=2000). The Wall sits off the shared edge, so the link still exists.
    let destination = Cell::new(1, 0, 0);
    let blocker = Obstruction::AuthoredBoundary(destination.edge(Side::South), BoundaryId(1));
    let map = w600::authored().compile();
    assert_eq!(map.boundaries().len(), 1);
    assert_eq!(map.links()[&EDGE].travel, Travel::Walk);

    let mut preview = map.try_preview().expect("A is clear of the Wall");
    assert_eq!(preview.current(), A);
    let origin_center = [1.0, 0.0, 1.0];
    assert_eq!(map.standing_center(preview.current()), Some(origin_center));
    assert_eq!(map.traversal(EDGE), Some(&Traversal::Blocked(blocker)));
    assert_eq!(
        preview.try_follow(EDGE, |_| true),
        Err(FollowError::Blocked(blocker))
    );
    assert_eq!(preview.current(), A);
    assert_eq!(map.standing_center(preview.current()), Some(origin_center));
}
