//! Regression controls for exact graded clearance and existing flights.
use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, SmoothUphillStatus, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};

const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const C: NodeId = NodeId(3);
const D: NodeId = NodeId(4);
const FLIGHT: TransitionId = TransitionId(1);

fn level(ticks: i32) -> Elevation {
    Elevation::from_tenths(ticks).unwrap()
}

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: level(ticks),
    }
}

fn roof(id: u64, min: [i64; 2], max: [i64; 2], ticks: i32) -> Edit {
    Edit::Layout(LayoutEdit::AddSurface(
        SurfaceId(id),
        Surface {
            min,
            max,
            level: level(ticks),
        },
    ))
}

fn check_roof(
    approach: (Cell, Side, i32),
    dims: Dimensions,
    d: u16,
    end: i64,
    roof_tick: i32,
    clears: bool,
) {
    let (low, side, rise) = approach;
    let s = i64::from(d);
    let origin = [i64::from(low.x) * s, i64::from(low.z) * s];
    let mut min = origin;
    let mut max = origin.map(|p| p + s);
    match side {
        Side::East => max[0] = origin[0] + end,
        Side::West => min[0] = max[0] - end,
        Side::South => max[1] = origin[1] + end,
        Side::North => min[1] = max[1] - end,
    }
    let high = Cell {
        level: level(low.level.tenths() + rise),
        ..low.neighbor(side).unwrap()
    };
    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(dims),
            Edit::Layout(LayoutEdit::SetSubdivisions(d)),
            Edit::Paint(A, low),
            Edit::Paint(B, high),
            Edit::SetSmoothUphill(A, true),
            roof(3, min, max, roof_tick),
        ])
        .unwrap()
        .compile();
    assert_eq!(map.ramps().len(), 1);
    assert!(map.obstructed_floors().is_empty());
    let obstruction = Obstruction::Surface(SurfaceRef::Custom(SurfaceId(3)));
    for (from, to) in [(A, B), (B, A)] {
        let id = LinkId::Neighbor(from, to);
        let mut player = map.try_preview_at(from).unwrap();
        let actual = player.try_follow(id, |_| {
            assert!(clears, "physical overlap must refuse before permission");
            true
        });
        assert_eq!(
            actual,
            if clears {
                Ok(())
            } else {
                Err(FollowError::Blocked(obstruction))
            },
            "{low:?} {side:?}, {dims:?}, {from:?}->{to:?}, end={end}"
        );
    }
}

#[test]
fn exact_roof_tangency_on_a_ramp_is_clear_after_translation_and_in_reverse() {
    // The body still overlaps the roof until the trailing edge reaches its end.
    // The ramp has climbed 4 of 6 elevation ticks at that point.
    for side in Side::ALL {
        for (&position, base) in [i32::MIN + 1, -1, 0, i32::MAX - 1]
            .iter()
            .zip([-39, -6, -1, 0])
        {
            for height in [2007, 2008, 2009] {
                check_roof(
                    (cell(position, position, base), side, 6),
                    Dimensions {
                        body_height_mm: height,
                        elevation_mm: 251,
                        ..Dimensions::default()
                    },
                    8,
                    5,
                    base + 84,
                    height <= 2008,
                );
            }
        }
    }
}

#[test]
fn tiny_positive_overlap_does_not_disappear_at_large_signed_coordinates() {
    for side in Side::ALL {
        for x in [i32::MIN + 2, -1, 0, i32::MAX - 2] {
            // 0 mm overlap: the steep path grazes exactly as its trailing edge clears.
            check_roof(
                (cell(x, x, 0), side, 9),
                Dimensions::default(),
                12,
                5,
                73,
                true,
            );
            // The roof edge shifts by just one subgrid unit. At 45,639 its
            // exact overlap is 160/917,308 mm, not a near-equality to round away.
            for (end, clears) in [(45_638_i64, true), (45_639, false)] {
                let gap = 2 * end * 2001 * 7 - 65522_i64 * 1501 * 13;
                assert_eq!(gap <= 0, clears);
                check_roof(
                    (cell(x, x, 0), side, 7),
                    Dimensions {
                        cell_mm: 2001,
                        ..Dimensions::default()
                    },
                    65522,
                    end,
                    78,
                    clears,
                );
            }
        }
    }
}

#[test]
fn exact_first_ramp_contact_orders_distinct_entries_then_breaks_a_tie_by_rank() {
    for x in [-1, i32::MAX - 2] {
        for (later, expected) in [(176_i64, 2), (175, 1)] {
            let origin = i64::from(x) * 200;
            let map = Dungeon::default()
                .edited(&[
                    Edit::Layout(LayoutEdit::SetSubdivisions(200)),
                    Edit::Paint(A, cell(x, 0, 0)),
                    Edit::Paint(B, cell(x + 1, 0, 6)),
                    Edit::SetSmoothUphill(A, true),
                    roof(1, [origin + later, 0], [origin + 195, 200], 76),
                    roof(2, [origin + 175, 0], [origin + 195, 200], 76),
                ])
                .unwrap()
                .compile();
            assert_eq!(
                map.traversal(LinkId::Neighbor(A, B)),
                Some(&Traversal::Blocked(Obstruction::Surface(
                    SurfaceRef::Custom(SurfaceId(expected))
                ))),
            );
        }
    }
}

#[test]
fn blocker_first_contact_does_not_round_distinct_early_entries_into_a_tie() {
    // Roof #1's near face is only 2/(2 * 65,434 * 10) mm later than
    // the height crossing for #2. Its smaller ID must not win that contact.
    let d = 65_434_i64;
    let x = i32::MAX - 2;
    let origin = i64::from(x) * d;
    for (j, expected) in [(62_979, 2), (62_978, 1)] {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    cell_mm: 2003,
                    ..Dimensions::default()
                }),
                Edit::Layout(LayoutEdit::SetSubdivisions(d as u16)),
                Edit::Paint(A, cell(x, 0, 0)),
                Edit::Paint(B, cell(x + 1, 0, 10)),
                Edit::SetSmoothUphill(A, true),
                roof(1, [origin + j, 0], [origin + d, d], 81),
                roof(2, [origin + 62_978, 0], [origin + d, d], 81),
            ])
            .unwrap()
            .compile();
        assert_eq!(
            map.traversal(LinkId::Neighbor(A, B)),
            Some(&Traversal::Blocked(Obstruction::Surface(
                SurfaceRef::Custom(SurfaceId(expected))
            ))),
        );
    }
}

fn with_flight(end: NodeId, lift: i16, backwards: bool) -> Dungeon {
    let (from, to) = if backwards { (end, C) } else { (C, end) };
    Dungeon::default()
        .edited(&[
            Edit::Paint(C, Cell::new(-1, 0, -1 + lift)),
            Edit::Paint(A, Cell::new(0, 0, 0)),
            Edit::Paint(B, Cell::new(1, 0, 1)),
            Edit::Paint(D, Cell::new(2, 0, 2 + lift)),
            Edit::AddTransition(Transition {
                id: FLIGHT,
                from,
                to,
                kind: TransitionKind::Stair,
            }),
            Edit::SetStairRun(FLIGHT, true),
        ])
        .unwrap()
}

#[test]
fn a_ramp_does_not_intrude_into_an_old_flights_arrival_or_interior() {
    for end in [B, D] {
        for backwards in [false, true] {
            let base = with_flight(end, 0, backwards);
            let original = base.compile();
            let attempted = base.edited(&[Edit::SetSmoothUphill(A, true)]).unwrap();
            let revised = attempted.compile();
            assert!(attempted.smooth_uphill(A));
            assert!(
                revised.ramps().is_empty(),
                "end={end:?}, backwards={backwards}"
            );
            assert_eq!(
                revised.smooth_uphill_status(A),
                Some(SmoothUphillStatus::LegacyFlight)
            );
            assert_eq!(revised.links(), original.links());
            assert_eq!(revised.stair_flight(FLIGHT), original.stair_flight(FLIGHT));
            assert_eq!(
                revised.traversal(LinkId::Transition(FLIGHT)),
                Some(&Traversal::Stair)
            );
        }
    }
}

#[test]
fn an_overhead_flight_can_block_the_ramp_without_being_changed_or_suppressing_its_shape() {
    for lift in [8, 9] {
        for backwards in [false, true] {
            let base = with_flight(D, lift, backwards);
            let original = base.compile();
            let revised = base
                .edited(&[Edit::SetSmoothUphill(A, true)])
                .unwrap()
                .compile();
            assert_eq!(
                revised.smooth_uphill_status(A),
                Some(SmoothUphillStatus::Inferred)
            );
            assert_eq!(revised.stair_flight(FLIGHT), original.stair_flight(FLIGHT));
            assert_eq!(
                revised.traversal(LinkId::Transition(FLIGHT)),
                Some(&Traversal::Stair)
            );
            for (a, b) in [(A, B), (B, A)] {
                let expected = if lift == 8 {
                    Traversal::Blocked(Obstruction::StairTread(FLIGHT))
                } else {
                    Traversal::Walk
                };
                assert_eq!(revised.traversal(LinkId::Neighbor(a, b)), Some(&expected));
            }
        }
    }
}

#[test]
fn toggling_a_distant_ramp_keeps_the_existing_ordinary_clearance_result() {
    let dims = Dimensions {
        cell_mm: 1990,
        body_width_mm: 1592,
        ..Dimensions::default()
    };
    let base = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(dims),
            Edit::Layout(LayoutEdit::SetSubdivisions(30)),
            Edit::Paint(A, cell(0, 0, 0)),
            Edit::Paint(B, cell(1, 0, 0)),
            Edit::Paint(C, cell(100, 100, 0)),
            Edit::Paint(D, cell(101, 100, 1)),
            roof(3, [15, 27], [45, 30], 70),
        ])
        .unwrap();
    let before = base.compile();
    let revised = base
        .edited(&[Edit::SetSmoothUphill(C, true)])
        .unwrap()
        .compile();
    assert!(revised.ramps().contains_key(&C));
    for (a, b) in [(A, B), (B, A)] {
        let link = LinkId::Neighbor(a, b);
        assert_eq!(revised.traversal(link), before.traversal(link));
        assert_eq!(
            revised.obstructed_floors().get(&a),
            before.obstructed_floors().get(&a)
        );
    }
}
