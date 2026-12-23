//! Highest support under the body on ordinary flat, stepped and ramped walks (#162).
//!
//! The expected answers come from the authored heights and Smooth uphill choices
//! and the owner-approved rule in docs/ARCHITECTURE.md ("use the highest point on
//! the supporting surfaces under the flat footprint"), not from the compiled
//! collision representation. Bounded generated evidence, not a proof.
#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::SurfaceRef;
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::collections::BTreeMap;

/// Positions along the walk are whole multiples of 1/FINE of a half millimeter.
const FINE: i128 = 1 << 24;

/// A, B, then every neighbor of either, as offsets along and across the walk.
const SITES: [[i32; 2]; 8] = [
    [0, 0],
    [1, 0],
    [-1, 0],
    [2, 0],
    [0, -1],
    [0, 1],
    [1, -1],
    [1, 1],
];
const IDS: [u64; 8] = [11, 37, 92, 5, 115, 7, 61, 43];

#[derive(Clone, Copy, Debug)]
struct Case {
    dims: Dimensions,
    ticks: [i32; 8],
    smooth: [bool; 8],
    /// Walk direction, and where A is.
    ahead: Side,
    origin: [i32; 2],
}

/// Heights are tenths of a millimeter times the cell width in half millimeters
/// times FINE, so every face, center and sample below is a whole number.
struct Terrain {
    cell: i128,
    body: i128,
    /// Height at the center, and the change from there to each face:
    /// [behind, ahead] along the walk and [left, right] across it.
    tiles: [(i128, [i128; 4]); 2],
}

fn offset(ahead: Side, along: i32, across: i32) -> [i32; 2] {
    match ahead {
        Side::East => [along, across],
        Side::West => [-along, -across],
        Side::South => [-across, along],
        Side::North => [across, -along],
    }
}

impl Case {
    fn cell(&self, site: usize) -> Cell {
        let [along, across] = SITES[site];
        let [x, z] = offset(self.ahead, along, across);
        Cell {
            x: self.origin[0] + x,
            z: self.origin[1] + z,
            level: Elevation::from_tenths(self.ticks[site]).unwrap(),
        }
    }

    fn height(&self, site: usize) -> i128 {
        i128::from(self.ticks[site]) * i128::from(self.dims.elevation_mm)
    }

    fn compile(&self) -> bdrpg::navigation::CompiledMap {
        let mut edits = vec![
            Edit::SetDimensions(self.dims),
            Edit::SetExteriorWalls(false),
        ];
        edits.extend((0..8).map(|i| Edit::Paint(NodeId(IDS[i]), self.cell(i))));
        edits.extend((0..8).map(|i| Edit::SetSmoothUphill(NodeId(IDS[i]), self.smooth[i])));
        Dungeon::default().edited(&edits).unwrap().compile()
    }

    /// The authored rule for Smooth uphill, for maps without stacked floors:
    /// one uphill neighbor within 0.7 Elevation, no steeper than one in one, and
    /// no tile with ramps on both axes.
    fn ramps(&self) -> BTreeMap<usize, usize> {
        let reach = i128::from(self.dims.elevation_mm) * 70;
        let near = |a: usize, b: usize| {
            let [[x, z], [u, v]] = [SITES[a], SITES[b]];
            (x - u).abs() + (z - v).abs() == 1 && (self.height(a) - self.height(b)).abs() <= reach
        };
        let mut ramps = BTreeMap::new();
        for low in (0..8).filter(|&i| self.smooth[i]) {
            let up: Vec<_> = (0..8)
                .filter(|&i| near(low, i) && self.ticks[i] > self.ticks[low])
                .collect();
            if let [high] = up[..] {
                if self.height(high) - self.height(low) <= i128::from(self.dims.cell_mm) * 10 {
                    ramps.insert(low, high);
                }
            }
        }
        let along = |low: usize, high: usize| SITES[low][1] == SITES[high][1];
        let crossed: Vec<_> = (0..8)
            .filter(|&i| {
                let touching = |want: bool| {
                    ramps
                        .iter()
                        .any(|(&a, &b)| (a == i || b == i) && along(a, b) == want)
                };
                touching(true) && touching(false)
            })
            .collect();
        ramps.retain(|low, high| !crossed.contains(low) && !crossed.contains(high));
        ramps
    }

    fn terrain(&self, ramps: &BTreeMap<usize, usize>) -> Terrain {
        let cell = 2 * i128::from(self.dims.cell_mm);
        let scale = cell * FINE;
        let tiles = [0, 1].map(|site| {
            let [x, z] = SITES[site];
            let to_face = [[x - 1, z], [x + 1, z], [x, z - 1], [x, z + 1]].map(|next| {
                let next = SITES.iter().position(|&s| s == next).unwrap();
                let joined = ramps.get(&site) == Some(&next) || ramps.get(&next) == Some(&site);
                // The plane joins the two centers, so the shared face is halfway.
                i128::from(joined) * (self.height(next) - self.height(site)) * scale / 2
            });
            (self.height(site) * scale, to_face)
        });
        Terrain {
            cell,
            body: i128::from(self.dims.body_width_mm),
            tiles,
        }
    }
}

impl Terrain {
    /// Highest point of one tile inside the closed footprint of a body whose
    /// center is `at` (from A's center), or None when they don't meet.
    fn tile_top(&self, tile: usize, at: i128) -> Option<i128> {
        let half = self.cell / 2 * FINE;
        let body = self.body * FINE;
        let (level, faces) = self.tiles[tile];
        let from_center = at - tile as i128 * self.cell * FINE;
        let low = (from_center - body).max(-half);
        let high = (from_center + body).min(half);
        if low > high {
            return None;
        }
        // Each axis is straight from the center to a face, so the highest point
        // of the rectangle is at an end or at the center.
        let top = |ends: [i128; 2], [low, high]: [i128; 2]| {
            let rise = |p: i128| {
                let end = ends[usize::from(p > 0)] * p.abs();
                assert_eq!(end % half, 0, "sample is off the exact lattice");
                end / half
            };
            let center = (low <= 0 && 0 <= high).then_some(0);
            [Some(rise(low)), Some(rise(high)), center]
                .into_iter()
                .flatten()
                .max()
                .unwrap()
        };
        Some(
            level
                + top([faces[0], faces[1]], [low, high])
                + top([faces[2], faces[3]], [-body, body]),
        )
    }

    fn top(&self, at: i128) -> i128 {
        [0, 1]
            .into_iter()
            .filter_map(|t| self.tile_top(t, at))
            .max()
            .unwrap()
    }

    /// The rise when the body first or last touches a tile: (height, higher tile).
    fn largest_jump(&self) -> (i128, usize) {
        let face = self.cell / 2 * FINE;
        let body = self.body * FINE;
        // B is only touched at face - body, and A only at face + body.
        [(face - body, 1), (face + body, 0)]
            .into_iter()
            .map(|(at, touched)| {
                let other = self.tile_top(1 - touched, at).unwrap();
                let jump = self.tile_top(touched, at).unwrap() - other;
                (jump.max(0), touched)
            })
            .max()
            .unwrap()
    }

    fn meters(&self, height: i128) -> f64 {
        height as f64 / (self.cell * FINE) as f64 / 10_000.0
    }
}

#[derive(Debug, Default)]
struct Seen {
    ramps: usize,
    plain: usize,
    overtakes: usize,
    refused: usize,
    allowed_drops: usize,
}

fn check(case: &Case, seen: &mut Seen) {
    let map = case.compile();
    let ramps = case.ramps();
    let compiled: BTreeMap<_, _> = map.ramps().values().map(|r| (r.from, r.to)).collect();
    let authored: BTreeMap<_, _> = ramps
        .iter()
        .map(|(&a, &b)| (NodeId(IDS[a]), NodeId(IDS[b])))
        .collect();
    assert_eq!(compiled, authored, "{case:?}");
    assert!(map.obstructed_floors().is_empty(), "{case:?}");

    let terrain = case.terrain(&ramps);
    let [a, b] = [NodeId(IDS[0]), NodeId(IDS[1])];
    let (out, back) = (LinkId::Neighbor(a, b), LinkId::Neighbor(b, a));
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-9 * x.abs().max(1.0);

    // Standing uses the same rule as the route.
    let centers = [0, terrain.cell * FINE].map(|at| terrain.meters(terrain.top(at)));
    for (id, y) in [a, b].into_iter().zip(centers) {
        assert!(near(map.standing_center(id).unwrap()[1], y), "{case:?}");
    }

    let reach = i128::from(case.dims.elevation_mm) * 70;
    if (case.height(0) - case.height(1)).abs() > reach {
        assert!(!map.links().contains_key(&out) && !map.links().contains_key(&back));
        return;
    }
    let route = map.walk_route(out).unwrap();
    let returned = map.walk_route(back).unwrap();
    assert!(returned.points().iter().eq(route.points().iter().rev()));

    // Read the route as height over distance from A's center.
    let start = map.dimensions().center(case.cell(0));
    let axis = if matches!(case.ahead, Side::East | Side::West) {
        0
    } else {
        2
    };
    let sign = if matches!(case.ahead, Side::East | Side::South) {
        1.0
    } else {
        -1.0
    };
    let line: Vec<[f64; 2]> = route
        .points()
        .iter()
        .map(|p| {
            assert_eq!(p[2 - axis], start[2 - axis], "{case:?}");
            [(p[axis] - start[axis]) * sign, p[1]]
        })
        .collect();
    let to_meters = |at: i128| at as f64 / FINE as f64 / 2000.0;
    let length = to_meters(terrain.cell * FINE);
    assert!(near(line[0][0], 0.0) && near(line[line.len() - 1][0], length));
    assert!(near(line[0][1], centers[0]) && near(line[line.len() - 1][1], centers[1]));
    assert!(line.windows(2).all(|p| p[0][0] <= p[1][0]), "{case:?}");

    // The highest support is convex between these places, and the route is
    // straight between them and its own corners. So agreement at three points
    // inside each piece is agreement on the whole piece.
    let half = terrain.cell / 2;
    let mut marks: Vec<f64> = [0, half - terrain.body, half, half + terrain.body]
        .into_iter()
        .chain([terrain.cell, terrain.body, terrain.cell - terrain.body])
        .filter(|at| (0..=terrain.cell).contains(at))
        .map(|at| to_meters(at * FINE))
        .chain(line.iter().map(|p| p[0]))
        .collect();
    marks.sort_by(f64::total_cmp);
    marks.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
    let step = half * FINE / gcd(half * FINE, 1 << 20);
    for piece in marks.windows(2) {
        for part in [0.25, 0.5, 0.75] {
            let wanted = piece[0] + (piece[1] - piece[0]) * part;
            // Whole multiples of the half cell's odd part keep heights exact.
            let at = (wanted * 2000.0 * FINE as f64 / step as f64).round() as i128 * step;
            let x = to_meters(at);
            if x <= piece[0] || x >= piece[1] {
                continue;
            }
            let leg = line
                .windows(2)
                .find(|p| p[0][0] < x && x < p[1][0])
                .unwrap();
            let t = (x - leg[0][0]) / (leg[1][0] - leg[0][0]);
            let y = leg[0][1] + (leg[1][1] - leg[0][1]) * t;
            let expected = terrain.meters(terrain.top(at));
            assert!(
                (y - expected).abs() < 1e-6,
                "{case:?} at {x}: {y} not {expected}"
            );
        }
    }

    // The only refusal in open space is a rise between surfaces beside a ramp
    // that is over the physical allowance. Plain steps use the 0.7 link limit.
    let (jump, higher) = terrain.largest_jump();
    let profiled = [0, 1]
        .iter()
        .any(|site| ramps.iter().any(|(a, b)| a == site || b == site));
    let allowed = i128::from(case.dims.step_mm) * 10 * terrain.cell * FINE;
    let refused = profiled && jump > allowed;
    let cause = Obstruction::Surface(SurfaceRef::Floor([a, b][higher]));
    let verdict = if refused {
        Traversal::Blocked(cause)
    } else {
        Traversal::Walk
    };
    for (from, to, link) in [(a, b, out), (b, a, back)] {
        assert_eq!(map.traversal(link), Some(&verdict), "{case:?}");
        let mut player = map.try_preview_at(from).unwrap();
        let moved = player.try_follow(link, |_| true);
        assert_eq!(
            moved,
            if refused {
                Err(FollowError::Blocked(cause))
            } else {
                Ok(())
            }
        );
        assert_eq!(player.current(), if refused { from } else { to });
    }
    seen.ramps += usize::from(profiled);
    seen.refused += usize::from(refused);
    seen.plain += usize::from(!profiled);
    seen.allowed_drops += usize::from(profiled && !refused && jump > 0);
    // A corner away from every authored mark is where one floor overtakes the other.
    seen.overtakes += usize::from(line.iter().any(|p| {
        [
            0,
            half - terrain.body,
            half,
            half + terrain.body,
            terrain.cell,
        ]
        .iter()
        .chain(&[terrain.body, terrain.cell - terrain.body])
        .all(|&at| (to_meters(at * FINE) - p[0]).abs() > 1e-6)
    }));
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % n
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len() as u64) as usize]
    }
}

#[test]
fn generated_flat_step_and_ramp_walks_rest_on_the_highest_support_under_the_body() {
    let mut random = Random(162);
    let mut seen = Seen::default();
    for round in 0..8_000 {
        // Every fourth case puts a wide body on a ramp across the walk, beside a
        // ramp along it. Only then can one floor overtake the other while the
        // body is still on both: a lower floor cannot ramp up away from a higher one.
        let wide = round % 4 == 0;
        let dims = Dimensions {
            cell_mm: random.pick(&[2000, 2000, 1999, 1601]),
            body_width_mm: random.pick(if wide {
                &[1200, 1598]
            } else {
                &[500, 500, 1, 333]
            }),
            elevation_mm: random.pick(&[250, 250, 251, 100]),
            step_mm: random.pick(&[250, 250, 1, 60, 1750]),
            ..Dimensions::default()
        };
        let base = random.pick(&[0, 0, -400, 327_000, -327_600]);
        let mut ticks = std::array::from_fn(|_| {
            base + random.pick(&[0, 0, 1, 3, 4, 6, 7, 10, 12, 18, 30, 60, 70, 71, 100])
        });
        let mut smooth = std::array::from_fn(|_| random.below(2) == 0);
        if wide {
            let [beside, ahead] = [0; 2].map(|_| base + random.pick(&[1, 6, 12, 30, 60]));
            ticks = [base, base, base, ahead, beside, base, base, base];
            smooth[0] = true;
            smooth[1] = true;
        }
        let case = Case {
            dims,
            ticks,
            smooth,
            ahead: random.pick(&Side::ALL),
            origin: [0; 2].map(|_| random.pick(&[0, -7, 1000])),
        };
        check(&case, &mut seen);
    }
    // Fixed seed, so these only fail if the generator stops reaching a kind of walk.
    assert!(seen.ramps > 3_000, "{seen:?}");
    assert!(seen.plain > 500, "{seen:?}");
    assert!(seen.overtakes > 100, "{seen:?}");
    assert!(seen.refused > 1_000, "{seen:?}");
    assert!(seen.allowed_drops > 500, "{seen:?}");
}
