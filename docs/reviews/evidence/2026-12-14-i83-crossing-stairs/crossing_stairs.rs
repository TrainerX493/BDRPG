use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{LinkId, Obstruction, Traversal};
use bdrpg::spatial::Cell;

#[test]
fn crossing_stairs_clear_exactly_the_gap_between_their_first_treads() {
    let lower = TransitionId(1);
    let upper = TransitionId(2);
    let stair = |id, from, to| {
        Edit::AddTransition(Transition {
            id,
            from: NodeId(from),
            to: NodeId(to),
            kind: TransitionKind::Stair,
        })
    };
    let blocked = Traversal::Blocked(Obstruction::StairTread(upper));
    // The first treads rise 700/3 mm each and cross with exactly 1800 mm of headroom.
    for base in [0, 1] {
        for (body_height_mm, expected) in [(1801, blocked), (1800, Traversal::Stair)] {
            let map = Dungeon::default()
                .edited(&[
                    Edit::SetDimensions(Dimensions {
                        elevation_mm: 100,
                        body_height_mm,
                        ..Dimensions::default()
                    }),
                    Edit::Paint(NodeId(1), Cell::new(0, 0, base)),
                    Edit::Paint(NodeId(2), Cell::new(5, 0, base + 7)),
                    Edit::Paint(NodeId(3), Cell::new(1, -1, base + 18)),
                    Edit::Paint(NodeId(4), Cell::new(1, 2, base + 25)),
                    stair(lower, 1, 2),
                    stair(upper, 3, 4),
                    Edit::SetStairRun(lower, true),
                    Edit::SetStairRun(upper, true),
                ])
                .unwrap()
                .compile();
            assert_eq!(
                map.traversal(LinkId::Transition(lower)),
                Some(&expected),
                "base {base}, body {body_height_mm} mm"
            );
        }
    }
}
