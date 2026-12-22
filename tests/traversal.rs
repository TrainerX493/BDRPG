use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, Link, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};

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

#[test]
fn upper_walk_crosses_lower_wall_only_when_clear() {
    let lower = Cell::new(0, 0, 0);
    let cause = Obstruction::AuthoredBoundary(lower.edge(Side::East), BoundaryId(1));
    for (level, expected) in [(4, Traversal::Blocked(cause)), (12, Traversal::Walk)] {
        let map = pair(Cell::new(0, 0, level), Cell::new(1, 0, level))
            .edited(&[
                Edit::Paint(NodeId(3), lower),
                Edit::SetBoundary(NodeId(3), Side::East, boundary(BoundaryKind::Wall)),
            ])
            .unwrap()
            .compile();
        assert_eq!(map.links()[&EDGE].travel, Travel::Walk);
        assert_eq!(map.traversal(EDGE), Some(&expected));
        assert_eq!(map.traversals().len(), map.links().len());
        for &id in map.links().keys() {
            assert_eq!(map.traversals().get(&id), map.traversal(id));
        }
        let mut player = map.try_preview().unwrap();
        match expected {
            Traversal::Blocked(cause) => {
                assert_eq!(
                    player.try_follow(EDGE, |_| panic!("physical check precedes permission")),
                    Err(FollowError::Blocked(cause))
                );
                assert_eq!(player.current(), A);
            }
            _ => assert!(player.follow(EDGE)),
        }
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
fn generated_lower_exterior_wall_can_be_overridden() {
    let lower = Cell::new(0, 0, 0);
    let edge = lower.edge(Side::East);
    let base = pair(Cell::new(0, 0, 4), Cell::new(1, 0, 4))
        .edited(&[Edit::Paint(NodeId(3), lower), Edit::SetExteriorWalls(true)])
        .unwrap();
    let generated = base.compile_with_ordinary_step_mm(250);
    assert_eq!(generated.generated_walls()[&edge].min[0], 1.9);
    assert_eq!(
        generated.traversal(EDGE),
        Some(&Traversal::Blocked(Obstruction::GeneratedWall(edge)))
    );
    let open = base
        .edited(&[Edit::Open(NodeId(3), Side::East)])
        .unwrap()
        .compile_with_ordinary_step_mm(250);
    assert!(!open.generated_walls().contains_key(&edge));
    assert!(open.try_preview().unwrap().follow(EDGE));
}

/// R1's two-obstruction walk: an overhead slab 0.25 m ahead of the body meets it at
/// fraction 0.125, before the generated lower wall at 0.325, though compile inserts walls first.
#[test]
fn a_blocked_walk_reports_the_obstruction_it_meets_first() {
    let lower = Cell::new(0, 0, 0);
    let slab = SurfaceId(1);
    let base = pair(Cell::new(0, 0, 4), Cell::new(1, 0, 4))
        .edited(&[Edit::Paint(NodeId(3), lower), Edit::SetExteriorWalls(true)])
        .unwrap();
    let both = base
        .edited(&[Edit::Layout(LayoutEdit::AddSurface(
            slab,
            Surface {
                min: [3, 0],
                max: [5, 4],
                level: Elevation::from_level(9),
            },
        ))])
        .unwrap()
        .compile_with_ordinary_step_mm(250);
    assert_eq!(
        both.traversal(EDGE),
        Some(&Traversal::Blocked(Obstruction::Surface(
            SurfaceRef::Custom(slab)
        )))
    );
    assert_eq!(
        base.compile_with_ordinary_step_mm(250).traversal(EDGE),
        Some(&Traversal::Blocked(Obstruction::GeneratedWall(
            lower.edge(Side::East)
        )))
    );
}

#[test]
fn newly_eligible_lower_face_removes_its_generated_wall_not_the_roof() {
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
    assert!(!map.generated_walls().contains_key(&edge));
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
    assert!(!roofed.generated_walls().contains_key(&edge));
    assert_eq!(
        roofed.traversal(EDGE),
        Some(&Traversal::Blocked(Obstruction::Surface(
            SurfaceRef::Custom(slab)
        )))
    );
}

fn transition(id: u64, from: NodeId, to: NodeId, kind: TransitionKind) -> Edit {
    Edit::AddTransition(Transition {
        id: TransitionId(id),
        from,
        to,
        kind,
    })
}

#[test]
fn stair_requires_explicit_flight_and_traverses_in_both_authored_directions() {
    let up = LinkId::Transition(TransitionId(1));
    let down = LinkId::Transition(TransitionId(2));
    let base = pair(Cell::new(0, 0, 0), Cell::new(1, 0, 4))
        .edited(&[
            transition(1, A, B, TransitionKind::Stair),
            transition(2, B, A, TransitionKind::Stair),
        ])
        .unwrap();
    let abstract_map = base.compile();
    assert_eq!(abstract_map.traversal(up), Some(&Traversal::AbstractStair));
    assert_eq!(
        abstract_map.try_preview().unwrap().try_follow(up, |_| true),
        Err(FollowError::AbstractStair)
    );
    let map = base
        .edited(&[
            Edit::SetStairRun(TransitionId(1), true),
            Edit::SetStairRun(TransitionId(2), true),
        ])
        .unwrap()
        .compile();
    assert_eq!(map.traversal(up), Some(&Traversal::Stair));
    assert_eq!(map.traversal(down), Some(&Traversal::Stair));
    let ascent = map.stair_flight(TransitionId(1)).unwrap();
    let descent = map.stair_flight(TransitionId(2)).unwrap();
    assert_eq!(ascent.route[0], [1.0, 0.0, 1.0]);
    assert_eq!(ascent.route.last(), Some(&[3.0, 1.0, 1.0]));
    assert_eq!(ascent.treads.len(), 4);
    assert_eq!(
        ascent.route.iter().rev().collect::<Vec<_>>(),
        descent.route.iter().collect::<Vec<_>>()
    );
    let mut player = map.try_preview().unwrap();
    assert!(player.follow(up));
    assert!(player.follow(down));
    assert_eq!(player.current(), A);
}

#[test]
fn physical_stair_rejects_invalid_run_and_obstruction_while_portal_can_bypass_route() {
    let stair = LinkId::Transition(TransitionId(1));
    let portal = LinkId::Transition(TransitionId(2));
    let with_links = |base: Dungeon| {
        base.edited(&[
            transition(1, A, B, TransitionKind::Stair),
            transition(2, A, B, TransitionKind::Portal),
            Edit::SetStairRun(TransitionId(1), true),
        ])
        .unwrap()
    };
    for to in [Cell::new(0, 0, 4), Cell::new(1, 1, 4), Cell::new(1, 0, 5)] {
        let map = with_links(pair(Cell::new(0, 0, 0), to)).compile();
        assert_eq!(
            map.traversal(stair),
            Some(&Traversal::Blocked(Obstruction::InvalidStairRun))
        );
    }
    let lower = Cell::new(0, 0, 0);
    let map = with_links(pair(lower, Cell::new(1, 0, 4)))
        .edited(&[Edit::SetBoundary(
            A,
            Side::East,
            boundary(BoundaryKind::Wall),
        )])
        .unwrap()
        .compile();
    assert_eq!(
        map.traversal(stair),
        Some(&Traversal::Blocked(Obstruction::AuthoredBoundary(
            lower.edge(Side::East),
            BoundaryId(1)
        )))
    );
    assert!(map.try_preview().unwrap().follow(portal));

    let blocked_arrival = with_links(pair(lower, Cell::new(1, 0, 4)))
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
            tread_min_mm: too_long,
            ..base
        },
        Dimensions {
            body_height_mm: too_long,
            ..base
        },
        Dimensions {
            elevation_mm: u32::MAX,
            step_mm: 1,
            tread_min_mm: 1,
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
fn stair_flights_are_capped_at_the_maximum_riser_count() {
    use bdrpg::navigation::MAX_STAIR_RISERS;
    let stair = LinkId::Transition(TransitionId(1));
    // One elevation level rises `risers` mm with a 1 mm step allowance.
    let flight = |risers: u32| {
        let dims = Dimensions {
            elevation_mm: risers,
            step_mm: 1,
            tread_min_mm: 1,
            ..Dimensions::default()
        };
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dims),
                Edit::Paint(A, Cell::new(0, 0, 0)),
                Edit::Paint(B, Cell::new(2, 0, 1)),
                Edit::SetStart(Some(A)),
                transition(1, A, B, TransitionKind::Stair),
                Edit::SetStairRun(TransitionId(1), true),
            ])
            .unwrap()
            .compile();
        let treads = map.stair_flight(TransitionId(1)).map(|f| f.treads.len());
        (map.traversal(stair).copied(), treads)
    };
    let cap = MAX_STAIR_RISERS as u32;
    assert_eq!(
        flight(cap),
        (Some(Traversal::Stair), Some(MAX_STAIR_RISERS))
    );
    assert_eq!(
        flight(cap + 1),
        (Some(Traversal::Blocked(Obstruction::InvalidStairRun)), None)
    );
    let started = std::time::Instant::now();
    assert_eq!(flight(100_000).1, None);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

/// Current, documented behavior (R1 M4, deferred): automatic exterior walls are
/// generated per level, so a stair between neighbors more than the step allowance
/// apart needs an explicit opening on both the lower and the upper edge.
#[test]
fn generated_exterior_walls_block_a_stair_until_both_edges_are_opened() {
    let lower = Cell::new(0, 0, 0);
    let upper = Cell::new(1, 0, 4);
    let up = LinkId::Transition(TransitionId(1));
    let base = pair(lower, upper)
        .edited(&[
            Edit::SetExteriorWalls(true),
            transition(1, A, B, TransitionKind::Stair),
            Edit::SetStairRun(TransitionId(1), true),
        ])
        .unwrap();
    assert_eq!(
        base.compile().traversal(up),
        Some(&Traversal::Blocked(Obstruction::GeneratedWall(
            lower.edge(Side::East)
        )))
    );
    let one = base.edited(&[Edit::Open(A, Side::East)]).unwrap();
    assert_eq!(
        one.compile().traversal(up),
        Some(&Traversal::Blocked(Obstruction::GeneratedWall(
            upper.edge(Side::West)
        )))
    );
    let both = one.edited(&[Edit::Open(B, Side::West)]).unwrap();
    let compiled = both.compile();
    assert_eq!(compiled.traversal(up), Some(&Traversal::Stair));
    assert_eq!(
        compiled.stair_flight(TransitionId(1)).unwrap().treads.len(),
        4
    );
    assert!(!compiled.links().contains_key(&EDGE));
    assert!(!compiled.links().contains_key(&LinkId::Neighbor(B, A)));
}

/// 400 one-storey flights derive 4,800 risers, beyond the 4,096-riser per-map
/// budget that refused flights before #9.
#[test]
fn every_valid_flight_derives_regardless_of_map_total() {
    let mut edits = vec![
        Edit::Paint(A, Cell::new(0, 0, 0)),
        Edit::Paint(B, Cell::new(2, 0, 12)),
        Edit::SetStart(Some(A)),
    ];
    for id in 1..=400 {
        edits.push(transition(id, A, B, TransitionKind::Stair));
        edits.push(Edit::SetStairRun(TransitionId(id), true));
    }
    let map = Dungeon::default().edited(&edits).unwrap().compile();
    for id in 1..=400 {
        assert_eq!(map.stair_flight(TransitionId(id)).unwrap().treads.len(), 12);
        assert_eq!(
            map.traversal(LinkId::Transition(TransitionId(id))),
            Some(&Traversal::Stair),
            "flight {id}"
        );
    }
}

const STAIR: LinkId = LinkId::Transition(TransitionId(1));

fn stair_run(from: Cell, to: Cell) -> Dungeon {
    pair(from, to)
        .edited(&[
            transition(1, A, B, TransitionKind::Stair),
            Edit::SetStairRun(TransitionId(1), true),
        ])
        .unwrap()
}

/// R1's flight checks (risers within the step allowance, treads at least the
/// minimum depth) plus a straight route from `from` to `to` that never turns back.
fn assert_valid_flight(dims: Dimensions, from: Cell, to: Cell) {
    let map = stair_run(from, to)
        .edited(&[Edit::SetDimensions(dims)])
        .unwrap()
        .compile();
    let case = format!("{from:?} -> {to:?}");
    assert_eq!(map.traversal(STAIR), Some(&Traversal::Stair), "{case}");
    let (start, end) = (dims.center(from), dims.center(to));
    let flight = map.stair_flight(TransitionId(1)).unwrap();
    assert_eq!(flight.route.first(), Some(&start), "{case}");
    assert_eq!(flight.route.last(), Some(&end), "{case}");
    let axis = if from.x == to.x { 2 } else { 0 };
    let step = f64::from(dims.step_mm) / 1000.0;
    for w in flight.route.windows(2) {
        let [a, b] = [w[0], w[1]];
        assert_eq!(b[2 - axis], start[2 - axis], "{case}");
        assert!(
            (b[axis] - a[axis]) * (end[axis] - start[axis]) >= 0.0,
            "{case}"
        );
        assert!((b[1] - a[1]) * (end[1] - start[1]) >= 0.0, "{case}");
        assert!((b[1] - a[1]).abs() <= step + 1e-9, "{case}");
    }
    let tread = f64::from(dims.tread_min_mm) / 1000.0;
    for block in &flight.treads {
        assert!(block.max[axis] - block.min[axis] >= tread - 1e-6, "{case}");
    }
}

#[test]
fn descending_and_negative_direction_flights_are_valid_in_every_cardinal_direction() {
    let foot = Cell::new(0, 0, 0);
    for side in Side::ALL {
        let mut head = foot.neighbor(side).unwrap();
        head.level = Elevation::from_level(4);
        assert_valid_flight(Dimensions::default(), foot, head);
        assert_valid_flight(Dimensions::default(), head, foot);
    }
}

#[test]
fn a_rise_that_is_not_a_multiple_of_the_step_splits_into_risers_within_it() {
    let dims = Dimensions {
        cell_mm: 3000,
        step_mm: 170,
        ..Dimensions::default()
    };
    let (foot, head) = (Cell::new(0, 0, 0), Cell::new(4, 0, 1));
    assert_valid_flight(dims, foot, head);
    assert_valid_flight(dims, head, foot);
}

#[test]
fn flights_are_valid_at_extreme_cells_and_levels() {
    let (min, max) = (i32::MIN, i32::MAX);
    let (low, high) = (i16::MIN, i16::MAX);
    assert_valid_flight(
        Dimensions::default(),
        Cell::new(min + 1, min, low),
        Cell::new(min, min, low + 4),
    );
    assert_valid_flight(
        Dimensions::default(),
        Cell::new(min, min, low + 4),
        Cell::new(min, min + 1, low),
    );
    assert_valid_flight(
        Dimensions::default(),
        Cell::new(max - 1, max, high - 4),
        Cell::new(max, max, high),
    );
    assert_valid_flight(
        Dimensions::default(),
        Cell::new(max, max, high),
        Cell::new(max, max - 1, high - 4),
    );
}

#[test]
fn lower_wall_blocks_an_upper_walk_at_extreme_cells() {
    for (x, z) in [(i32::MIN, i32::MIN), (i32::MAX - 1, i32::MAX)] {
        let lower = Cell::new(x, z, 0);
        let cause = Obstruction::AuthoredBoundary(lower.edge(Side::East), BoundaryId(1));
        for (level, expected) in [(4, Traversal::Blocked(cause)), (12, Traversal::Walk)] {
            let map = pair(Cell::new(x, z, level), Cell::new(x + 1, z, level))
                .edited(&[
                    Edit::Paint(NodeId(3), lower),
                    Edit::SetBoundary(NodeId(3), Side::East, boundary(BoundaryKind::Wall)),
                ])
                .unwrap()
                .compile();
            assert_eq!(map.traversal(EDGE), Some(&expected), "{lower:?} at {level}");
        }
    }
}

#[test]
fn a_door_on_the_lower_edge_of_a_flight_blocks_and_one_on_the_upper_edge_is_clear() {
    let lower = Cell::new(0, 0, 0);
    let base = stair_run(lower, Cell::new(1, 0, 4));
    let door = |node, side| {
        base.edited(&[Edit::SetBoundary(node, side, boundary(BoundaryKind::Door))])
            .unwrap()
            .compile()
    };
    assert_eq!(
        door(A, Side::East).traversal(STAIR),
        Some(&Traversal::Blocked(Obstruction::AuthoredBoundary(
            lower.edge(Side::East),
            BoundaryId(1)
        )))
    );
    assert_eq!(
        door(B, Side::West).traversal(STAIR),
        Some(&Traversal::Stair)
    );
}

#[test]
fn a_perpendicular_exit_from_the_foot_of_a_flight_is_clear() {
    // The first riser face is exactly half a body width from the foot, so this exit clears by grazing contact.
    let foot = Cell::new(0, 0, 0);
    let c = NodeId(3);
    for side in [Side::North, Side::South] {
        let map = stair_run(foot, Cell::new(1, 0, 4))
            .edited(&[Edit::Paint(c, foot.neighbor(side).unwrap())])
            .unwrap()
            .compile();
        assert!(map.stair_flight(TransitionId(1)).is_some());
        assert_eq!(
            map.traversal(LinkId::Neighbor(A, c)),
            Some(&Traversal::Walk),
            "{side:?}"
        );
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
                // Both X edges are aligned with the overhead floor. Rounding
                // -330 * (2880 / 66) goes toward zero; changing only the
                // duplicate to -14400 mm would make it hit before the floor.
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

#[test]
fn ordinary_fractional_tangency_keeps_the_old_flight_first_hit() {
    let west = NodeId(3);
    let flight = TransitionId(1);
    let stair = LinkId::Transition(flight);
    let base = stair_run(Cell::new(0, 0, 0), Cell::new(3, 0, 4))
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_880,
                body_width_mm: 960,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Layout(LayoutEdit::SetSubdivisions(66)),
            Edit::Paint(west, Cell::new(-1, 0, 0)),
            Edit::SetStart(Some(west)),
        ])
        .unwrap();
    let clear = base.compile();
    assert_eq!(clear.traversal(stair), Some(&Traversal::Stair));
    assert!(clear.stair_flight(flight).is_some());

    // The same custom face grazes both the flat Walk and the legacy flight.
    // Keep the flight's old first obstruction without passing its rounding to the Walk.
    let surface = SurfaceId(1);
    let map = base
        .edited(&[Edit::Layout(LayoutEdit::AddSurface(
            surface,
            Surface {
                min: [-66, 44],
                max: [264, 66],
                level: Elevation::from_level(7),
            },
        ))])
        .unwrap()
        .compile();
    assert_eq!(map.stair_flight(flight), clear.stair_flight(flight));
    let walk = LinkId::Neighbor(west, A);
    assert_eq!(map.traversal(walk), Some(&Traversal::Walk));
    assert!(map.try_preview_at(A).is_ok());
    let cause = Obstruction::Surface(SurfaceRef::Custom(surface));
    assert_eq!(map.traversal(stair), Some(&Traversal::Blocked(cause)));

    let mut preview = map.try_preview().unwrap();
    let mut calls = 0;
    let mut permit = |_: &Link| {
        calls += 1;
        true
    };
    assert_eq!(preview.try_follow(walk, &mut permit), Ok(()));
    let outcome = preview.try_follow(stair, &mut permit);
    assert_eq!(
        (outcome, calls, preview.current()),
        (Err(FollowError::Blocked(cause)), 1, A)
    );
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
fn ordinary_admission_uses_exact_toolbar_ticks_not_the_physical_riser_limit() {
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
fn generated_walls_are_suppressed_exactly_between_step_neighbours() {
    let (a, b, c) = (Cell::new(0, 0, 0), Cell::new(1, 0, 1), Cell::new(0, 1, 8));
    let base = pair(a, b)
        .edited(&[Edit::Paint(NodeId(3), c), Edit::SetExteriorWalls(true)])
        .unwrap();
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
    let generated = |map: &Dungeon| {
        map.compile()
            .generated_walls()
            .keys()
            .copied()
            .collect::<Vec<_>>()
    };
    assert_eq!(generated(&base), expected);
    let walled = base
        .edited(&[Edit::SetBoundary(
            A,
            Side::East,
            boundary(BoundaryKind::Wall),
        )])
        .unwrap();
    assert!(walled.compile().links().is_empty());
    assert_eq!(generated(&walled), expected);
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
/// head (1.8 m) passes under it and rises 0.25 m only past it. With a 2.0 m doorway the
/// rise lifts the head into a lower face's lintel but stays under an upper face's.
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
    for (node, side, expected) in [
        (
            A,
            Side::East,
            Traversal::Blocked(Obstruction::AuthoredBoundary(
                foot.edge(Side::East),
                BoundaryId(1),
            )),
        ),
        (B, Side::West, Traversal::Walk),
    ] {
        let map = pair(foot, head)
            .edited(&[
                low_door.clone(),
                Edit::SetBoundary(node, side, boundary(BoundaryKind::Door)),
            ])
            .unwrap()
            .compile();
        for link in both {
            assert_eq!(map.traversal(link), Some(&expected), "{side:?} {link:?}");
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

/// The one-riser flight's tread stands in the step's level walk, so the stair
/// carries the body and the step beside it does not.
#[test]
fn a_step_beside_an_enabled_stair_is_blocked_by_its_treads() {
    let map = stair_run(Cell::new(0, 0, 0), Cell::new(1, 0, 1)).compile();
    assert_eq!(map.traversal(STAIR), Some(&Traversal::Stair));
    let tread = Traversal::Blocked(Obstruction::StairTread(TransitionId(1)));
    for link in [EDGE, LinkId::Neighbor(B, A)] {
        assert_eq!(map.traversal(link), Some(&tread), "{link:?}");
    }
}

#[test]
fn crossing_stairs_clear_exactly_the_gap_between_their_first_treads() {
    let (c, d) = (NodeId(3), NodeId(4));
    let overhead = TransitionId(2);
    let down = TransitionId(3);
    let blocked = Traversal::Blocked(Obstruction::StairTread(overhead));
    // The body passes under only the first upper tread, 1800 mm above the lower one.
    // Both flights rise 700/3 or 1700/7 mm per step.
    for (base, rise) in [(0, 7), (1, 7), (1, 17)] {
        for (from, to) in [(c, d), (d, c)] {
            let stairs = stair_run(Cell::new(0, 0, base), Cell::new(11, 0, base + rise))
                .edited(&[
                    Edit::Paint(c, Cell::new(1, -1, base + 18)),
                    Edit::Paint(d, Cell::new(1, 6, base + 18 + rise)),
                    transition(overhead.0, from, to, TransitionKind::Stair),
                    transition(down.0, B, A, TransitionKind::Stair),
                    Edit::SetStairRun(overhead, true),
                    Edit::SetStairRun(down, true),
                ])
                .unwrap();
            for (body_height_mm, expected) in [
                (1799, Traversal::Stair),
                (1800, Traversal::Stair),
                (1801, blocked),
            ] {
                let map = stairs
                    .edited(&[Edit::SetDimensions(Dimensions {
                        elevation_mm: 100,
                        body_height_mm,
                        ..Dimensions::default()
                    })])
                    .unwrap()
                    .compile();
                assert_eq!(
                    map.traversal(LinkId::Transition(overhead)),
                    Some(&Traversal::Stair)
                );
                for link in [STAIR, LinkId::Transition(down)] {
                    assert_eq!(
                        map.traversal(link),
                        Some(&expected),
                        "base {base}, rise {rise}, overhead {from:?} -> {to:?}, body {body_height_mm} mm, {link:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn fractional_stair_crossing_binds_compiled_first_treads_to_clearance() {
    let (c, d) = (NodeId(3), NodeId(4));
    let overhead = TransitionId(2);
    let stairs = stair_run(Cell::new(0, 0, 0), Cell::new(11, 0, 7))
        .edited(&[
            Edit::Paint(c, Cell::new(1, -1, 18)),
            Edit::Paint(d, Cell::new(1, 6, 25)),
            transition(overhead.0, c, d, TransitionKind::Stair),
            Edit::SetStairRun(overhead, true),
        ])
        .unwrap();
    let compile = |body_height_mm| {
        stairs
            .edited(&[Edit::SetDimensions(Dimensions {
                elevation_mm: 100,
                body_height_mm,
                ..Dimensions::default()
            })])
            .unwrap()
            .compile()
    };
    let clear = compile(1800);
    let blocked = compile(1801);

    // The authored 700 mm rise needs three equal risers at a 250 mm
    // allowance. The upper flight starts at 1800 mm. Read the compiled
    // lifts and horizontal surfaces, rather than rebuilding the flights.
    let near_mm = |observed: f64, expected: f64| {
        // Only allow f64 roundoff in the metres-to-millimetres conversion.
        assert!(
            (observed - expected).abs() <= 1e-9,
            "{observed} mm != {expected} mm"
        );
    };
    for (id, expected) in [(TransitionId(1), 700.0 / 3.0), (overhead, 6100.0 / 3.0)] {
        let flight = clear.stair_flight(id).unwrap();
        assert_eq!(blocked.stair_flight(id), Some(flight));
        near_mm(flight.route[1][1] * 1000.0, expected);
        near_mm(flight.treads[0].min[1] * 1000.0, expected);
        near_mm(flight.treads[0].max[1] * 1000.0, expected);
    }
    let lower_y = clear.stair_flight(TransitionId(1)).unwrap().treads[0].min[1];
    let upper_y = clear.stair_flight(overhead).unwrap().treads[0].min[1];
    near_mm((upper_y - lower_y) * 1000.0, 1800.0);

    assert_eq!(clear.traversal(STAIR), Some(&Traversal::Stair));
    let obstruction = Obstruction::StairTread(overhead);
    assert_eq!(
        blocked.traversal(STAIR),
        Some(&Traversal::Blocked(obstruction))
    );
    let mut player = clear.try_preview().unwrap();
    assert_eq!(player.try_follow(STAIR, |_| true), Ok(()));
    assert_eq!(player.current(), B);
    let mut player = blocked.try_preview().unwrap();
    assert_eq!(
        player.try_follow(STAIR, |_| true),
        Err(FollowError::Blocked(obstruction))
    );
    assert_eq!(player.current(), A);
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
