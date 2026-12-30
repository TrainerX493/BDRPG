//! Regression controls for exact graded clearance.
#[path = "../fixtures/explicit_perimeter.rs"]
mod explicit_perimeter;

use bdrpg::dungeon::{BoundaryKind, Dungeon, Edit, Finish, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, SmoothUphillStatus, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};

const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const C: NodeId = NodeId(3);
const D: NodeId = NodeId(4);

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
    // As the trailing edge clears the roof, the leading edge is on the center of
    // the incline: 3 ticks of support plus 2008 mm exactly fit the roof at 83.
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
                    6,
                    base + 83,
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
                36,
                17,
                74,
                true,
            );
            // One subgrid unit changes the clearance. At 25,749 the penetration
            // is only 4,925/65,554,761 mm, even at the signed map limits.
            for (end, clears) in [(25_748_i64, true), (25_749, false)] {
                let gap = 7 * (2 * 2001 * end + 65522_i64 * (1000 - 2001)) - 2 * 65522 * 2001;
                assert_eq!(gap <= 0, clears);
                check_roof(
                    (cell(x, x, 0), side, 7),
                    Dimensions {
                        cell_mm: 2001,
                        ..Dimensions::default()
                    },
                    65522,
                    end,
                    73,
                    clears,
                );
            }
        }
    }
}

#[test]
fn exact_first_ramp_contact_orders_distinct_entries_then_breaks_a_tie_by_rank() {
    for x in [-1, i32::MAX - 2] {
        for (later, expected) in [(234_i64, 2), (233, 1)] {
            let origin = i64::from(x) * 200;
            let map = Dungeon::default()
                .edited(&[
                    Edit::Layout(LayoutEdit::SetSubdivisions(200)),
                    Edit::Paint(A, cell(x, 0, 0)),
                    Edit::Paint(B, cell(x + 1, 0, 6)),
                    Edit::SetSmoothUphill(A, true),
                    roof(1, [origin + later, 0], [origin + 260, 200], 76),
                    roof(2, [origin + 233, 0], [origin + 260, 200], 76),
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
    // Roof #1's near face is just 2,003/139,775,490 mm later than
    // the height crossing for #2. Its smaller ID must not win that contact.
    let d = 65_530_i64;
    let x = i32::MAX - 2;
    let origin = i64::from(x) * d;
    for (j, expected) in [(69_232, 2), (69_231, 1)] {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    cell_mm: 2003,
                    body_height_mm: 1801,
                    elevation_mm: 237,
                    ..Dimensions::default()
                }),
                Edit::Layout(LayoutEdit::SetSubdivisions(d as u16)),
                Edit::Paint(A, cell(x, 0, 0)),
                Edit::Paint(B, cell(x + 1, 0, 9)),
                Edit::SetSmoothUphill(A, true),
                roof(1, [origin + j, 0], [origin + 85_000, d], 81),
                roof(2, [origin + 69_231, 0], [origin + 85_000, d], 81),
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

/// The retired stair flights kept a ramp off these floors, or stood in its way.
#[test]
fn floors_that_once_held_a_flight_carry_an_ordinary_ramp() {
    let row = |heights: [(i32, i32); 4]| {
        let edits = [C, A, B, D]
            .into_iter()
            .zip(heights)
            .map(|(id, (x, ticks))| Edit::Paint(id, cell(x, 0, ticks)))
            .chain([Edit::SetSmoothUphill(A, true)])
            .collect::<Vec<_>>();
        Dungeon::default().edited(&edits).unwrap().compile()
    };
    // Lifted 7 or 8 levels, #3 is a second rise that #1 could climb. Lifted 9, it is out of reach.
    for (lift, status) in [
        (0, SmoothUphillStatus::Inferred),
        (7, SmoothUphillStatus::MultipleRises),
        (8, SmoothUphillStatus::MultipleRises),
        (9, SmoothUphillStatus::Inferred),
    ] {
        let map =
            row([(-1, lift - 1), (0, 0), (1, 1), (2, lift + 2)].map(|(x, level)| (x, level * 10)));
        assert_eq!(map.smooth_uphill_status(A), Some(status), "lift {lift}");
        for link in [LinkId::Neighbor(A, B), LinkId::Neighbor(B, A)] {
            assert_eq!(map.traversal(link), Some(&Traversal::Walk), "lift {lift}");
        }
    }
    let map = row([(-1, -4), (0, 0), (1, 6), (3, 23)]);
    assert_eq!(
        map.smooth_uphill_status(A),
        Some(SmoothUphillStatus::Inferred)
    );
    assert!(map.links().values().all(|link| link.travel == Travel::Walk));
    assert!(map.traversals().values().all(|v| *v == Traversal::Walk));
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
    assert!(revised.ramps().contains_key(&(C, D)));
    for (a, b) in [(A, B), (B, A)] {
        let link = LinkId::Neighbor(a, b);
        assert_eq!(revised.traversal(link), before.traversal(link));
        assert_eq!(
            revised.obstructed_floors().get(&a),
            before.obstructed_floors().get(&a)
        );
    }
}

/// A wide body beside a ramp stands against a Wall and under a floor at once. Both
/// touch it from the start, so the wall is named: it goes into the exact search first.
#[test]
fn an_exact_tie_names_the_explicit_wall_before_the_floor_above() {
    let authored = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                body_width_mm: 1900,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(true),
            Edit::Paint(A, cell(0, 0, 0)),
            Edit::Paint(B, cell(1, 0, -10)),
            Edit::Paint(C, cell(0, 0, 70)),
            Edit::SetFinish(A, B, Finish::Ramp),
        ])
        .unwrap();
    let authored = explicit_perimeter::with_perimeter(&authored, 70);
    let map = authored.compile();
    assert_eq!(map.ramps().len(), 1);
    let cause = map.obstructed_floors().get(&A);
    // Independently verify the reported typed ID names an actual saved Wall.
    match cause {
        Some(Obstruction::AuthoredBoundary(edge, id)) => {
            let boundary = authored.boundaries()[edge];
            assert_eq!((boundary.id, boundary.kind), (*id, BoundaryKind::Wall));
        }
        _ => panic!("expected Wall before the tied floor: {cause:?}"),
    }
}
