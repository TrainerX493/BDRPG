use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Traversal};
use bdrpg::spatial::Cell;

#[test]
fn crossing_verdicts() {
    let stair = |id, from, to| {
        Edit::AddTransition(Transition {
            id: TransitionId(id),
            from: NodeId(from),
            to: NodeId(to),
            kind: TransitionKind::Stair,
        })
    };
    let id = LinkId::Transition(TransitionId(1));
    let roof = Obstruction::StairTread(TransitionId(2));
    println!("base,rise,lower_from,upper_from,body_mm,physical,permission_calls,actor,matches");
    for base in [
        i16::MIN,
        -32000,
        -1000,
        -18,
        -1,
        0,
        1,
        232,
        1000,
        i16::MAX - 35,
    ] {
        for rise in [7, 17] {
            for (a, b) in [(1, 2), (2, 1)] {
                for (c, d) in [(3, 4), (4, 3)] {
                    for body_height_mm in [1799, 1800, 1801] {
                        let map = Dungeon::default()
                            .edited(&[
                                Edit::SetDimensions(Dimensions {
                                    elevation_mm: 100,
                                    body_height_mm,
                                    ..Dimensions::default()
                                }),
                                Edit::Paint(NodeId(1), Cell::new(0, 0, base)),
                                Edit::Paint(NodeId(2), Cell::new(11, 0, base + rise)),
                                Edit::Paint(NodeId(3), Cell::new(1, -1, base + 18)),
                                Edit::Paint(NodeId(4), Cell::new(1, 6, base + 18 + rise)),
                                stair(1, a, b),
                                stair(2, c, d),
                                Edit::SetStairRun(TransitionId(1), true),
                                Edit::SetStairRun(TransitionId(2), true),
                                Edit::SetStart(Some(NodeId(a))),
                            ])
                            .unwrap()
                            .compile();
                        let mut actor = map.try_preview().unwrap();
                        let mut calls = 0;
                        let attempt = actor.try_follow(id, |_| {
                            calls += 1;
                            true
                        });
                        let clear = match map.traversal(id).copied().unwrap() {
                            Traversal::Stair => {
                                assert_eq!(attempt, Ok(()));
                                assert_eq!((calls, actor.current()), (1, NodeId(b)));
                                true
                            }
                            Traversal::Blocked(cause) if cause == roof => {
                                assert_eq!(attempt, Err(FollowError::Blocked(roof)));
                                assert_eq!((calls, actor.current()), (0, NodeId(a)));
                                false
                            }
                            other => panic!("unexpected verdict: {other:?}"),
                        };
                        let verdict = if clear { "Stair" } else { "StairTread(2)" };
                        println!(
                            "{base},{rise},{a},{c},{body_height_mm},{verdict},{calls},{},{}",
                            actor.current().0,
                            clear == (body_height_mm <= 1800)
                        );
                    }
                }
            }
        }
    }
}
