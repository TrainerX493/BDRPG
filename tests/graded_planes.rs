use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Traversal};
use bdrpg::spatial::{Cell, Elevation};

const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const C: NodeId = NodeId(3);
const SIDE: NodeId = NodeId(4);
const REAR: NodeId = NodeId(5);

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

fn slope(x: i32, dimensions: Dimensions) -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::SetDimensions(dimensions),
            Edit::Paint(REAR, cell(x - 1, 0, 0)),
            Edit::Paint(A, cell(x, 0, 0)),
            Edit::Paint(B, cell(x + 1, 0, 6)),
            Edit::Paint(C, cell(x + 2, 0, 12)),
            Edit::Paint(SIDE, cell(x + 1, 1, 6)),
            Edit::SetSmoothUphill(A, true),
            Edit::SetSmoothUphill(B, true),
        ])
        .unwrap()
}

#[test]
fn continuous_smooth_run_uses_center_anchors_and_actual_support_through_each_stop() {
    let map = slope(0, Dimensions::default()).compile();
    let run = map.smooth_runs();
    assert_eq!(run.len(), 1);
    assert_eq!((run[0].from, run[0].to), (A, C));
    assert_eq!(run[0].bounds.min, [1.0, 0.0, 0.0]);
    assert_eq!(run[0].bounds.max, [5.0, 0.3, 2.0]);
    assert_eq!(map.graded_floor_flats(A).unwrap()[0].max, [1.0, 0.0, 2.0]);
    assert!(map.graded_floor_flats(B).unwrap().is_empty());
    assert_eq!(map.graded_floor_flats(C).unwrap()[0].min, [5.0, 0.3, 0.0]);
    assert!(map.graded_floor_flats(SIDE).is_none());
    for (id, y) in [(A, 0.01875), (B, 0.16875), (C, 0.3)] {
        assert_eq!(map.standing_center(id).unwrap()[1], y);
    }
    let ab = map.walk_route(LinkId::Neighbor(A, B)).unwrap();
    let bc = map.walk_route(LinkId::Neighbor(B, C)).unwrap();
    assert_eq!(ab.points(), &[[1.0, 0.01875, 1.0], [3.0, 0.16875, 1.0]]);
    assert_eq!(
        bc.points(),
        &[[3.0, 0.16875, 1.0], [4.75, 0.3, 1.0], [5.0, 0.3, 1.0]]
    );
    for (from, to, route) in [(A, B, ab), (B, C, bc)] {
        let back = map.walk_route(LinkId::Neighbor(to, from)).unwrap();
        assert!(back.points().iter().eq(route.points().iter().rev()));
    }
    let mut p = map.try_preview_at(A).unwrap();
    for (from, to) in [(A, B), (B, C), (C, B), (B, A)] {
        assert_eq!(p.current(), from);
        p.try_follow(LinkId::Neighbor(from, to), |_| true).unwrap();
        assert_eq!(p.current(), to);
    }
}

#[test]
fn entering_the_toe_and_a_side_joins_the_same_supported_standing_pose() {
    let map = slope(0, Dimensions::default()).compile();
    let rear = map.walk_route(LinkId::Neighbor(REAR, A)).unwrap();
    assert_eq!(
        rear.points(),
        &[[-1.0, 0.0, 1.0], [0.75, 0.0, 1.0], [1.0, 0.01875, 1.0]]
    );
    let side = map.walk_route(LinkId::Neighbor(B, SIDE)).unwrap();
    assert_eq!(
        side.points(),
        &[
            [3.0, 0.16875, 1.0],
            [3.0, 0.16875, 2.25],
            [3.0, 0.15, 2.25],
            [3.0, 0.15, 3.0]
        ]
    );
    let back = map.walk_route(LinkId::Neighbor(SIDE, B)).unwrap();
    assert!(back.points().iter().eq(side.points().iter().rev()));
    for (from, to) in [(REAR, A), (A, REAR), (B, SIDE), (SIDE, B)] {
        assert_eq!(
            map.traversal(LinkId::Neighbor(from, to)),
            Some(&Traversal::Walk)
        );
    }
}

#[test]
fn roof_exact_fit_and_one_mm_overlap_follow_the_highest_support() {
    for x in [i32::MIN + 1, -1, 0, i32::MAX - 2] {
        for height in [1865, 1866, 1867] {
            let at = i64::from(x) * 8;
            let map = slope(
                x,
                Dimensions {
                    body_height_mm: height,
                    elevation_mm: 240,
                    ..Dimensions::default()
                },
            )
            .edited(&[
                Edit::Layout(LayoutEdit::SetSubdivisions(8)),
                Edit::Layout(LayoutEdit::AddSurface(
                    SurfaceId(1),
                    Surface {
                        min: [at, 0],
                        max: [at + 5, 8],
                        level: level(80),
                    },
                )),
            ])
            .unwrap()
            .compile();
            assert!(map.obstructed_floors().is_empty());
            let roof = Obstruction::Surface(SurfaceRef::Custom(SurfaceId(1)));
            for (from, to) in [(A, B), (B, A)] {
                let link = LinkId::Neighbor(from, to);
                let actual = map.try_preview_at(from).unwrap().try_follow(link, |_| {
                    assert!(height <= 1866, "must check the roof before permission");
                    true
                });
                assert_eq!(
                    actual,
                    if height <= 1866 {
                        Ok(())
                    } else {
                        Err(FollowError::Blocked(roof))
                    }
                );
            }
        }
    }
}

#[test]
fn a_thin_profile_preserves_an_underpass_and_still_checks_actual_headroom() {
    let below = NodeId(10);
    let entrance = NodeId(11);
    for (ticks, clears) in [(-68, true), (-66, false)] {
        let dungeon = slope(0, Dimensions::default())
            .edited(&[
                Edit::Paint(below, cell(1, 0, ticks)),
                Edit::Paint(entrance, cell(1, -1, ticks)),
            ])
            .unwrap();
        // The original underpass fixture isolates the old narrow graph policy.
        let map = dungeon.compile_with_ordinary_step_mm(250);
        let link = LinkId::Neighbor(entrance, below);
        let y = map.dimensions().height(level(ticks));
        assert_eq!(map.standing_center(below).unwrap(), [3.0, y, 1.0]);
        assert!(map.graded_floor_flats(below).is_none());
        assert_eq!(map.smooth_runs().len(), 1);
        if clears {
            assert!(!map.obstructed_floors().contains_key(&below));
            assert_eq!(map.traversal(link), Some(&Traversal::Walk));
        } else {
            let above = Obstruction::Surface(SurfaceRef::Floor(B));
            assert_eq!(map.obstructed_floors().get(&below), Some(&above));
            assert_eq!(map.traversal(link), Some(&Traversal::Blocked(above)));
        }
    }
}

#[test]
fn a_side_step_walks_its_actual_rise_without_creating_or_redirecting_a_link() {
    let map = slope(0, Dimensions::default())
        .edited(&[Edit::Erase(SIDE), Edit::Paint(NodeId(6), cell(1, 1, -4))])
        .unwrap()
        .compile();
    let side = NodeId(6);
    assert_eq!(map.smooth_runs().len(), 1);
    // Onto the ramp's 168.75 mm support, not B's authored 150 mm.
    let route = map.walk_route(LinkId::Neighbor(side, B)).unwrap();
    assert_eq!(
        route.points(),
        &[
            [3.0, -0.1, 3.0],
            [3.0, -0.1, 2.25],
            [3.0, 0.16875, 2.25],
            [3.0, 0.16875, 1.0]
        ]
    );
    for (from, to) in [(B, side), (side, B)] {
        let id = LinkId::Neighbor(from, to);
        assert!(map.links().contains_key(&id));
        let mut player = map.try_preview_at(from).unwrap();
        assert_eq!(player.try_follow(id, |_| true), Ok(()));
        assert_eq!(player.current(), to);
    }
}

#[test]
fn intersecting_profiles_are_dormant_but_opposite_halves_can_share_a_real_center() {
    use bdrpg::navigation::SmoothUphillStatus::{Inferred, Junction};
    for (c, reason) in [(cell(1, -1, 0), Junction), (cell(2, 0, 0), Inferred)] {
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::Paint(A, cell(0, 0, 0)),
                Edit::Paint(B, cell(1, 0, 6)),
                Edit::Paint(C, c),
                Edit::SetSmoothUphill(A, true),
                Edit::SetSmoothUphill(C, true),
            ])
            .unwrap();
        let map = dungeon.compile();
        assert_eq!(map.smooth_uphill_status(A), Some(reason));
        assert_eq!(map.smooth_uphill_status(C), Some(reason));
        assert_eq!(map.standing_center(B).unwrap()[1], 0.15);
        assert_eq!(map.links().len(), 4);
        if reason == Inferred {
            assert_eq!(map.smooth_runs().len(), 2);
            assert!(map.graded_floor_flats(B).unwrap().is_empty());
        } else {
            assert!(map.smooth_runs().is_empty());
            assert!(map.graded_floor_flats(B).is_none());
        }
        let after = dungeon
            .edited(&[Edit::SetSmoothUphill(C, false)])
            .unwrap()
            .compile();
        assert_eq!(after.smooth_uphill_status(A), Some(Inferred));
        assert_eq!(after.smooth_runs().len(), 1);
    }
}

#[test]
fn exact_standing_clearance_uses_supported_foot_at_toe_middle_and_crest() {
    for (id, x, y, height, roof) in [
        (A, 0, 0.018, 1806, 76),
        (B, 1, 0.162, 1806, 82),
        (C, 2, 0.288, 1800, 87),
    ] {
        for size in [height, height + 1] {
            let map = slope(
                0,
                Dimensions {
                    elevation_mm: 240,
                    body_height_mm: size,
                    ..Dimensions::default()
                },
            )
            .edited(&[Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(1),
                Surface {
                    min: [4 * x, 0],
                    max: [4 * x + 4, 4],
                    level: level(roof),
                },
            ))])
            .unwrap()
            .compile();
            assert_eq!(map.standing_center(id).unwrap()[1], y);
            assert_eq!(
                map.try_preview_at(id).err(),
                (size > height).then_some(FollowError::Blocked(Obstruction::Surface(
                    SurfaceRef::Custom(SurfaceId(1))
                )),)
            );
        }
    }
}
