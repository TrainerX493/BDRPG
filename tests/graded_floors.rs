//! Public kernel behavior for precise heights and ordinary graded Tile Spaces.
#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, History, NodeId, Transition,
    TransitionId, TransitionKind,
};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, SmoothUphillStatus, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};

const A: NodeId = NodeId(8);
const B: NodeId = NodeId(10);
const C: NodeId = NodeId(13);

fn cell(x: i32, z: i32, level: i32) -> Cell {
    Cell {
        x,
        z,
        level: Elevation::from_tenths(level).unwrap(),
    }
}

fn three_floors() -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(A, cell(0, 2, 0)),
            Edit::Paint(B, cell(0, 1, 6)),
            Edit::Paint(C, cell(0, 0, 12)),
            Edit::SetStart(Some(A)),
        ])
        .unwrap()
}

#[test]
fn one_move_per_real_tile_space_with_exact_tenths() {
    let map = three_floors().compile();
    for (node, y) in [(A, 0.), (B, 0.15), (C, 0.3)] {
        assert_eq!(map.dimensions().center(map.floors()[&node])[1], y);
    }
    let mut player = map.try_preview().unwrap();
    assert_eq!(
        player.try_follow(LinkId::Neighbor(A, C), |_| panic!("no adjacent link")),
        Err(FollowError::MissingLink(LinkId::Neighbor(A, C))),
    );
    for (from, to) in [(A, B), (B, C), (C, B), (B, A)] {
        let edge = LinkId::Neighbor(from, to);
        assert_eq!(player.current(), from);
        assert_eq!(map.traversal(edge), Some(&Traversal::Walk));
        let mut called = 0;
        player
            .try_follow(edge, |_| {
                called += 1;
                true
            })
            .unwrap();
        assert_eq!(called, 1);
        assert_eq!(player.current(), to);
    }
}

#[test]
fn entered_tenths_do_not_round_to_the_canvas_band_or_change_old_wire_values() {
    for (entry, ticks, band) in [
        ("-12.0", -120, -12),
        ("-1.5", -15, -2),
        ("-0.5", -5, -1),
        ("-0.4", -4, 0),
        ("-0.0", 0, 0),
        ("0.4", 4, 0),
        ("0.5", 5, 1),
        ("12.0", 120, 12),
    ] {
        let e: Elevation = entry.parse().unwrap();
        assert_eq!(e.tenths(), ticks, "{entry}");
        assert_eq!(e.rounded_level(), band, "{entry}");
        assert_eq!(e.to_string().parse(), Ok(e));
    }
    for level in [i16::MIN, -1, 0, 12, i16::MAX] {
        let e = Elevation::from_level(level);
        assert_eq!(e.tenths(), i32::from(level) * 10);
        assert_eq!(e.whole_level(), Some(level));
        assert_eq!(serde_json::to_string(&e).unwrap(), level.to_string());
        assert_eq!(
            serde_json::from_str::<Elevation>(&level.to_string()).unwrap(),
            e
        );
    }
    for text in ["-32768.1", "32767.1", "1.25", "1e1", "nan"] {
        assert!(text.parse::<Elevation>().is_err(), "{text}");
    }
    assert!(serde_json::from_str::<Elevation>("0.1").is_err());
    assert!(serde_json::to_string(&cell(0, 0, 1)).is_err());
}

#[test]
fn odd_increment_uses_exact_reach_and_clearance_before_permission() {
    let dims = Dimensions {
        elevation_mm: 251,
        body_height_mm: 2008,
        ..Dimensions::default()
    };
    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(dims),
            Edit::Paint(A, cell(0, 0, -39)),
            Edit::Paint(B, cell(1, 0, -30)),
            Edit::Paint(C, cell(-1, 0, -29)),
            Edit::SetStart(Some(A)),
        ])
        .unwrap();
    // The physical 250 mm limit cuts between 9 and 10 ticks at this increment.
    let compiled = map.compile_with_ordinary_step_mm(250);
    assert_eq!(
        compiled.traversal(LinkId::Neighbor(A, B)),
        Some(&Traversal::Walk)
    );
    assert!(!compiled.links().contains_key(&LinkId::Neighbor(A, C)));
    let roof = NodeId(99);
    let sheltered = map.edited(&[Edit::Paint(roof, cell(0, 0, 41))]).unwrap();
    let clear = sheltered.compile_with_ordinary_step_mm(250);
    let mut player = clear.try_preview().unwrap();
    let cause = Obstruction::Surface(bdrpg::layout::SurfaceRef::Floor(roof));
    assert_eq!(
        player.try_follow(LinkId::Neighbor(A, B), |_| panic!(
            "low roof during the rise"
        )),
        Err(FollowError::Blocked(cause)),
    );
    assert_eq!(player.current(), A);
    let low = sheltered
        .edited(&[Edit::SetDimensions(Dimensions {
            body_height_mm: 2009,
            ..dims
        })])
        .unwrap()
        .compile();
    assert_eq!(low.try_preview().err(), Some(FollowError::Blocked(cause)),);
}

#[test]
fn a_single_smooth_link_joins_the_two_authored_centers_and_keeps_the_next_step() {
    let side_exit = NodeId(17);
    let map = three_floors()
        .edited(&[
            Edit::SetSmoothUphill(A, true),
            Edit::Paint(side_exit, cell(1, 2, 0)),
        ])
        .unwrap()
        .compile();
    assert_eq!(
        map.smooth_uphill_status(A),
        Some(SmoothUphillStatus::Inferred)
    );
    assert_eq!(map.smooth_uphill_status(B), Some(SmoothUphillStatus::Off));
    let ramp = &map.ramps()[&A];
    assert_eq!((ramp.from, ramp.to, ramp.ascent), (A, B, Side::North));
    assert_eq!(ramp.bounds.min, [0., 0., 3.]);
    assert_eq!(ramp.bounds.max, [2., 0.15, 5.]);

    let uphill = LinkId::Neighbor(A, B);
    let expected = [[1., 0.01875, 5.], [1., 0.15, 3.25], [1., 0.15, 3.]];
    assert_eq!(map.walk_route(uphill).unwrap().points(), &expected);
    let mut reverse = expected;
    reverse.reverse();
    assert_eq!(
        map.walk_route(LinkId::Neighbor(B, A)).unwrap().points(),
        &reverse
    );
    assert_eq!(
        map.walk_route(LinkId::Neighbor(B, C)).unwrap().points(),
        &[
            [1., 0.15, 3.],
            [1., 0.15, 2.25],
            [1., 0.3, 2.25],
            [1., 0.3, 1.]
        ],
    );
    assert_eq!(
        map.traversal(LinkId::Neighbor(A, side_exit)),
        Some(&Traversal::Walk)
    );
    let mut player = map.try_preview().unwrap();
    assert_eq!(
        player.try_follow(uphill, |_| false),
        Err(FollowError::Denied)
    );
    assert_eq!(player.current(), A);
    for (from, to) in [(A, B), (B, C), (C, B), (B, A)] {
        assert!(player.follow(LinkId::Neighbor(from, to)));
        assert_eq!(player.current(), to);
    }
}

#[test]
fn a_wall_or_ambiguous_stack_never_selects_a_ramp_or_opens_a_route() {
    let floor = three_floors()
        .edited(&[Edit::SetSmoothUphill(A, true)])
        .unwrap();
    for (at, side) in [(A, Side::North), (B, Side::South)] {
        let blocked = floor
            .edited(&[Edit::SetBoundary(at, side, boundary(BoundaryKind::Wall))])
            .unwrap()
            .compile();
        assert!(blocked.ramps().is_empty());
        assert!(!blocked.links().contains_key(&LinkId::Neighbor(A, B)));
        assert!(!blocked.links().contains_key(&LinkId::Neighbor(B, A)));
        assert_eq!(
            blocked.smooth_uphill_status(A),
            Some(SmoothUphillStatus::NoRise)
        );
    }

    let extra = NodeId(14);
    for (stack, reason) in [
        (cell(0, 1, 8), SmoothUphillStatus::MultipleRises),
        (cell(1, 2, 6), SmoothUphillStatus::MultipleRises),
        (cell(0, 2, -1), SmoothUphillStatus::Ambiguous),
    ] {
        let layered = floor.edited(&[Edit::Paint(extra, stack)]).unwrap();
        let flagged = layered.compile();
        let stepped = layered
            .edited(&[Edit::SetSmoothUphill(A, false)])
            .unwrap()
            .compile();
        assert!(flagged.ramps().is_empty(), "{stack:?}");
        assert_eq!(flagged.smooth_uphill_status(A), Some(reason));
        assert_eq!(flagged.links(), stepped.links());
        assert_eq!(flagged.traversals(), stepped.traversals());
    }
    let removed = floor.edited(&[Edit::Erase(B)]).unwrap();
    assert!(removed.smooth_uphill(A));
    assert_eq!(
        removed.compile().smooth_uphill_status(A),
        Some(SmoothUphillStatus::NoRise)
    );
}

#[test]
fn a_low_roof_on_only_the_ramp_never_falls_back_to_the_clear_step() {
    let roof = SurfaceId(4);
    let map = three_floors()
        .edited(&[
            Edit::Layout(LayoutEdit::SetSubdivisions(20)),
            Edit::Layout(LayoutEdit::AddSurface(
                roof,
                Surface {
                    min: [0, 46],
                    max: [20, 47],
                    level: Elevation::from_tenths(73).unwrap(),
                },
            )),
        ])
        .unwrap();
    let stepped = map.compile();
    let up = LinkId::Neighbor(A, B);
    let down = LinkId::Neighbor(B, A);
    assert_eq!(stepped.traversal(up), Some(&Traversal::Walk));
    assert_eq!(stepped.traversal(down), Some(&Traversal::Walk));

    let ramp = map
        .edited(&[Edit::SetSmoothUphill(A, true)])
        .unwrap()
        .compile();
    assert!(ramp.ramps().contains_key(&A));
    let blocked = Obstruction::Surface(SurfaceRef::Custom(roof));
    for (node, link) in [(A, up), (B, down)] {
        let mut player = ramp.try_preview_at(node).unwrap();
        assert_eq!(
            player.try_follow(link, |_| panic!("physical obstruction precedes permission")),
            Err(FollowError::Blocked(blocked)),
        );
        assert_eq!(player.current(), node);
    }
}

#[test]
fn the_upper_lintel_grazes_a_ramp_at_full_height_and_blocks_one_mm_short() {
    let start = three_floors()
        .edited(&[
            Edit::SetSmoothUphill(A, true),
            Edit::SetBoundary(B, Side::South, boundary(BoundaryKind::Door)),
        ])
        .unwrap();
    let b = start.floors()[&B].edge(Side::South);
    let lintel = Obstruction::AuthoredBoundary(b, BoundaryId(1));
    for door_height_mm in [1769, 1770] {
        let map = start
            .edited(&[Edit::SetDimensions(Dimensions {
                door_height_mm,
                ..Dimensions::default()
            })])
            .unwrap()
            .compile();
        for (from, to) in [(A, B), (B, A)] {
            let edge = LinkId::Neighbor(from, to);
            assert_eq!(map.links()[&edge].travel, Travel::Door(BoundaryId(1)));
            let mut player = map.try_preview_at(from).unwrap();
            assert_eq!(
                player.try_follow(edge, |_| {
                    assert_eq!(door_height_mm, 1770);
                    true
                }),
                if door_height_mm == 1770 {
                    Ok(())
                } else {
                    Err(FollowError::Blocked(lintel))
                }
            );
        }
    }
}

#[test]
fn a_steep_request_and_an_existing_flight_keep_their_old_behavior() {
    let base = three_floors()
        .edited(&[Edit::SetSmoothUphill(A, true)])
        .unwrap();
    let matching_run = Dimensions {
        cell_mm: 150,
        body_width_mm: 60,
        door_width_mm: 60,
        wall_thickness_mm: 20,
        ..Dimensions::default()
    };
    let exact = base
        .edited(&[Edit::SetDimensions(matching_run)])
        .unwrap()
        .compile();
    assert_eq!(
        exact.smooth_uphill_status(A),
        Some(SmoothUphillStatus::Inferred)
    );
    assert_eq!(
        exact.traversal(LinkId::Neighbor(A, B)),
        Some(&Traversal::Walk)
    );
    let steep = base
        .edited(&[Edit::SetDimensions(Dimensions {
            cell_mm: 149,
            ..matching_run
        })])
        .unwrap()
        .compile();
    assert_eq!(
        steep.smooth_uphill_status(A),
        Some(SmoothUphillStatus::TooSteep)
    );
    assert_eq!(
        steep.traversal(LinkId::Neighbor(A, B)),
        Some(&Traversal::Walk)
    );
    assert!(steep.ramps().is_empty());

    let id = TransitionId(1);
    let legacy = base
        .edited(&[
            Edit::AddTransition(Transition {
                id,
                from: B,
                to: A,
                kind: TransitionKind::Stair,
            }),
            Edit::SetStairRun(id, true),
        ])
        .unwrap()
        .compile();
    assert_eq!(
        legacy.smooth_uphill_status(A),
        Some(SmoothUphillStatus::LegacyFlight)
    );
    assert_eq!(
        legacy.traversal(LinkId::Transition(id)),
        Some(&Traversal::Stair)
    );
    assert!(legacy.ramps().is_empty());
    assert!(legacy.walk_route(LinkId::Transition(id)).is_none());
}

#[test]
fn odd_dimensions_and_signed_map_limits_keep_the_ramp_clear_both_ways() {
    let dims = Dimensions {
        cell_mm: 1999,
        body_width_mm: 501,
        body_height_mm: 2008,
        elevation_mm: 251,
        ..Dimensions::default()
    };
    let min = i32::MIN;
    let max = i32::MAX;
    for (x, z, side) in [
        (min, min, Side::East),
        (max, min, Side::South),
        (max, max, Side::West),
        (min, max, Side::North),
    ] {
        let low = cell(x, z, -39);
        let mut high = low.neighbor(side).unwrap();
        high.level = Elevation::from_tenths(-33).unwrap();
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dims),
                Edit::Layout(LayoutEdit::SetSubdivisions(66)),
                Edit::Paint(A, low),
                Edit::Paint(B, high),
                Edit::SetSmoothUphill(A, true),
            ])
            .unwrap()
            .compile();
        assert_eq!(map.ramps()[&A].ascent, side);
        assert_eq!(
            map.walk_route(LinkId::Neighbor(A, B)).unwrap().points()[0],
            map.standing_center(A).unwrap()
        );
        let rise = dims.height(high.level) - dims.height(low.level);
        let surface = dims.center(low)[1];
        let expected =
            surface + rise * f64::from(dims.body_width_mm) / (2.0 * f64::from(dims.cell_mm));
        assert!((map.standing_center(A).unwrap()[1] - expected).abs() < 1e-15);
        assert_eq!(
            map.walk_route(LinkId::Neighbor(B, A)).unwrap().points()[0],
            dims.center(high)
        );
        assert!(
            map.try_preview_at(A)
                .unwrap()
                .follow(LinkId::Neighbor(A, B)),
            "{side:?}"
        );
        assert!(
            map.try_preview_at(B)
                .unwrap()
                .follow(LinkId::Neighbor(B, A)),
            "{side:?}"
        );
    }
}

#[test]
fn smooth_is_an_undoable_floor_preference_not_a_second_identity() {
    let mut history = History::new(
        Dungeon::default()
            .edited(&[
                Edit::Paint(A, Cell::new(0, 0, 0)),
                Edit::Paint(B, Cell::new(0, -1, 1)),
            ])
            .unwrap(),
    );
    assert!(!history.map().requires_v3());
    history.commit(&[Edit::SetSmoothUphill(A, true)]).unwrap();
    assert!(history.map().requires_v3());
    let record = history.map().records();
    assert_eq!(record.spatial.as_ref().unwrap().smooth_uphill, [A]);
    assert_eq!(Dungeon::from_records(&record).unwrap(), *history.map());
    assert!(
        serde_json::to_vec(&record).is_err(),
        "legacy serialization cannot discard the checkbox"
    );
    let mut bad = record;
    bad.spatial.as_mut().unwrap().smooth_uphill.push(A);
    assert_eq!(
        Dungeon::from_records(&bad),
        Err(EditError::DuplicateSmoothUphill(A))
    );
    bad.spatial.as_mut().unwrap().smooth_uphill = vec![C];
    assert_eq!(Dungeon::from_records(&bad), Err(EditError::MissingNode(C)));
    history
        .commit(&[Edit::Move(A, Cell::new(1, 0, 0))])
        .unwrap();
    assert!(history.map().smooth_uphill(A));
    history.commit(&[Edit::Erase(A)]).unwrap();
    assert!(!history.map().smooth_uphill(A));
    assert!(!history.map().requires_v3());
    assert!(history.undo());
    assert!(history.map().smooth_uphill(A));
    assert!(history.redo());
    assert!(!history.map().smooth_uphill(A));
}

fn boundary(kind: BoundaryKind) -> Boundary {
    Boundary {
        id: BoundaryId(1),
        kind,
    }
}

#[test]
fn stepped_fronts_belong_only_to_unambiguous_ordinary_rises() {
    let front = |z, low, high| bdrpg::navigation::Block {
        min: [0., low, z],
        max: [2., high, z],
    };
    let first = front(4., 0., 0.15);
    let second = front(2., 0.15, 0.3);
    let base = three_floors();
    assert_eq!(base.compile().step_risers(), &[first, second]);
    // The ramp itself has none.
    let ramp = base.edited(&[Edit::SetSmoothUphill(A, true)]).unwrap();
    assert_eq!(ramp.compile().step_risers(), &[second]);
    // An opening or a wall on either floor keeps the front, and a wall still
    // keeps the floors apart.
    for kind in [BoundaryKind::Opening, BoundaryKind::Wall] {
        for (floor, side) in [(A, Side::North), (B, Side::South)] {
            let edit = Edit::SetBoundary(floor, side, boundary(kind));
            let map = base.edited(&[edit]).unwrap().compile();
            assert_eq!(map.step_risers(), &[first, second], "{kind:?} {side:?}");
            let wall = kind == BoundaryKind::Wall;
            for pair in [(A, B), (B, A)] {
                let link = LinkId::Neighbor(pair.0, pair.1);
                assert_eq!(map.links().contains_key(&link), !wall);
            }
        }
    }
    // Below a wall, as below nothing: up to 0.7, and with one floor on each side.
    let walled = |edits: &[Edit]| {
        let wall = Edit::SetBoundary(B, Side::South, boundary(BoundaryKind::Wall));
        let map = Dungeon::default()
            .edited(&[Edit::Paint(A, cell(0, 2, 0)), edits[0].clone(), wall])
            .unwrap()
            .edited(&edits[1..])
            .unwrap()
            .compile();
        map.step_risers().to_vec()
    };
    let b = |tenths| Edit::Paint(B, cell(0, 1, tenths));
    let other = NodeId(14);
    assert_eq!(walled(&[b(70)]), [front(4., 0., 1.75)]);
    assert_eq!(walled(&[b(71)]), []);
    assert_eq!(walled(&[b(0)]), []);
    // A nearer floor behind the wall, linked or with a wall of its own, leaves
    // open space below the higher one. The nearer one gets the front.
    let more = |z, tenths, wall| {
        let paint = Edit::Paint(other, cell(0, z, tenths));
        let id = BoundaryId(8);
        let kind = BoundaryKind::Wall;
        let edit = Edit::SetBoundary(other, Side::South, Boundary { id, kind });
        if wall {
            vec![b(60), paint, edit]
        } else {
            vec![b(60), paint]
        }
    };
    for wall in [false, true] {
        for (tenths, fronts) in [
            (-40, vec![front(4., -1., 0.)]),
            (0, vec![]),
            (40, vec![front(4., 0., 1.)]),
        ] {
            assert_eq!(walled(&more(1, tenths, wall)), fronts, "{tenths} {wall}");
        }
    }
    assert_eq!(walled(&more(2, 50, false)), []);
    // One above both, like a balcony, changes nothing, and neither does one too
    // far below to step to.
    let whole = [front(4., 0., 1.5)];
    for (z, tenths) in [(2, 60), (2, 100), (1, 100), (1, -71), (2, -20)] {
        assert_eq!(walled(&more(z, tenths, false)), whole, "{z} {tenths}");
    }
    // Walls on two steps at the corner of a platform.
    let id = BoundaryId(8);
    let kind = BoundaryKind::Wall;
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(A, cell(0, 2, 0)),
            Edit::Paint(B, cell(0, 1, 40)),
            Edit::Paint(C, cell(1, 1, 0)),
            Edit::SetBoundary(B, Side::South, boundary(kind)),
            Edit::SetBoundary(B, Side::East, Boundary { id, kind }),
        ])
        .unwrap()
        .compile();
    assert_eq!(map.step_risers().len(), 2);
    // A door on either floor keeps the front (#313), and so does one whose head
    // is too low to climb through.
    let ordinary = Traversal::Walk;
    for (rise, floor, side, clear) in [
        (15, A, Side::North, true),
        (15, B, Side::South, true),
        (40, B, Side::South, true),
        (40, A, Side::North, false),
    ] {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(A, cell(0, 2, 0)),
                Edit::Paint(B, cell(0, 1, rise)),
                Edit::SetBoundary(floor, side, boundary(BoundaryKind::Door)),
            ])
            .unwrap()
            .compile();
        let verdict = map.traversal(LinkId::Neighbor(A, B)).unwrap();
        assert_eq!(*verdict == ordinary, clear, "{rise} {side:?}: {verdict:?}");
        assert_eq!(
            map.step_risers(),
            &[front(4., 0., f64::from(rise) * 0.025)],
            "{rise} {side:?}"
        );
    }
    let door = Edit::SetBoundary(A, Side::North, boundary(BoundaryKind::Door));
    let facing = Boundary {
        id: BoundaryId(8),
        kind: BoundaryKind::Opening,
    };
    for (edit, fronts) in [
        (None, vec![first, second]),
        // An opening on the other floor's face.
        (
            Some(Edit::SetBoundary(B, Side::South, facing)),
            vec![first, second],
        ),
        // A second floor above the upper one.
        (
            Some(Edit::Paint(NodeId(14), cell(0, 1, 60))),
            vec![first, second],
        ),
    ] {
        let edits: Vec<_> = std::iter::once(door.clone()).chain(edit).collect();
        let map = base.edited(&edits).unwrap().compile();
        assert_eq!(map.step_risers(), fronts, "{edits:?}");
    }
    let extra = NodeId(14);
    let stack = base.edited(&[Edit::Paint(extra, cell(0, 1, 8))]).unwrap();
    assert_eq!(stack.compile().step_risers(), &[first]);
    // So does a step before or after a ramp that is too high for the body to
    // climb. The ramp itself has none.
    for (heights, ramp, front) in [
        ([0, 20, 50], B, front(4., 0., 0.5)),
        ([0, 30, 50], A, front(2., 0.75, 1.25)),
    ] {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(A, cell(0, 2, heights[0])),
                Edit::Paint(B, cell(0, 1, heights[1])),
                Edit::Paint(C, cell(0, 0, heights[2])),
                Edit::SetSmoothUphill(ramp, true),
            ])
            .unwrap()
            .compile();
        let step = if ramp == B { (A, B) } else { (B, C) };
        assert_eq!(map.ramps().len(), 1);
        assert!(matches!(
            map.traversal(LinkId::Neighbor(step.0, step.1)),
            Some(Traversal::Blocked(_))
        ));
        assert_eq!(map.step_risers(), &[front], "{heights:?}");
    }
    let id = TransitionId(11);
    let legacy_floors = base
        .edited(&[
            Edit::AddTransition(Transition {
                id,
                from: B,
                to: A,
                kind: TransitionKind::Stair,
            }),
            Edit::SetStairRun(id, true),
        ])
        .unwrap();
    let wall = Edit::SetBoundary(B, Side::South, boundary(BoundaryKind::Wall));
    let walled = legacy_floors.edited(&[wall]).unwrap();
    for legacy in [legacy_floors, walled] {
        assert_eq!(legacy.compile().step_risers(), &[second]);
    }
    let obstructed = base
        .edited(&[Edit::Paint(extra, cell(0, 2, 72))])
        .unwrap()
        .compile_with_ordinary_step_mm(250);
    assert!(matches!(
        obstructed.traversal(LinkId::Neighbor(A, B)),
        Some(Traversal::Blocked(_))
    ));
    assert_eq!(obstructed.step_risers(), &[first, second]);
}
