//! Public kernel behavior for precise heights and ordinary graded Tile Spaces.
#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Traversal};
use bdrpg::spatial::{Cell, Elevation};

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
    let compiled = map.compile();
    assert_eq!(
        compiled.traversal(LinkId::Neighbor(A, B)),
        Some(&Traversal::Walk)
    );
    assert!(!compiled.links().contains_key(&LinkId::Neighbor(A, C)));
    let roof = NodeId(99);
    let sheltered = map.edited(&[Edit::Paint(roof, cell(0, 0, 41))]).unwrap();
    let clear = sheltered.compile();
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
