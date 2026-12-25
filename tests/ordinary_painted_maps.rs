//! Ramps, standing heights, heights on the way and blocked ways on whole painted maps (#162).
//!
//! The expected answers were made by the Bend model behind the proposed law PM1, from the
//! same painted map: tiles, walls, Smooth uphill and sizes. This test never works out where
//! a ramp goes. Bounded generated evidence, not a proof.
#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::layout::SurfaceRef;
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, LinkId, Obstruction, Traversal, WalkRoute};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::collections::{BTreeMap, BTreeSet};

/// Painted maps and the model's answers. The format is in answers.bend beside it, and how to
/// make it again is in the README there.
const MODEL: &str = include_str!("../verification/painted-map-162/maps.txt");

/// Rows and columns of every map.
const SIZE: i32 = 6;

/// Two joined tiles are at most 0.7 apart, in the ticks that heights are painted in.
const REACH: i64 = 70;

type Spot = [i32; 2];

fn next([x, z]: Spot, side: Side) -> Spot {
    match side {
        Side::North => [x, z - 1],
        Side::East => [x + 1, z],
        Side::South => [x, z + 1],
        Side::West => [x - 1, z],
    }
}

fn side_to(from: Spot, to: Spot) -> Side {
    let side = Side::ALL.into_iter().find(|&side| next(from, side) == to);
    side.unwrap()
}

fn letter(side: Side) -> char {
    match side {
        Side::North => 'N',
        Side::East => 'E',
        Side::South => 'S',
        Side::West => 'W',
    }
}

/// The order of the verdicts in the model's answers.
const SIDES: [Side; 4] = [Side::East, Side::South, Side::West, Side::North];

#[derive(Clone, Debug)]
struct Map {
    dims: Dimensions,
    exterior_walls: bool,
    /// Where column 0 and row 0 are.
    origin: Spot,
    /// Height in ticks and Smooth uphill.
    tiles: BTreeMap<Spot, (i32, bool)>,
    /// A wall between a spot and the next one east or south, painted from the second one or not.
    walls: BTreeMap<[Spot; 2], bool>,
    ways: Vec<(Spot, Side, Vec<i64>)>,
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// One map in the whole units that the model works in.
struct Units {
    /// Steps in half a tile, and from the body's center to its edge.
    half: i64,
    body: i64,
    /// Height units in one tick, and in the step limit and one tile's width.
    tick: i64,
    step: i64,
    tile: i64,
}

impl Map {
    fn units(&self) -> Units {
        let [cell, body, elevation, step] = [
            self.dims.cell_mm,
            self.dims.body_width_mm,
            self.dims.elevation_mm,
            self.dims.step_mm,
        ]
        .map(i64::from);
        // Four steps where one would do, so that there are places in between. A tick is a
        // tenth of `elevation` mm, so heights are tenths of a millimeter over `unit`.
        let shared = gcd(cell, body);
        let unit = gcd(elevation, step * 10);
        Units {
            half: cell / shared * 4,
            body: body / shared * 4,
            tick: elevation / unit,
            step: step * 10 / unit,
            // Rounding down is exact here: a rise is a whole number of units.
            tile: cell * 10 / unit,
        }
    }

    fn lowest(&self) -> i32 {
        self.tiles.values().map(|t| t.0).min().unwrap()
    }

    /// The painted map and the questions, as the model reads them.
    fn query(&self) -> String {
        let units = self.units();
        let lowest = self.lowest();
        let rows: Vec<_> = (0..SIZE)
            .map(|z| {
                let row: Vec<_> = (0..SIZE)
                    .map(|x| match self.tiles.get(&[x, z]) {
                        None => "-".into(),
                        Some(&(ticks, smooth)) => {
                            let height = i64::from(ticks - lowest) * units.tick;
                            format!("{}{height}", if smooth { "s" } else { "" })
                        }
                    })
                    .collect();
                row.join(",")
            })
            .collect();
        let walls: Vec<_> = self
            .walls
            .keys()
            .map(|&[[x, z], to]| format!("{x}:{z}:{}", letter(side_to([x, z], to))))
            .collect();
        let ways: Vec<_> = self
            .ways
            .iter()
            .map(|([x, z], side, places)| {
                let places: Vec<_> = places.iter().map(|at| format!(":{at}")).collect();
                format!("{x}:{z}:{}{}", letter(*side), places.concat())
            })
            .collect();
        format!(
            "{} {} {} {} {} {} {} {}",
            units.half,
            units.body,
            REACH * units.tick,
            units.tile,
            units.step,
            rows.join("/"),
            if walls.is_empty() {
                "-".into()
            } else {
                walls.join(",")
            },
            ways.join(",")
        )
    }

    fn id(&self, [x, z]: Spot) -> NodeId {
        NodeId((z * SIZE + x + 1) as u64)
    }

    fn cell(&self, spot: Spot) -> Cell {
        Cell {
            x: self.origin[0] + spot[0],
            z: self.origin[1] + spot[1],
            level: Elevation::from_tenths(self.tiles[&spot].0).unwrap(),
        }
    }

    fn compile(&self) -> CompiledMap {
        let mut edits = vec![
            Edit::SetDimensions(self.dims),
            Edit::SetExteriorWalls(self.exterior_walls),
        ];
        edits.extend(
            self.tiles
                .keys()
                .map(|&at| Edit::Paint(self.id(at), self.cell(at))),
        );
        edits.extend(
            self.tiles
                .iter()
                .map(|(&at, tile)| Edit::SetSmoothUphill(self.id(at), tile.1)),
        );
        for (i, (&[a, b], &from_second)) in self.walls.iter().enumerate() {
            let [at, to] = if from_second { [b, a] } else { [a, b] };
            let side = side_to(at, to);
            let wall = Boundary {
                id: BoundaryId(i as u64 + 1),
                kind: BoundaryKind::Wall,
            };
            edits.push(Edit::SetBoundary(self.id(at), side, wall));
        }
        Dungeon::default().edited(&edits).unwrap().compile()
    }

    /// A route as height over distance walked, in tiles.
    fn line(&self, map: &CompiledMap, at: Spot, side: Side, route: &WalkRoute) -> Vec<[f64; 2]> {
        let start = map.dimensions().center(self.cell(at));
        let (axis, sign) = match side {
            Side::East => (0, 1.0),
            Side::West => (0, -1.0),
            Side::South => (2, 1.0),
            Side::North => (2, -1.0),
        };
        let cell = f64::from(self.dims.cell_mm) / 1000.0;
        route
            .points()
            .iter()
            .map(|p| {
                assert_eq!(p[2 - axis], start[2 - axis], "{self:?}");
                [(p[axis] - start[axis]) * sign / cell, p[1]]
            })
            .collect()
    }
}

/// The height of a route at `x`. Where it goes straight up or down, both the lower and the
/// upper floor touch the body, so the upper end counts.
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

    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
}

fn generate_map(random: &mut Random, round: usize) -> Map {
    // Every fourth map has a body almost as wide as a tile, with thin walls to fit it.
    let mut dims = Dimensions {
        cell_mm: random.pick(&[2000, 2000, 1999, 1601]),
        body_width_mm: random.pick(&[500, 500, 1, 333, 1200]),
        elevation_mm: random.pick(&[250, 250, 251, 100, 400]),
        step_mm: random.pick(&[250, 250, 1, 60, 1750]),
        ..Dimensions::default()
    };
    if round % 4 == 1 {
        dims.cell_mm = random.pick(&[1601, 2000, 3000, 100_000]);
        dims.wall_thickness_mm = 1;
        dims.body_width_mm = dims.cell_mm - random.pick(&[1, 2, 500]);
    }

    let base = random.pick(&[0, 0, -400, 327_000, -327_600]);
    let style = round % 3;
    let [east, south] = random.pick(&[[10, 0], [0, 10], [0, 20], [-10, 0], [3, 3], [0, -6]]);
    let mut tiles = BTreeMap::new();
    for z in 0..SIZE {
        for x in 0..SIZE {
            if random.one_in(12) {
                continue;
            }
            let ticks = match style {
                // Anything, up to steps that don't join.
                0 => random.pick(&[0, 0, 1, 3, 6, 10, 30, 60, 70, 71, 100]),
                // A slope with a few bumps.
                1 => 60 + east * x + south * z + random.pick(&[0, 0, 0, 0, 0, 4, -4, 30]),
                // Mostly level, with some ledges.
                _ => random.pick(&[0, 0, 0, 10, 10, 25]),
            };
            tiles.insert([x, z], (base + ticks, random.below(4) > 0));
        }
    }
    // Now and then one tile is at the other end of the range.
    if round % 25 == 7 {
        let far = if base > 0 { -327_600 } else { 327_000 };
        let at = random.below(tiles.len() as u64) as usize;
        tiles.values_mut().nth(at).unwrap().0 = far;
    }

    let mut walls = BTreeMap::new();
    if round.is_multiple_of(2) {
        for &at in tiles.keys() {
            for to in [next(at, Side::East), next(at, Side::South)] {
                if tiles.contains_key(&to) && random.one_in(8) {
                    walls.insert([at, to], random.one_in(2));
                }
            }
        }
    }
    Map {
        dims,
        exterior_walls: random.one_in(2),
        origin: [0; 2].map(|_| random.pick(&[0, -7, 1000])),
        tiles,
        walls,
        ways: Vec::new(),
    }
}

/// Places on a few ways: around the two where a step can be, at the ends and in between.
fn add_ways(random: &mut Random, map: &mut Map) {
    let Units { half, body, .. } = map.units();
    let spots: Vec<_> = map.tiles.keys().copied().collect();
    while map.ways.len() < 5 {
        let (at, side) = (random.pick(&spots), random.pick(&Side::ALL));
        if !map.tiles.contains_key(&next(at, side)) {
            continue;
        }
        let mut places = vec![
            random.pick(&[0, 2 * half]),
            half - body - 1,
            half - body,
            half + body,
            half + body + 1,
            random.below(2 * half as u64) as i64,
            random.below(2 * half as u64) as i64,
        ];
        places.retain(|at| (0..=2 * half).contains(at));
        places.sort_unstable();
        places.dedup();
        map.ways.push((at, side, places));
    }
}

/// Which of two maps in a row have a ramp from `low` to `high`. Only one tile or wall is
/// different in the second map.
#[derive(Clone, Copy, Debug)]
struct Twin {
    index: usize,
    low: Spot,
    high: Spot,
    change: Change,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Change {
    FarTile,
    Wall,
}

/// Writes four tiles of a corner into the map: `low` can go up to `high`, and so can the
/// tile beside `high`, across. Then neither gets a ramp. A second way up for that tile, on
/// the far side of it, gives `low` its ramp back.
fn corner(random: &mut Random, map: &mut Map) -> [Spot; 4] {
    loop {
        let low = [0; 2].map(|_| random.below(SIZE as u64) as i32);
        let ahead = random.pick(&Side::ALL);
        let across = random.pick(&match ahead {
            Side::East | Side::West => [Side::North, Side::South],
            _ => [Side::East, Side::West],
        });
        let high = next(low, ahead);
        let beside = next(high, across);
        let far = next(beside, ahead);
        let spots = [low, high, beside, far];
        if spots.iter().flatten().any(|n| !(0..SIZE).contains(n)) {
            continue;
        }
        // Nothing else around them goes up or asks for a ramp.
        let base = map.tiles.values().next().unwrap().0;
        for around in [low, high, beside] {
            for side in Side::ALL {
                if let Some(tile) = map.tiles.get_mut(&next(around, side)) {
                    *tile = (base, false);
                }
            }
            map.walls.retain(|ends, _| !ends.contains(&around));
        }
        for (at, tile) in spots.into_iter().zip([
            (base + 5, true),
            (base + 25, false),
            (base + 15, true),
            (base + 10, false),
        ]) {
            map.tiles.insert(at, tile);
        }
        return spots;
    }
}

fn generate_maps() -> (Vec<Map>, Vec<Twin>) {
    let mut random = Random(162);
    let (mut maps, mut twins) = (Vec::new(), Vec::new());
    for round in 0..260 {
        let mut map = generate_map(&mut random, round);
        if round % 6 == 5 {
            let [low, high, beside, far] = corner(&mut random, &mut map);
            let mut twin = map.clone();
            let change = if round % 12 == 5 {
                // Up from `beside` to `far` too.
                twin.tiles.get_mut(&far).unwrap().0 += 20;
                Change::FarTile
            } else {
                // A wall between `beside` and `high`.
                let ends = [beside.min(high), beside.max(high)];
                twin.walls.insert(ends, random.one_in(2));
                Change::Wall
            };
            twins.push(Twin {
                index: maps.len(),
                low,
                high,
                change,
            });
            add_ways(&mut random, &mut map);
            maps.push(map);
            map = twin;
        }
        add_ways(&mut random, &mut map);
        maps.push(map);
    }
    (maps, twins)
}

#[derive(Debug, Default)]
struct Seen {
    ramps: usize,
    raised: usize,
    open: usize,
    blocked: usize,
    beside_ramps: usize,
    plain_steps: usize,
    apart: usize,
    walled: usize,
    places: usize,
    wide: usize,
}

fn spot_and_side(text: &str) -> (Spot, Side) {
    let mut parts = text.split(':');
    let spot = [0; 2].map(|_| parts.next().unwrap().parse().unwrap());
    let name = parts.next().unwrap();
    let side = SIDES.into_iter().find(|s| name == letter(*s).to_string());
    (spot, side.unwrap())
}

fn check(map: &Map, answer: &str, seen: &mut Seen) -> BTreeSet<(Spot, Spot)> {
    let answers: Vec<_> = answer.split(' ').collect();
    let [ramps, heights, verdicts, places] = answers[..] else {
        panic!("{answer}");
    };
    let compiled = map.compile();
    assert!(compiled.obstructed_floors().is_empty(), "{map:?}");

    let ramps: BTreeSet<_> = ramps
        .split(',')
        .filter(|ramp| *ramp != "-")
        .map(|ramp| {
            let (low, up) = spot_and_side(ramp);
            (low, next(low, up))
        })
        .collect();
    let game: BTreeSet<_> = compiled.ramps().values().map(|r| (r.from, r.to)).collect();
    let model = ramps.iter().map(|&(a, b)| (map.id(a), map.id(b))).collect();
    assert_eq!(game, model, "{map:?}");
    seen.ramps += ramps.len();

    let units = map.units();
    let whole = (2 * units.half * units.tick) as f64;
    let ticks = |y: &str| y.parse::<i64>().unwrap() as f64 / whole + f64::from(map.lowest());
    let near = |y: f64, ticks: f64| {
        let expected = ticks * f64::from(map.dims.elevation_mm) / 10_000.0;
        assert!((y - expected).abs() < 1e-8, "{map:?}: {y} not {expected}");
    };

    let grid = |text: &str| -> BTreeMap<Spot, String> {
        let rows = text.split('/').zip(0..);
        rows.flat_map(|(row, z)| {
            let row = row.split(',').zip(0..);
            row.map(move |(word, x)| ([x, z], word.to_string()))
        })
        .collect()
    };
    let (heights, verdicts) = (grid(heights), grid(verdicts));
    assert_eq!(heights.len(), (SIZE * SIZE) as usize);
    assert_eq!(verdicts.len(), (SIZE * SIZE) as usize);

    let on_ramp = |at: Spot| ramps.iter().any(|&(a, b)| a == at || b == at);
    for (&at, height) in &heights {
        let Some(&(painted, _)) = map.tiles.get(&at) else {
            assert_eq!(height, "-");
            assert_eq!(verdicts[&at], "----");
            continue;
        };
        let standing = ticks(height);
        near(compiled.standing_center(map.id(at)).unwrap()[1], standing);
        seen.raised += usize::from(standing > f64::from(painted) + 1e-9);

        assert_eq!(verdicts[&at].len(), 4);
        for (side, verdict) in SIDES.into_iter().zip(verdicts[&at].chars()) {
            let to = next(at, side);
            let link = LinkId::Neighbor(map.id(at), map.id(to));
            let game = compiled.traversal(link);
            if verdict == '-' {
                assert_eq!(game, None, "{map:?} {at:?} {side:?}");
                if let Some(other) = map.tiles.get(&to) {
                    let far = i64::from((painted - other.0).abs()) > REACH;
                    seen.apart += usize::from(far);
                    seen.walled += usize::from(!far);
                }
                continue;
            }
            // Nothing else is in the way on these maps, so a block names one of the two.
            let step = matches!(game, Some(Traversal::Blocked(Obstruction::Surface(SurfaceRef::Floor(id))))
                if *id == map.id(at) || *id == map.id(to));
            match verdict {
                'x' => assert!(step, "{map:?} {at:?} {side:?} {game:?}"),
                'o' => assert_eq!(game, Some(&Traversal::Walk), "{map:?} {at:?} {side:?}"),
                _ => panic!("{verdict}"),
            }
            seen.blocked += usize::from(verdict == 'x');
            seen.open += usize::from(verdict == 'o');
            let beside = on_ramp(at) || on_ramp(to);
            seen.beside_ramps += usize::from(beside);
            seen.plain_steps += usize::from(!beside && painted != map.tiles[&to].0);
            seen.wide += usize::from(beside && 10 * units.body > 9 * units.half);
        }
    }

    let answers: Vec<_> = places.split(',').collect();
    assert_eq!(answers.len(), map.ways.len());
    for ((at, side, gone), answer) in map.ways.iter().zip(answers) {
        let link = LinkId::Neighbor(map.id(*at), map.id(next(*at, *side)));
        let line = compiled
            .walk_route(link)
            .map(|route| map.line(&compiled, *at, *side, &route));
        let answer: Vec<_> = answer.split(':').collect();
        assert_eq!(answer.len(), gone.len());
        for (&gone, answer) in gone.iter().zip(answer) {
            let Some(line) = &line else {
                assert_eq!(answer, "-", "{map:?} {at:?} {side:?}");
                continue;
            };
            let along = gone as f64 / (2 * units.half) as f64;
            near(height_at(line, along), ticks(answer));
            seen.places += 1;
        }
    }
    ramps
}

#[test]
fn generated_painted_maps_match_the_bend_model() {
    let (maps, twins) = generate_maps();
    let mut seen = Seen::default();
    // First the hashes of the files that gave the answers, for tools/verify.sh.
    let mut lines = MODEL.lines().skip(4);
    let mut ramps = Vec::new();
    for map in &maps {
        let (query, answer) = lines.next().unwrap().split_once(" = ").unwrap();
        assert_eq!(query, map.query(), "{map:?}: maps.txt is out of date");
        ramps.push(check(map, answer, &mut seen));
    }
    assert_eq!(lines.next(), None);

    // One other tile or wall decides, and the tile is next to neither end of the ramp.
    let [far, wall] = [Change::FarTile, Change::Wall].map(|change| {
        let twins = twins.iter().filter(|twin| twin.change == change);
        twins
            .map(|twin| {
                let ramp = (twin.low, twin.high);
                assert!(!ramps[twin.index].contains(&ramp), "{twin:?}");
                assert!(ramps[twin.index + 1].contains(&ramp), "{twin:?}");
            })
            .count()
    });

    // Fixed seed, so these only fail if the generator stops reaching a kind of place.
    println!(
        "{} maps, {far} far tiles, {wall} walls, {seen:?}",
        maps.len()
    );
    assert!(maps.len() > 300 && far > 20 && wall > 20, "{far} {wall}");
    assert!(seen.ramps > 1_500 && seen.raised > 1_500, "{seen:?}");
    assert!(
        seen.blocked > 4_000 && seen.beside_ramps > 12_000,
        "{seen:?}"
    );
    assert!(seen.open > 20_000 && seen.plain_steps > 12_000, "{seen:?}");
    assert!(seen.apart > 1_000 && seen.walled > 1_500, "{seen:?}");
    assert!(seen.places > 9_000 && seen.wide > 2_000, "{seen:?}");
}

/// Writes the questions for the Bend model; its answers are maps.txt.
#[test]
#[ignore = "only for making maps.txt again"]
fn write_painted_maps_for_the_bend_model() {
    let path = concat!(env!("CARGO_TARGET_TMPDIR"), "/painted-maps.txt");
    let (maps, _) = generate_maps();
    let queries: Vec<_> = maps.iter().map(|map| map.query() + "\n").collect();
    std::fs::write(path, queries.concat()).unwrap();
    println!("{path}");
}
