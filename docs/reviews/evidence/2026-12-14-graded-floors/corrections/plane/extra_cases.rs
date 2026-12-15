use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Traversal};
use bdrpg::spatial::{Cell, Elevation};

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

#[test]
fn the_actual_side_rise_exactly_fits_or_misses_by_one_mm_in_both_directions() {
    let [a, b, c, side] = [NodeId(1), NodeId(2), NodeId(3), NodeId(4)];
    for width in [500, 520] {
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    body_width_mm: width,
                    ..Dimensions::default()
                }),
                Edit::Paint(a, cell(0, 0, 0)),
                Edit::Paint(b, cell(1, 0, 8)),
                Edit::Paint(c, cell(2, 0, 16)),
                Edit::Paint(side, cell(1, 1, -1)),
                Edit::SetSmoothUphill(a, true),
                Edit::SetSmoothUphill(b, true),
            ])
            .unwrap();
        let map = dungeon.compile();
        assert_eq!(map.smooth_runs().len(), 1);
        assert_eq!(
            map.standing_center(b).unwrap()[1],
            if width == 500 { 0.225 } else { 0.226 }
        );
        assert_eq!(map.standing_center(side).unwrap()[1], -0.025);
        for (from, to) in [(b, side), (side, b)] {
            let link = LinkId::Neighbor(from, to);
            assert!(map.links().contains_key(&link));
            let mut p = map.try_preview_at(from).unwrap();
            let mut permission = 0;
            let outcome = p.try_follow(link, |_| {
                permission += 1;
                true
            });
            if width == 500 {
                assert_eq!((outcome, permission, p.current()), (Ok(()), 1, to));
            } else {
                let cause = Obstruction::Surface(SurfaceRef::Floor(b));
                assert_eq!(
                    (outcome, permission, p.current()),
                    (Err(FollowError::Blocked(cause)), 0, from)
                );
            }
        }
    }
}

#[test]
fn a_long_uniform_run_merges_until_its_first_real_change_in_pitch() {
    let [a, b, c, d, e] = [NodeId(1), NodeId(2), NodeId(3), NodeId(4), NodeId(5)];
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::Paint(a, cell(0, 0, 0)),
            Edit::Paint(b, cell(1, 0, 6)),
            Edit::Paint(c, cell(2, 0, 12)),
            Edit::Paint(d, cell(3, 0, 18)),
            Edit::Paint(e, cell(4, 0, 22)),
            Edit::SetSmoothUphill(a, true),
            Edit::SetSmoothUphill(b, true),
            Edit::SetSmoothUphill(c, true),
            Edit::SetSmoothUphill(d, true),
        ])
        .unwrap();
    let map = dungeon.compile();
    let runs = map.smooth_runs();
    assert_eq!(runs.len(), 2);
    assert_eq!(
        (runs[0].from, runs[0].to, runs[1].from, runs[1].to),
        (a, d, d, e)
    );
    assert_eq!(runs[0].bounds.max[0], runs[1].bounds.min[0]);
    assert_eq!(runs[0].bounds.max[1], runs[1].bounds.min[1]);
    let link = map.walk_route(LinkId::Neighbor(c, d)).unwrap();
    assert_eq!(
        link.points(),
        &[[5.0, 0.31875, 1.0], [6.75, 0.45, 1.0], [7.0, 0.4625, 1.0]]
    );
}

#[test]
fn a_one_way_portal_checks_the_real_support_and_does_not_create_a_reverse_arc() {
    let [a, b, c, remote] = [NodeId(1), NodeId(2), NodeId(3), NodeId(4)];
    let id = TransitionId(1);
    for height in [1806, 1807] {
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    body_height_mm: height,
                    elevation_mm: 240,
                    ..Dimensions::default()
                }),
                Edit::Paint(a, cell(0, 0, 0)),
                Edit::Paint(b, cell(1, 0, 6)),
                Edit::Paint(c, cell(2, 0, 12)),
                Edit::Paint(remote, cell(-30, -30, 0)),
                Edit::SetSmoothUphill(a, true),
                Edit::SetSmoothUphill(b, true),
                Edit::AddTransition(Transition {
                    id,
                    from: remote,
                    to: b,
                    kind: TransitionKind::Portal,
                }),
                Edit::Layout(LayoutEdit::AddSurface(
                    SurfaceId(1),
                    Surface {
                        min: [4, 0],
                        max: [8, 4],
                        level: Elevation::from_tenths(82).unwrap(),
                    },
                )),
            ])
            .unwrap();
        let map = dungeon.compile();
        let link = LinkId::Transition(id);
        assert_eq!(map.standing_center(b).unwrap()[1], 0.162);
        assert!(!map.links().values().any(|l| l.from == b && l.to == remote));
        let mut p = map.try_preview_at(remote).unwrap();
        let mut permission = 0;
        let outcome = p.try_follow(link, |_| {
            permission += 1;
            true
        });
        if height == 1806 {
            assert_eq!(map.traversal(link), Some(&Traversal::Portal));
            assert_eq!((outcome, permission, p.current()), (Ok(()), 1, b));
        } else {
            let cause = Obstruction::Surface(SurfaceRef::Custom(SurfaceId(1)));
            assert_eq!(map.traversal(link), Some(&Traversal::Blocked(cause)));
            assert_eq!(
                (outcome, permission, p.current()),
                (Err(FollowError::Blocked(cause)), 0, remote)
            );
        }
    }
}
