//! Separate the ordinary neighbor limit from an actual fractional support transfer (#126/#162).
#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::SurfaceRef;
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};

const A: NodeId = NodeId(11);
const B: NodeId = NodeId(37);
const C: NodeId = NodeId(92);
const LANDING: NodeId = NodeId(115);

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

#[test]
fn actual_fractional_side_transfer_straddles_268_and_269_mm_on_the_same_graph() {
    let authored = Dungeon::default()
        .edited(&[
            Edit::SetExteriorWalls(false),
            Edit::Paint(A, cell(0, 0, 0)),
            Edit::Paint(B, cell(1, 0, 6)),
            Edit::Paint(C, cell(2, 0, 12)),
            Edit::Paint(LANDING, cell(1, 1, -4)),
            Edit::SetSmoothUphill(A, true),
            Edit::SetSmoothUphill(B, true),
        ])
        .unwrap();
    assert!(authored.transitions().is_empty());
    assert!(authored.stair_runs().is_empty());
    let compile = |step_mm| {
        authored
            .edited(&[Edit::SetDimensions(Dimensions {
                step_mm,
                ..Dimensions::default()
            })])
            .unwrap()
            .compile()
    };
    let lower = compile(268);
    let upper = compile(269);
    assert_eq!(lower.dimensions().step_mm, 268);
    assert_eq!(upper.dimensions().step_mm, 269);
    assert_eq!(
        lower.dimensions(),
        Dimensions {
            step_mm: 268,
            ..upper.dimensions()
        }
    );
    assert_eq!(lower.floors(), upper.floors());
    assert_eq!(lower.links(), upper.links());
    assert_eq!(lower.ramps(), upper.ramps());
    assert_eq!(lower.smooth_runs(), upper.smooth_runs());

    // A, B, C's painted centers rise 150 mm per 2000 mm along X. The
    // 500-mm-wide body reaches 250 mm uphill of B's center. Its base therefore
    // rests 150 + (250 * 150 / 2000) = 168.75 mm above zero. LANDING is
    // flat at -100 mm, so the perpendicular support transfer is 268.75 mm,
    // not the 250-mm authored difference. The body leaves B at z=2.25 m
    // when its trailing edge just reaches the z=2 m shared side.
    let side_route = [
        [3., 0.16875, 1.],
        [3., 0.16875, 2.25],
        [3., -0.1, 2.25],
        [3., -0.1, 3.],
    ];
    let outbound = LinkId::Neighbor(B, LANDING);
    let inbound = LinkId::Neighbor(LANDING, B);
    let cause = Obstruction::Surface(SurfaceRef::Floor(B));
    for (map, expected) in [
        (&lower, Traversal::Blocked(cause)),
        (&upper, Traversal::Walk),
    ] {
        assert_eq!(map.floors().len(), 4);
        assert!(map.obstructed_floors().is_empty());
        assert!(map.boundaries().is_empty());
        assert!(map.generated_walls().is_empty());
        assert_eq!(map.smooth_runs().len(), 1);
        let run = map.smooth_runs()[0];
        assert_eq!((run.from, run.to, run.ascent), (A, C, Side::East));
        assert_eq!(map.standing_center(B), Some([3., 0.16875, 1.]));
        assert_eq!(map.standing_center(LANDING), Some([3., -0.1, 3.]));
        assert_eq!(map.links().len(), 6);
        for (from, to) in [(A, B), (B, A), (B, C), (C, B), (B, LANDING), (LANDING, B)] {
            let link = &map.links()[&LinkId::Neighbor(from, to)];
            assert_eq!((link.from, link.to, link.travel), (from, to, Travel::Walk));
        }
        // Keep physical support and published geometric route the same on both bounds.
        let out = map.walk_route(outbound).unwrap();
        let back = map.walk_route(inbound).unwrap();
        assert_eq!(out.points(), &side_route);
        assert!(back.points().iter().eq(side_route.iter().rev()));
        assert_eq!(map.traversal(outbound), Some(&expected));
        assert_eq!(map.traversal(inbound), Some(&expected));
        for (from, to) in [(A, B), (B, A), (B, C), (C, B)] {
            assert_eq!(
                map.traversal(LinkId::Neighbor(from, to)),
                Some(&Traversal::Walk)
            );
        }
    }

    for (from, link) in [(B, outbound), (LANDING, inbound)] {
        let mut player = lower.try_preview_at(from).unwrap();
        assert_eq!(
            player.try_follow(link, |_| true),
            Err(FollowError::Blocked(cause))
        );
        assert_eq!(player.current(), from);
    }
    let mut player = upper.try_preview_at(B).unwrap();
    player.try_follow(outbound, |_| true).unwrap();
    assert_eq!(player.current(), LANDING);
    player.try_follow(inbound, |_| true).unwrap();
    assert_eq!(player.current(), B);
}
