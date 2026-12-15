//! #111 R1c synthetic public-kernel probe. No external projects.
use bdrpg::dungeon::{
    Dungeon, Edit, NodeId as N, Transition, TransitionId as T, TransitionKind as Kind,
};
use bdrpg::layout::{LayoutEdit as L, Surface, SurfaceId as S, SurfaceRef};
use bdrpg::metrics::Dimensions as D;
use bdrpg::navigation::{FollowError as F, LinkId as K, Obstruction as O, Traversal as V};
use bdrpg::spatial::{Cell, Elevation as E};

fn floor(id: u64, x: i32, z: i32, h: i32) -> Edit {
    Edit::Paint(
        N(id),
        Cell {
            x,
            z,
            level: E::from_tenths(h).unwrap(),
        },
    )
}
fn roof(id: u64, min: [i64; 2], max: [i64; 2], h: i32) -> Edit {
    Edit::Layout(L::AddSurface(
        S(id),
        Surface {
            min,
            max,
            level: E::from_tenths(h).unwrap(),
        },
    ))
}
fn seam() {
    let mut cases = 0;
    let mut calls = 0;
    let mut old_wrong = 0;
    // Engineered a second set of transverse tangencies and <1/32000mm penetrations.
    for (z, sign, c, w, d, j) in [
        (0, 1, 1910, 955, 28, 21),
        (-2147483645, 1, 1912, 956, 28, 21),
        (-2147483645, -1, 1910, 955, 28, 21),
        (2147483645, 1, 1910, 955, 28, 21),
        (2147483645, -1, 1912, 956, 28, 21),
        (-2147483645, 1, 1901, 414, 65534, 39903),
        (-2147483645, -1, 1901, 414, 65534, 39903),
        (2147483645, 1, 1901, 414, 65534, 39903),
        (2147483645, -1, 1901, 414, 65534, 39903),
    ] {
        for edge in [j - 1, j, j + 1] {
            for transpose in [false, true] {
                for side in [false, true] {
                    for reverse in [false, true] {
                        let origin = i64::from(z) * d;
                        let (z0, z1) = if sign > 0 {
                            (origin + edge, origin + d)
                        } else {
                            (origin, origin + d - edge)
                        };
                        let overlap = (c + w) * d - 2 * c * edge;
                        let blocked = overlap > 0;
                        let pos = |x, z| if transpose { [z, x] } else { [x, z] };
                        let paint = |id, x, z, h| {
                            if transpose {
                                floor(id, z, x, h)
                            } else {
                                floor(id, x, z, h)
                            }
                        };
                        let (src, dst) = if reverse {
                            (N(8), N(20))
                        } else {
                            (N(20), N(8))
                        };
                        let mut edits = vec![
                            Edit::SetDimensions(D {
                                cell_mm: c as _,
                                body_width_mm: w as _,
                                ..D::default()
                            }),
                            Edit::Layout(L::SetSubdivisions(d as _)),
                            if side {
                                paint(1, 1, z - sign, 7)
                            } else {
                                paint(1, 2, z, 7)
                            },
                            paint(2, 1, z, 0),
                            paint(20, -7, z, -10),
                            paint(21, -20, z, 0),
                            paint(30, 8, z, 0),
                            paint(31, 9, z, 0),
                            roof(1, pos(-5 * d, z0), pos(d, z1), 70),
                            roof(9, pos(-5 * d, z0), pos(d, z1), 70),
                            roof(10, pos(8 * d, z0), pos(10 * d, z1), 70),
                        ];
                        for i in 3..=8 {
                            edits.push(paint(i, 3 - i as i32, z, 0));
                        }
                        edits.extend([
                            Edit::AddTransition(Transition {
                                id: T(1),
                                from: src,
                                to: dst,
                                kind: Kind::Stair,
                            }),
                            Edit::SetStairRun(T(1), true),
                            Edit::AddTransition(Transition {
                                id: T(2),
                                from: N(21),
                                to: N(8),
                                kind: Kind::Portal,
                            }),
                        ]);
                        let before = Dungeon::default().edited(&edits).unwrap();
                        let off = before.compile();
                        let on = before
                            .edited(&[Edit::SetSmoothUphill(N(2), true)])
                            .unwrap()
                            .compile();
                        assert_eq!(off.links(), on.links());
                        assert_eq!(off.stair_flight(T(1)), on.stair_flight(T(1)));
                        assert_eq!(on.ramps().len(), 1);
                        let cause = O::Surface(SurfaceRef::Custom(S(1)));
                        let refusal = V::Blocked(cause);
                        assert_eq!(
                            on.try_preview_at(N(30)).err(),
                            off.try_preview_at(N(30)).err()
                        );
                        assert_eq!(
                            on.traversal(K::Neighbor(N(30), N(31))),
                            off.traversal(K::Neighbor(N(30), N(31)))
                        );
                        let old = off.try_preview_at(N(8)).is_err();
                        if old != blocked {
                            old_wrong += 1;
                        }
                        for i in 3..=8 {
                            assert_eq!(
                                on.try_preview_at(N(i)).err(),
                                blocked.then_some(F::Blocked(cause))
                            );
                            for (a, b) in [(N(i - 1), N(i)), (N(i), N(i - 1))] {
                                let k = K::Neighbor(a, b);
                                assert_eq!(
                                    on.traversal(k),
                                    Some(&if blocked { refusal } else { V::Walk })
                                );
                                if let Ok(mut p) = on.try_preview_at(a) {
                                    let mut n = 0;
                                    let result = p.try_follow(k, |_| {
                                        n += 1;
                                        false
                                    });
                                    assert_eq!(
                                        result,
                                        Err(if blocked {
                                            F::Blocked(cause)
                                        } else {
                                            F::Denied
                                        })
                                    );
                                    assert_eq!(n, usize::from(!blocked));
                                    assert_eq!(p.current(), a);
                                    calls += 1;
                                    if !blocked {
                                        assert!(p.follow(k));
                                        assert_eq!(p.current(), b);
                                    }
                                }
                            }
                        }
                        let f = K::Transition(T(1));
                        let q = K::Transition(T(2));
                        assert_eq!(
                            on.traversal(f),
                            Some(&if old || blocked { refusal } else { V::Stair })
                        );
                        assert_eq!(
                            on.traversal(q),
                            Some(&if blocked { refusal } else { V::Portal })
                        );
                        let mut p = on.try_preview_at(N(21)).unwrap();
                        assert_eq!(
                            p.try_follow(q, |_| {
                                assert!(!blocked);
                                true
                            }),
                            if blocked {
                                Err(F::Blocked(cause))
                            } else {
                                Ok(())
                            }
                        );
                        assert_eq!(p.current(), if blocked { N(21) } else { N(8) });
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(old_wrong, 72);
    println!("seam {cases} maps: 6 flat stops, {old_wrong} genuine legacy disagreements, {calls} refusal/permission probes, both axes, both flight directions, portal, tie and disconnected controls passed");
}

fn bridges() {
    let mut n = 0;
    for c in [1937, 2003, 3303] {
        for w in [1, 421, 773, c - 1] {
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                for x in [i32::MIN + 3, 0, i32::MAX - 3] {
                    // Lower path enters a continuous incline laterally under the middle, exactly below the center.
                    // Upper floor rises 200 mm over c. Lowest occupied y above lower is 2000 - w*100/c mm.
                    let clear = 2000 - (100 * w + c - 1) / c;
                    for height in [clear, clear + 1] {
                        let dims = D {
                            cell_mm: c as _,
                            body_width_mm: w as _,
                            body_height_mm: height as _,
                            ..D::default()
                        };
                        let plain = Dungeon::default()
                            .edited(&[
                                Edit::SetDimensions(dims),
                                floor(1, x - dx, x - dz, 72),
                                floor(2, x, x, 80),
                                floor(3, x + dx, x + dz, 88),
                                floor(4, x, x, 0),
                                floor(5, x + dz, x - dx, 0),
                                floor(6, x - dz, x + dx, 0),
                            ])
                            .unwrap();
                        let m = plain
                            .edited(&[
                                Edit::SetSmoothUphill(N(1), true),
                                Edit::SetSmoothUphill(N(2), true),
                            ])
                            .unwrap()
                            .compile();
                        assert_eq!(m.ramps().len(), 2);
                        assert_eq!(m.smooth_runs().len(), 1);
                        let supported = 2.0 + 0.1 * (w as f64) / (c as f64);
                        assert!((m.standing_center(N(2)).unwrap()[1] - supported).abs() < 1e-12);
                        let blocked = c * height > 2000 * c - 100 * w;
                        assert_eq!(m.try_preview_at(N(4)).is_err(), blocked);
                        for i in [5, 6] {
                            let mut p = m.try_preview_at(N(i)).unwrap();
                            let hit = p.try_follow(K::Neighbor(N(i), N(4)), |_| {
                                assert!(!blocked);
                                true
                            });
                            assert_eq!(
                                hit,
                                if blocked {
                                    Err(F::Blocked(O::Surface(SurfaceRef::Floor(N(2)))))
                                } else {
                                    Ok(())
                                }
                            );
                            if !blocked {
                                assert!(p.follow(K::Neighbor(N(4), N(i))));
                            }
                        }
                        n += 1;
                    }
                }
            }
        }
    }
    println!("underpasses {n} maps: odd widths, two approaches, integer-mm threshold either side, toe/crest plane and upper support passed");
}
fn main() {
    seam();
    bridges();
}
