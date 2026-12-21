use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Traversal};
use bdrpg::spatial::{Cell, Elevation};

const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const C: NodeId = NodeId(3);
const R: NodeId = NodeId(4);

fn roof(id: u64, min: [i64; 2], max: [i64; 2]) -> Edit {
    Edit::Layout(LayoutEdit::AddSurface(
        SurfaceId(id),
        Surface {
            min,
            max,
            level: Elevation::from_level(7),
        },
    ))
}

fn roof_cause(id: u64) -> Obstruction {
    Obstruction::Surface(SurfaceRef::Custom(SurfaceId(id)))
}

fn check_flat_landing(cell: i64, width: i64, density: i64, xz: i32, j: i64) {
    let dz = i64::from(xz) * density;
    let dimensions = Dimensions {
        cell_mm: cell as u32,
        body_width_mm: width as u32,
        ..Dimensions::default()
    };
    let blocked = (cell + width) * density - 2 * cell * j > 0;
    for transpose in [false, true] {
        let orient = |mut coords: [i64; 2]| {
            if transpose {
                coords.swap(0, 1);
            }
            coords
        };
        let floor = |id, x, z, level| {
            let [x, z] = orient([x, z]);
            Edit::Paint(
                id,
                Cell {
                    x: i32::try_from(x).unwrap(),
                    z: i32::try_from(z).unwrap(),
                    level: Elevation::from_tenths(level).unwrap(),
                },
            )
        };
        for side_entry in [false, true] {
            let dz_tile = i64::from(xz);
            let branch = if side_entry {
                [1, dz_tile + 1]
            } else {
                [2, dz_tile]
            };
            let map = Dungeon::default()
                .edited(&[
                    Edit::SetDimensions(dimensions),
                    Edit::Layout(LayoutEdit::SetSubdivisions(density as u16)),
                    floor(A, 1, dz_tile, 0),
                    floor(B, branch[0], branch[1], 6),
                    floor(R, 0, dz_tile, 0),
                    floor(C, -1, dz_tile, 0),
                    Edit::SetSmoothUphill(A, true),
                    roof(3, orient([0, dz + j]), orient([density, dz + density])),
                    roof(5, orient([0, dz + j]), orient([density, dz + density])),
                ])
                .unwrap()
                .compile();
            assert!(map.ramps().contains_key(&A));
            let tag = (cell, width, density, xz, j, transpose, side_entry);
            let cause = roof_cause(3);
            assert_eq!(
                map.try_preview_at(R).err(),
                blocked.then_some(FollowError::Blocked(cause)),
                "{tag:?}"
            );
            let verdict = if blocked {
                Traversal::Blocked(cause)
            } else {
                Traversal::Walk
            };
            for (from, to) in [(A, R), (R, A), (R, C), (C, R)] {
                let link = LinkId::Neighbor(from, to);
                assert_eq!(
                    map.traversal(link),
                    Some(&verdict),
                    "{tag:?} {from:?}->{to:?}"
                );
                if from == R && blocked {
                    continue;
                }
                let mut player = map.try_preview_at(from).unwrap();
                let mut calls = 0;
                let outcome = player.try_follow(link, |_| {
                    calls += 1;
                    true
                });
                if blocked {
                    assert_eq!(
                        (outcome, calls, player.current()),
                        (Err(FollowError::Blocked(cause)), 0, from)
                    );
                } else {
                    assert_eq!((outcome, calls, player.current()), (Ok(()), 1, to));
                }
            }
        }
    }
}

#[test]
fn rear_and_side_landings_share_exact_grazing_with_every_incident_walk() {
    for origin in [-15, 0, i32::MIN + 1, i32::MAX - 1] {
        for j in [26, 27, 28] {
            check_flat_landing(1990, 1592, 30, origin, j);
        }
    }
}

#[test]
fn a_tiny_positive_subdivision_overlap_cannot_become_a_clear_flat_landing() {
    for origin in [0, i32::MIN + 1, i32::MAX - 1] {
        for j in [47_371, 47_372, 47_373] {
            check_flat_landing(1999, 891, 65_534, origin, j);
        }
    }
}

const EXTENSION_Z: i32 = -1_500_000_000;
const EXTENSION_DENSITY: i64 = 65_534;
const EXTENSION_FRINGE: i64 = 53_048;

fn extension_roof(id: u64, x0: i64, x1: i64, near_z: i64) -> Edit {
    let origin = i64::from(EXTENSION_Z) * EXTENSION_DENSITY;
    roof(id, [x0, origin + near_z], [x1, origin + EXTENSION_DENSITY])
}

fn flat_extension(surfaces: &[Edit]) -> Dungeon {
    let [d, e, f] = [NodeId(5), NodeId(6), NodeId(7)];
    let mut edits = vec![
        Edit::SetDimensions(Dimensions {
            cell_mm: 1404,
            body_width_mm: 869,
            ..Dimensions::default()
        }),
        Edit::Layout(LayoutEdit::SetSubdivisions(EXTENSION_DENSITY as u16)),
        Edit::Paint(A, Cell::new(1, EXTENSION_Z, 0)),
        Edit::Paint(
            B,
            Cell {
                level: Elevation::from_tenths(6).unwrap(),
                ..Cell::new(2, EXTENSION_Z, 0)
            },
        ),
        Edit::Paint(R, Cell::new(0, EXTENSION_Z, 0)),
        Edit::Paint(C, Cell::new(-1, EXTENSION_Z, 0)),
        Edit::Paint(d, Cell::new(-2, EXTENSION_Z, 0)),
        Edit::Paint(e, Cell::new(-3, EXTENSION_Z, 0)),
        Edit::Paint(f, Cell::new(-4, EXTENSION_Z, 0)),
    ];
    edits.extend_from_slice(surfaces);
    Dungeon::default().edited(&edits).unwrap()
}

#[test]
fn promotion_follows_disagreeing_landings_but_not_beyond_an_agreeing_endpoint() {
    let [d, e, f] = [NodeId(5), NodeId(6), NodeId(7)];
    let density = EXTENSION_DENSITY;
    // Both fringes clear by 1/65534 mm: 53048 * 1404 / 65534 - (1404 + 869) / 2.
    // At this distant Z, ordinary binary64 gives a 1/4096 mm overlap instead.
    // Neither fringe lies on the half-mm lattice. #5 marks where the seam must stop.
    let plain = flat_extension(&[
        extension_roof(3, -2 * density, density, EXTENSION_FRINGE),
        extension_roof(5, -4 * density, -3 * density, EXTENSION_FRINGE),
    ]);
    let whole = plain
        .edited(&[Edit::Move(B, Cell::new(2, EXTENSION_Z, 1))])
        .unwrap();
    assert!(!whole.requires_v3());
    let whole = whole.compile();
    assert_eq!(
        whole.try_preview_at(R).err(),
        Some(FollowError::Blocked(roof_cause(3)))
    );
    assert_eq!(
        whole.traversal(LinkId::Neighbor(R, C)),
        Some(&Traversal::Blocked(roof_cause(3)))
    );
    let before = plain.compile();
    assert!(before.ramps().is_empty());
    for at in [R, C, d] {
        assert_eq!(
            before.try_preview_at(at).err(),
            Some(FollowError::Blocked(roof_cause(3)))
        );
    }
    assert!(
        before.try_preview_at(e).is_ok(),
        "E agrees with the exact scene"
    );
    assert_eq!(
        before.try_preview_at(f).err(),
        Some(FollowError::Blocked(roof_cause(5)))
    );
    let enabled = plain.edited(&[Edit::SetSmoothUphill(A, true)]).unwrap();
    let smooth = enabled.compile();
    assert_eq!(before.links(), smooth.links());
    let mut player = smooth.try_preview_at(A).unwrap();
    for (from, to) in [
        (A, R),
        (R, C),
        (C, d),
        (d, e),
        (e, d),
        (d, C),
        (C, R),
        (R, A),
    ] {
        assert!(
            smooth.try_preview_at(to).is_ok(),
            "must be able to stand at {to:?}"
        );
        assert!(
            player.follow(LinkId::Neighbor(from, to)),
            "{from:?}->{to:?}"
        );
        assert_eq!(player.current(), to);
    }
    assert_eq!(
        smooth.try_preview_at(f).err(),
        before.try_preview_at(f).err()
    );
    for (from, to) in [(e, f), (f, e)] {
        let link = LinkId::Neighbor(from, to);
        assert_eq!(
            smooth.traversal(link),
            Some(&Traversal::Blocked(roof_cause(5)))
        );
        assert_eq!(smooth.traversal(link), before.traversal(link));
    }
    let off = enabled
        .edited(&[Edit::SetSmoothUphill(A, false)])
        .unwrap()
        .compile();
    assert_eq!(off.obstructed_floors(), before.obstructed_floors());
    assert_eq!(off.traversals(), before.traversals());
}

#[test]
fn promoted_walk_orders_real_contacts_by_direction_before_permission() {
    let plain = flat_extension(&[
        extension_roof(3, 0, EXTENSION_DENSITY, EXTENSION_FRINGE),
        extension_roof(5, 4_000, 8_000, 0),
        extension_roof(6, -8_000, -4_000, 0),
        extension_roof(7, 4_000, 8_000, 0), // Exact contact tie below #7.
    ]);
    // Require the disagreement that promotes R's outgoing walks; ordinary
    // solve alone would not test the exact direction/tie rule below.
    assert_eq!(
        plain.compile().try_preview_at(R).err(),
        Some(FollowError::Blocked(roof_cause(3)))
    );
    let map = plain
        .edited(&[Edit::SetSmoothUphill(A, true)])
        .unwrap()
        .compile();
    for (from, to, cause) in [(R, C, roof_cause(5)), (C, R, roof_cause(6))] {
        let mut p = map.try_preview_at(from).unwrap();
        let link = LinkId::Neighbor(from, to);
        assert_eq!(
            p.try_follow(link, |_| panic!("collision precedes permission")),
            Err(FollowError::Blocked(cause))
        );
        assert_eq!(p.current(), from);
    }
}

#[test]
fn a_promoted_landing_cannot_bypass_clearance_by_taking_a_flight_or_portal() {
    let flight_start = NodeId(10);
    let portal_start = NodeId(11);
    let stair = TransitionId(1);
    let portal = TransitionId(2);
    // The earlier float solver gets the exact tangent and the tiny positive overlap
    // wrong in opposite directions. Preserve the legacy flight and do not reopen it.
    for (cell_mm, body_width_mm, density, z, j, exact_blocks) in [
        (1990, 1592, 30, 0, 27, false),
        (1999, 891, 65_534, i32::MAX - 1, 47_372, true),
    ] {
        let dimensions = Dimensions {
            cell_mm,
            body_width_mm,
            ..Dimensions::default()
        };
        let d = i64::from(density);
        let origin = i64::from(z) * d;
        for reverse in [false, true] {
            let (from, to) = if reverse {
                (R, flight_start)
            } else {
                (flight_start, R)
            };
            let plain = Dungeon::default()
                .edited(&[
                    Edit::SetDimensions(dimensions),
                    Edit::Layout(LayoutEdit::SetSubdivisions(density)),
                    Edit::Paint(R, Cell::new(0, z, 0)),
                    Edit::Paint(A, Cell::new(1, z, 0)),
                    Edit::Paint(
                        B,
                        Cell {
                            level: Elevation::from_tenths(6).unwrap(),
                            ..Cell::new(2, z, 0)
                        },
                    ),
                    Edit::Paint(flight_start, Cell::new(-2, z, -1)),
                    Edit::Paint(portal_start, Cell::new(-30, -30, 0)),
                    Edit::AddTransition(Transition {
                        id: stair,
                        from,
                        to,
                        kind: TransitionKind::Stair,
                    }),
                    Edit::SetStairRun(stair, true),
                    Edit::AddTransition(Transition {
                        id: portal,
                        from: portal_start,
                        to: R,
                        kind: TransitionKind::Portal,
                    }),
                    roof(3, [0, origin + j], [d, origin + d]),
                ])
                .unwrap();
            let before = plain.compile();
            let after = plain
                .edited(&[Edit::SetSmoothUphill(A, true)])
                .unwrap()
                .compile();
            let refused = Traversal::Blocked(roof_cause(3));
            assert!(after.ramps().contains_key(&A));
            assert_eq!(after.links(), before.links());
            assert_eq!(after.stair_flight(stair), before.stair_flight(stair));
            assert_eq!(
                before.traversal(LinkId::Transition(stair)),
                Some(&if exact_blocks {
                    Traversal::Stair
                } else {
                    refused
                })
            );
            assert_eq!(after.traversal(LinkId::Transition(stair)), Some(&refused));
            if let Ok(mut p) = after.try_preview_at(from) {
                assert_eq!(
                    p.try_follow(LinkId::Transition(stair), |_| panic!(
                        "a denied flight cannot ask permission"
                    )),
                    Err(FollowError::Blocked(roof_cause(3)))
                );
                assert_eq!(p.current(), from);
            }
            if exact_blocks {
                let preblocked = plain
                    .edited(&[roof(4, [-d, origin], [-d / 2, origin + d])])
                    .unwrap();
                let original = preblocked.compile();
                let graded = preblocked
                    .edited(&[Edit::SetSmoothUphill(A, true)])
                    .unwrap()
                    .compile();
                let earlier = Traversal::Blocked(roof_cause(4));
                assert_eq!(
                    original.traversal(LinkId::Transition(stair)),
                    Some(&earlier)
                );
                assert_eq!(graded.traversal(LinkId::Transition(stair)), Some(&earlier));
                assert_eq!(graded.stair_flight(stair), original.stair_flight(stair));
            }
            let mut p = after.try_preview_at(portal_start).unwrap();
            let mut calls = 0;
            let got = p.try_follow(LinkId::Transition(portal), |_| {
                calls += 1;
                true
            });
            assert!(!after
                .links()
                .values()
                .any(|l| l.from == R && l.to == portal_start));
            if exact_blocks {
                assert_eq!(
                    (got, calls, p.current()),
                    (Err(FollowError::Blocked(roof_cause(3))), 0, portal_start)
                );
            } else {
                assert_eq!((got, calls, p.current()), (Ok(()), 1, R));
            }
        }
    }
}
