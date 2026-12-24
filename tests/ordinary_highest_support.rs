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
use bdrpg::navigation::{CompiledMap, FollowError, LinkId, Obstruction, Traversal, WalkRoute};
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

/// Walks and the heights that the Bend model behind HS1 computed for them. How to
/// make this file again: verification/highest-support-162/README.md.
const MODEL: &str = include_str!("../verification/highest-support-162/walks.txt");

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
/// times FINE, so the height at every position is a whole number.
struct Terrain {
    cell: i128,
    body: i128,
    /// Height at the center, and the change per position from there to each face:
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

    fn compile(&self) -> CompiledMap {
        let mut edits = vec![
            Edit::SetDimensions(self.dims),
            Edit::SetExteriorWalls(false),
        ];
        edits.extend((0..8).map(|i| Edit::Paint(NodeId(IDS[i]), self.cell(i))));
        edits.extend((0..8).map(|i| Edit::SetSmoothUphill(NodeId(IDS[i]), self.smooth[i])));
        Dungeon::default().edited(&edits).unwrap().compile()
    }

    /// A route as height over distance from A's center.
    fn line(&self, map: &CompiledMap, route: &WalkRoute) -> Vec<[f64; 2]> {
        let start = map.dimensions().center(self.cell(0));
        let axis = if matches!(self.ahead, Side::East | Side::West) {
            0
        } else {
            2
        };
        let sign = if matches!(self.ahead, Side::East | Side::South) {
            1.0
        } else {
            -1.0
        };
        route
            .points()
            .iter()
            .map(|p| {
                assert_eq!(p[2 - axis], start[2 - axis], "{self:?}");
                [(p[axis] - start[axis]) * sign, p[1]]
            })
            .collect()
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
        let tiles = [0, 1].map(|site| {
            let [x, z] = SITES[site];
            let to_face = [[x - 1, z], [x + 1, z], [x, z - 1], [x, z + 1]].map(|next| {
                let next = SITES.iter().position(|&s| s == next).unwrap();
                let joined = ramps.get(&site) == Some(&next) || ramps.get(&next) == Some(&site);
                // The plane joins the two centers, one cell apart.
                i128::from(joined) * (self.height(next) - self.height(site))
            });
            (self.height(site) * cell * FINE, to_face)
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
            let rise = |p: i128| ends[usize::from(p > 0)] * p.abs();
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
    walks: usize,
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
    let near = |x: f64, y: f64| (x - y).abs() < 1e-8;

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

    let line = case.line(&map, &route);
    let to_meters = |at: i128| at as f64 / FINE as f64 / 2000.0;
    let length = to_meters(terrain.cell * FINE);
    assert!(near(line[0][0], 0.0) && near(line[line.len() - 1][0], length));
    assert!(near(line[0][1], centers[0]) && near(line[line.len() - 1][1], centers[1]));
    assert!(line.windows(2).all(|p| p[0][0] <= p[1][0]), "{case:?}");
    // A vertical lift is one straight leg, so it can't dip or overshoot.
    assert!(line.windows(3).all(|p| p[0][0] < p[2][0]), "{case:?}");

    // Between these places the highest support is convex and the route is straight.
    // A convex curve that meets a line near both ends and in the middle follows it
    // everywhere between those two ends.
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
    for piece in marks.windows(2) {
        for part in [1e-6, 0.5, 1.0 - 1e-6] {
            let wanted = piece[0] + (piece[1] - piece[0]) * part;
            let at = (wanted * 2000.0 * FINE as f64).round() as i128;
            let x = to_meters(at);
            assert!(piece[0] < x && x < piece[1], "{case:?} {piece:?}");
            let leg = line
                .windows(2)
                .find(|p| p[0][0] < x && x < p[1][0])
                .unwrap();
            let t = (x - leg[0][0]) / (leg[1][0] - leg[0][0]);
            let y = leg[0][1] + (leg[1][1] - leg[0][1]) * t;
            let expected = terrain.meters(terrain.top(at));
            assert!(near(y, expected), "{case:?} at {x}: {y} not {expected}");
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
    seen.walks += 1;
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

fn generate(random: &mut Random, round: usize) -> Case {
    // Every fourth case puts a wide body on a ramp across the walk, beside a
    // ramp along it. Only then can one floor overtake the other while the
    // body is still on both: a lower floor cannot ramp up away from a higher one.
    let wide = round.is_multiple_of(4);
    let dims = Dimensions {
        cell_mm: random.pick(&[2000, 2000, 1999, 1601]),
        body_width_mm: random.pick(if wide {
            &[1200, 1598]
        } else {
            &[500, 500, 1, 333]
        }),
        elevation_mm: random.pick(&[250, 250, 251, 100, 400]),
        step_mm: random.pick(&[250, 250, 1, 60, 1750]),
        ..Dimensions::default()
    };
    let base = random.pick(&[0, 0, -400, 327_000, -327_600]);
    let mut ticks = std::array::from_fn(|_| {
        base + random.pick(&[0, 0, 1, 3, 4, 6, 7, 10, 12, 18, 30, 50, 60, 70, 71, 100])
    });
    let mut smooth = std::array::from_fn(|_| random.below(2) == 0);
    if wide {
        let [beside, ahead] = [0; 2].map(|_| base + random.pick(&[1, 6, 12, 30, 60]));
        ticks = [base, base, base, ahead, beside, base, base, base];
        if random.below(2) == 0 {
            ticks = [base, base, ahead, base, base, base, base, beside];
        }
        smooth[0] = true;
        smooth[1] = true;
        if random.below(2) == 0 {
            ticks = [0, 1, 2, 3, 5, 4, 7, 6].map(|site| ticks[site]);
        }
    }
    Case {
        dims,
        ticks,
        smooth,
        ahead: random.pick(&Side::ALL),
        origin: [0; 2].map(|_| random.pick(&[0, -7, 1000])),
    }
}

/// One walk as the Bend model reads it, in whole units.
struct Walk {
    query: String,
    /// Body centers, from A's center.
    places: Vec<i64>,
    /// Units from A's center to B's.
    length: i64,
    lowest: i32,
}

fn generate_walks() -> Vec<(Case, Walk)> {
    let mut random = Random(349);
    (0..1_000)
        .map(|round| {
            let mut case = generate(&mut random, round);
            // Also the widest bodies, in larger Tile Spaces.
            if let Some(cell) = match round % 10 {
                3 => Some(3_000),
                7 => Some(100_000),
                _ => None,
            } {
                case.dims.cell_mm = cell;
                case.dims.body_width_mm = cell - random.pick(&[1, 2, 500]);
            }
            let walk = case.walk(&mut random);
            (case, walk)
        })
        .collect()
}

impl Case {
    fn walk(&self, random: &mut Random) -> Walk {
        let gcd = |mut a: u32, mut b: u32| {
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a
        };
        // Half a Tile Space and half a body, in units that leave places between them.
        let [cell, body] = [self.dims.cell_mm, self.dims.body_width_mm];
        let [half, reach] = [cell, body].map(|mm| i64::from(mm / gcd(cell, body)) * 4);
        let length = 2 * half;
        let ramps = self.ramps();
        let lowest = *self.ticks.iter().min().unwrap();

        // Each half Tile Space is one straight piece. A ramp across the walk raises
        // the whole tile under the body's higher side.
        let mut pieces = Vec::new();
        for site in [0, 1] {
            let [x, z] = SITES[site];
            // Ticks up to the neighbor over one Tile Space, so height units per unit.
            let [behind, ahead, left, right] = [[x - 1, z], [x + 1, z], [x, z - 1], [x, z + 1]]
                .map(|next| {
                    let next = SITES.iter().position(|&s| s == next).unwrap();
                    let joined = ramps.get(&site) == Some(&next) || ramps.get(&next) == Some(&site);
                    i64::from(joined) * i64::from(self.ticks[next] - self.ticks[site])
                });
            let center =
                i64::from(self.ticks[site] - lowest) * length + left.max(right).max(0) * reach;
            let start = site as i64 * length;
            for (low, far, near, slope) in [
                (start, center + behind * half, center, -behind),
                (start + half, center, center + ahead * half, ahead),
            ] {
                let kind = if slope < 0 { 'F' } else { 'R' };
                pieces.push(format!(
                    "{kind}:{low}:{half}:{}:{}",
                    far.min(near),
                    slope.abs()
                ));
            }
        }

        // Every place where a floor edge, a center or a face passes the body, and two more.
        let mut places = vec![0, length];
        if (self.height(0) - self.height(1)).abs() <= i128::from(self.dims.elevation_mm) * 70 {
            places.extend([half - reach, half, half + reach, reach, length - reach]);
            places.extend([0; 2].map(|_| random.below(length as u64) as i64));
        }
        places.retain(|at| (0..=length).contains(at));
        places.sort_unstable();
        places.dedup();
        let backs: Vec<_> = places
            .iter()
            .map(|at| (half + at - reach).to_string())
            .collect();
        Walk {
            query: format!("{} {} {}", 2 * reach, backs.join(","), pieces.join(",")),
            places,
            length,
            lowest,
        }
    }
}

/// The height of a route at `x`. Where it goes straight up or down, both the lower and
/// the upper floor touch the body, so the upper end counts.
fn height_at(line: &[[f64; 2]], x: f64) -> f64 {
    line.windows(2)
        .filter(|p| p[0][0] - 1e-9 <= x && x <= p[1][0] + 1e-9)
        .map(|p| {
            let [[from, y0], [to, y1]] = [p[0], p[1]];
            if to - from < 1e-9 {
                return y0.max(y1);
            }
            y0 + (y1 - y0) * ((x - from) / (to - from)).clamp(0.0, 1.0)
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn generated_walks_match_the_bend_model() {
    let walks = generate_walks();
    let mut answers = MODEL.lines();
    let (mut joined, mut heights, mut ramped) = (0, 0, 0);
    for (case, walk) in &walks {
        let (query, model) = answers.next().unwrap().split_once(" = ").unwrap();
        assert_eq!(query, walk.query, "{case:?}: walks.txt is out of date");
        let model: Vec<i64> = model.split(',').map(|y| y.parse().unwrap()).collect();
        assert_eq!(model.len(), walk.places.len());

        let map = case.compile();
        let [a, b] = [NodeId(IDS[0]), NodeId(IDS[1])];
        let line = map
            .walk_route(LinkId::Neighbor(a, b))
            .map(|route| case.line(&map, &route));
        assert_eq!(line.is_some(), walk.places.len() > 2, "{case:?}");
        for (&at, y) in walk.places.iter().zip(model) {
            let ticks = y as f64 / walk.length as f64 + f64::from(walk.lowest);
            let expected = ticks * f64::from(case.dims.elevation_mm) / 10_000.0;
            let near = |y: f64| assert!((y - expected).abs() < 1e-8, "{case:?} at {at}: {y}");
            if at == 0 {
                near(map.standing_center(a).unwrap()[1]);
            }
            if at == walk.length {
                near(map.standing_center(b).unwrap()[1]);
            }
            if let Some(line) = &line {
                let along = at as f64 / walk.length as f64;
                near(height_at(
                    line,
                    along * f64::from(case.dims.cell_mm) / 1000.0,
                ));
            }
            heights += 1;
        }
        let on_ramp = case.ramps().iter().any(|(&low, &high)| low < 2 || high < 2);
        joined += usize::from(line.is_some());
        ramped += usize::from(line.is_some() && on_ramp);
    }
    assert_eq!(answers.next(), None);
    let seen = format!("{joined} walks, {ramped} on a ramp, {heights} heights");
    println!("{seen}");
    assert!(joined > 800 && ramped > 400 && heights > 5_000, "{seen}");
}

/// Writes the questions for the Bend model; its answers are walks.txt.
#[test]
#[ignore = "only for making walks.txt again"]
fn write_walks_for_the_bend_model() {
    let path = concat!(env!("CARGO_TARGET_TMPDIR"), "/highest-support-walks.txt");
    let queries: Vec<_> = generate_walks()
        .into_iter()
        .map(|w| w.1.query + "\n")
        .collect();
    std::fs::write(path, queries.concat()).unwrap();
    println!("{path}");
}

#[test]
fn generated_flat_step_and_ramp_walks_rest_on_the_highest_support_under_the_body() {
    let mut random = Random(162);
    let mut seen = Seen::default();
    for round in 0..8_000 {
        let case = generate(&mut random, round);
        check(&case, &mut seen);
    }
    // Fixed seed, so these only fail if the generator stops reaching a kind of walk.
    println!("{seen:?}");
    assert!(seen.ramps > 3_000, "{seen:?}");
    assert!(seen.plain > 500, "{seen:?}");
    assert!(seen.overtakes > 100, "{seen:?}");
    assert!(seen.refused > 1_000, "{seen:?}");
    assert!(seen.allowed_drops > 500, "{seen:?}");
}
