//! Ordinary ramp at negative coordinates with a below-zero starting elevation.

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::navigation::{LinkId, Traversal};
use bdrpg::spatial::{Cell, Elevation};

#[test]
fn translated_west_ramp_preserves_exact_support_in_both_directions() {
    let (a, b) = (NodeId(11), NodeId(37));
    let cell = |x, ticks| Cell {
        x,
        z: 2,
        level: Elevation::from_tenths(ticks).unwrap(),
    };
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::Paint(a, cell(-3, -10)),
            Edit::Paint(b, cell(-4, 20)),
            Edit::SetExteriorWalls(false),
            Edit::SetSmoothUphill(a, true),
            Edit::SetStart(Some(a)),
        ])
        .unwrap();
    let graph = dungeon.compile();
    let dims = graph.dimensions();
    assert_eq!(dims.cell_mm, 2000);
    assert_eq!(dims.body_width_mm, 500);
    assert_eq!(dims.elevation_mm, 250);

    let out = LinkId::Neighbor(a, b);
    let back = LinkId::Neighbor(b, a);
    // The westward rise is 750 mm over 2000 mm. The uphill half-body
    // extends 250 mm: A stands at -250 + 750/8 mm, and the uphill edge
    // first reaches B's center when body-center x is -6750 mm.
    // All metre literals below are exactly representable as f64.
    let start = [-5.0, -0.15625, 5.0];
    let knee = [-6.75, 0.5, 5.0];
    let arrival = [-7.0, 0.5, 5.0];
    assert_eq!(
        graph.walk_route(out).unwrap().points(),
        &[start, knee, arrival]
    );
    assert_eq!(
        graph.walk_route(back).unwrap().points(),
        &[arrival, knee, start]
    );
    for (id, center) in [(a, start), (b, arrival)] {
        assert_eq!(graph.standing_center(id), Some(center));
        assert_eq!(graph.try_preview_at(id).unwrap().current(), id);
    }

    let mut preview = graph.try_preview().unwrap();
    assert_eq!(preview.current(), a);
    for (link, to) in [(out, b), (back, a)] {
        assert_eq!(graph.traversal(link), Some(&Traversal::Walk));
        assert_eq!(preview.try_follow(link, |_| true), Ok(()));
        assert_eq!(preview.current(), to);
    }
}
