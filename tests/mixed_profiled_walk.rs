//! Ordinary Walk with an overhead painted floor and its authored side Wall.
//! Fixed #162/#286 regression: the graph is unchanged by physical clearance.
#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::layout::SurfaceRef;
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{Block, FollowError, Link, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::collections::BTreeMap;

const A: NodeId = NodeId(11);
const B: NodeId = NodeId(37);
const ROOF: NodeId = NodeId(92);
const WALL: BoundaryId = BoundaryId(7);
const OUT: LinkId = LinkId::Neighbor(A, B);
const BACK: LinkId = LinkId::Neighbor(B, A);

fn cell(x: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z: 0,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

fn wall_cause() -> Obstruction {
    Obstruction::AuthoredBoundary(cell(0, 110).edge(Side::East), WALL)
}

fn roof_cause() -> Obstruction {
    Obstruction::Surface(SurfaceRef::Floor(ROOF))
}

fn check_walk(smooth: bool, has_wall: bool, body_height_mm: u32, expected: Traversal) {
    check_directional_walk(smooth, has_wall, body_height_mm, [expected; 2]);
}

fn check_directional_walk(
    smooth: bool,
    has_wall: bool,
    body_height_mm: u32,
    expected: [Traversal; 2],
) {
    // Authored default-scale geometry in integer mm: cells 2000, body half
    // width 250, A at y=0, B at y=750, roof at y=2750 over A. Its East Wall
    // is x=1900..2100, z=0..2000 with base y=2750. Roof to B rises 2000,
    // exceeding ordinary neighbor admission (1750), so A<->B is unique.
    let dims = Dimensions {
        body_height_mm,
        ..Dimensions::default()
    };
    assert_eq!(dims.cell_mm, 2000);
    assert_eq!(dims.body_width_mm, 500);
    assert_eq!(dims.elevation_mm, 250);
    assert_eq!(dims.wall_thickness_mm, 200);
    assert_eq!(dims.wall_height_mm, 3000);
    let boundary = Boundary {
        id: WALL,
        kind: BoundaryKind::Wall,
    };
    let mut authored = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(dims),
            Edit::SetExteriorWalls(false),
            Edit::Paint(A, cell(0, 0)),
            Edit::Paint(B, cell(1, 30)),
            Edit::Paint(ROOF, cell(0, 110)),
            Edit::SetStart(Some(A)),
            Edit::SetSmoothUphill(A, smooth),
        ])
        .unwrap();
    if has_wall {
        authored = authored
            .edited(&[Edit::SetBoundary(ROOF, Side::East, boundary)])
            .unwrap();
    }
    assert!(authored.transitions().is_empty());
    assert!(authored.stair_runs().is_empty());

    let map = authored.compile();
    let case = (smooth, has_wall, body_height_mm);
    assert_eq!(map.dimensions(), dims);
    assert_eq!(map.floors(), authored.floors());
    assert_eq!(map.floors().len(), 3);
    assert!(map.generated_walls().is_empty());
    assert_eq!(map.boundaries().len(), usize::from(has_wall));
    if has_wall {
        let actual = &map.boundaries()[0];
        assert_eq!(actual.edge, cell(0, 110).edge(Side::East));
        assert_eq!(actual.boundary, boundary);
        assert_eq!(
            actual.blocks,
            [Block {
                min: [1.9, 2.75, 0.],
                max: [2.1, 5.75, 2.],
            }]
        );
    }
    assert_eq!(
        map.links(),
        &BTreeMap::from([(OUT, A, B), (BACK, B, A)].map(|(key, from, to)| {
            (
                key,
                Link {
                    from,
                    to,
                    travel: Travel::Walk,
                },
            )
        }))
    );
    assert_eq!(map.traversals().len(), 2);

    // Independent body-base support from the authored incline and a 250 mm
    // forward half footprint: y=3/8*(x-750) through x=2750, then y=750.
    // The ordinary Step instead lifts vertically at x=1750.
    let route = if smooth {
        assert_eq!(map.ramps().len(), 1);
        let ramp = map.ramps()[&A];
        assert_eq!((ramp.from, ramp.to, ramp.ascent), (A, B, Side::East));
        assert_eq!(map.smooth_runs(), &[ramp]);
        vec![[1., 0.09375, 1.], [2.75, 0.75, 1.], [3., 0.75, 1.]]
    } else {
        assert!(map.ramps().is_empty());
        assert!(map.smooth_runs().is_empty());
        vec![
            [1., 0., 1.],
            [1.75, 0., 1.],
            [1.75, 0.75, 1.],
            [3., 0.75, 1.],
        ]
    };
    assert_eq!(map.walk_route(OUT).unwrap().points(), route.as_slice());
    assert!(map
        .walk_route(BACK)
        .unwrap()
        .points()
        .iter()
        .eq(route.iter().rev()));
    assert!(map.obstructed_floors().is_empty(), "{case:?}");
    for (id, pose) in [
        (A, route[0]),
        (B, *route.last().unwrap()),
        (ROOF, [1., 2.75, 1.]),
    ] {
        assert_eq!(map.standing_center(id), Some(pose), "{case:?} {id:?}");
        assert_eq!(map.try_preview_at(id).unwrap().current(), id);
    }

    for (key, verdict) in [OUT, BACK].into_iter().zip(expected) {
        assert_eq!(map.traversal(key), Some(&verdict), "{case:?} {key:?}");
    }
    match expected {
        [Traversal::Walk, Traversal::Walk] => {
            // One actual player follows both directions and stands at each
            // authored Tile Space; the route is not an autonomous Stair.
            let mut player = map.try_preview().unwrap();
            assert_eq!(player.current(), A);
            assert_eq!(player.try_follow(OUT, |_| true), Ok(()));
            assert_eq!(player.current(), B);
            assert_eq!(player.try_follow(BACK, |_| true), Ok(()));
            assert_eq!(player.current(), A);
        }
        [Traversal::Blocked(out_cause), Traversal::Blocked(back_cause)] => {
            // Both origins admit standing, but refusal must retain the
            // original Tile Space and the exact public obstruction identity.
            for (from, key, cause) in [(A, OUT, out_cause), (B, BACK, back_cause)] {
                let mut player = map.try_preview_at(from).unwrap();
                let before = player.current();
                assert_eq!(before, from);
                assert_eq!(
                    player.try_follow(key, |_| true),
                    Err(FollowError::Blocked(cause)),
                    "{case:?} {key:?}"
                );
                assert_eq!(player.current(), before, "{case:?} {key:?}");
            }
        }
        other => panic!("not an ordinary Walk verdict: {other:?}"),
    }
}

#[test]
fn ramp_wall_tangency_and_single_mm_overlap_have_distinct_verdicts() {
    // As the body clears the Wall at x=2350 its base is y=600.
    // H=2150 touches the lower Wall face with no positive overlap;
    // H=2151 crosses that face just before horizontal clearance.
    // The roof alone ends at body center x=2250, base y=562.5,
    // so even H=2151 passes under the roof without the Wall.
    check_walk(true, true, 2150, Traversal::Walk);
    check_walk(true, true, 2151, Traversal::Blocked(wall_cause()));
    check_walk(true, false, 2151, Traversal::Walk);
}

#[test]
fn mixed_ramp_wall_and_roof_keep_the_first_obstruction_in_both_directions() {
    // H=2300 first reaches y=2750 at x=1950 on the outbound gradient,
    // while overlapping both solids horizontally: authored Wall wins the tie.
    // Reverse travel encounters the expanded Wall at x=2350 before the
    // expanded roof at x=2250. Remove only the Wall to expose the roof cause.
    // These x positions are analytic expectations, not internal contact traces.
    check_walk(true, true, 2300, Traversal::Blocked(wall_cause()));
    check_walk(true, false, 2300, Traversal::Blocked(roof_cause()));
    // Keep both solids. H=2500 reaches the roof at body-base y=250 mm:
    // x=750+250*8/3=4250/3 mm, before the Wall's expanded near
    // face at x=1650. Reverse still encounters Wall at x=2350
    // before roof at x=2250. These are analytic thresholds, not traces.
    check_directional_walk(
        true,
        true,
        2500,
        [
            Traversal::Blocked(roof_cause()),
            Traversal::Blocked(wall_cause()),
        ],
    );
}

#[test]
fn ordinary_step_lift_in_the_same_scene_clears_touch_but_not_overlap() {
    // The flat-to-flat Step lift raises the body to y=750 while its
    // front reaches the shared face. At H=2000 its top just touches the
    // roof and Wall bases; H=2001 overlaps both. The authored Wall wins
    // the first equal entry outbound and the earlier horizontal entry back.
    check_walk(false, true, 2000, Traversal::Walk);
    check_walk(false, true, 2001, Traversal::Blocked(wall_cause()));
}
