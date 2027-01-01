//! Ramps, standing heights, heights and lifts on the way, and open ways on whole painted
//! maps (#162).
//!
//! The expected answers were made by the Bend model behind the signed law PM1, from the
//! same painted map: tiles, walls, finishes, Smooth uphill and sizes. This test never works
//! out where a ramp goes. Bounded generated evidence, not a proof.
//!
//! PM1 leaves out maps with doors. The second test puts doors into some of the same maps, and
//! checks that the ramps, heights and lifts stay what the model says without them.
#![cfg(not(target_family = "wasm"))]

#[path = "../fixtures/explicit_perimeter.rs"]
mod explicit_perimeter;

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Finish, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, LinkId, Travel, Traversal, WalkRoute};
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

/// The order of a tile's ways in the model's answers.
const SIDES: [Side; 4] = [Side::East, Side::South, Side::West, Side::North];

#[derive(Clone, Debug)]
struct Map {
    dims: Dimensions,
    /// Auto Wall, and the walls that it paints on every side that joins nothing. No way goes there,
    /// so the model isn't asked about them.
    exterior_walls: bool,
    /// Where column 0 and row 0 are.
    origin: Spot,
    /// Height in ticks and Smooth uphill.
    tiles: BTreeMap<Spot, (i32, bool)>,
    /// A wall between a spot and the next one east or south, painted from the second one or not.
    walls: BTreeMap<[Spot; 2], bool>,
    /// Doors in the same way. The model has none, so it isn't asked about them.
    doors: BTreeMap<[Spot; 2], bool>,
    /// Ramp or Step, painted between a spot and the next one east or south.
    finishes: BTreeMap<[Spot; 2], bool>,
    /// Steps in the largest length that fits both half a tile and half the body.
    steps: i64,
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
    /// Height units in one tick, in the body and in one tile's width.
    tick: i64,
    tall: i64,
    tile: i64,
}

impl Map {
    fn units(&self) -> Units {
        let [cell, body, elevation, tall] = [
            self.dims.cell_mm,
            self.dims.body_width_mm,
            self.dims.elevation_mm,
            self.dims.body_height_mm,
        ]
        .map(i64::from);
        // A tick is a tenth of `elevation` mm, so heights are tenths of a millimeter over `unit`.
        let shared = gcd(cell, body);
        let unit = gcd(elevation, tall * 10);
        Units {
            half: cell / shared * self.steps,
            body: body / shared * self.steps,
            tick: elevation / unit,
            tall: tall * 10 / unit,
            // Rounding down is exact here: a rise is a whole number of units.
            tile: cell * 10 / unit,
        }
    }

    /// Whether the model also moves the body along every way. That takes trying every whole
    /// place, so only where there aren't too many.
    fn swept(&self) -> bool {
        self.units().half <= 16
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
        let line = |[[x, z], to]: [Spot; 2]| format!("{x}:{z}:{}", letter(side_to([x, z], to)));
        let list = |words: Vec<String>| match words.is_empty() {
            true => "-".into(),
            false => words.join(","),
        };
        let walls = list(self.walls.keys().map(|&ends| line(ends)).collect());
        let finishes = self.finishes.iter().map(|(&ends, &ramp)| {
            let finish = if ramp { 'R' } else { 'S' };
            format!("{}:{finish}", line(ends))
        });
        let ways: Vec<_> = self
            .ways
            .iter()
            .map(|([x, z], side, places)| {
                let places: Vec<_> = places.iter().map(|at| format!(":{at}")).collect();
                format!("{x}:{z}:{}{}", letter(*side), places.concat())
            })
            .collect();
        format!(
            "{} {} {} {} {} {} {walls} {} {}",
            units.half,
            units.body,
            match self.swept() {
                true => units.tall.to_string(),
                false => "-".into(),
            },
            REACH * units.tick,
            units.tile,
            rows.join("/"),
            list(finishes.collect()),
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
        let walls = self.walls.iter().map(|wall| (BoundaryKind::Wall, wall));
        let doors = self.doors.iter().map(|door| (BoundaryKind::Door, door));
        for (i, (kind, (&[a, b], &from_second))) in walls.chain(doors).enumerate() {
            let [at, to] = if from_second { [b, a] } else { [a, b] };
            let boundary = Boundary {
                id: BoundaryId(i as u64 + 1),
                kind,
            };
            edits.push(Edit::SetBoundary(self.id(at), side_to(at, to), boundary));
        }
        edits.extend(self.finishes.iter().map(|(&[a, b], &ramp)| {
            let finish = if ramp { Finish::Ramp } else { Finish::Step };
            Edit::SetFinish(self.id(a), self.id(b), finish)
        }));
        let map = Dungeon::default().edited(&edits).unwrap();
        match self.exterior_walls {
            true => explicit_perimeter::with_perimeter(&map, REACH as u32).compile(),
            false => map.compile(),
        }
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

/// The lower and the upper end where a route goes straight up or down at `x`.
fn lift_at(line: &[[f64; 2]], x: f64) -> Option<[f64; 2]> {
    let mut lifts = line.windows(2).filter(|p| {
        let [[from, y0], [to, y1]] = [p[0], p[1]];
        (from - x).abs() < 1e-9 && (to - x).abs() < 1e-9 && (y1 - y0).abs() > 1e-8
    });
    let lift = lifts
        .next()
        .map(|p| [p[0][1].min(p[1][1]), p[0][1].max(p[1][1])]);
    assert!(lifts.next().is_none());
    lift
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
    let mut dims = Dimensions {
        cell_mm: random.pick(&[2000, 2000, 1999, 1601]),
        body_width_mm: random.pick(&[500, 500, 1, 333, 1200]),
        elevation_mm: random.pick(&[250, 250, 251, 100, 400]),
        ..Dimensions::default()
    };
    dims.body_height_mm = random.pick(&[1800, 1800, 1650, 2700]);
    // Four steps where one would do, so that there are places in between.
    let mut steps = 4;
    match round % 4 {
        // A body almost as wide as a tile, with thin walls to fit it.
        1 => {
            dims.cell_mm = random.pick(&[1601, 2000, 3000, 100_000]);
            dims.wall_thickness_mm = 1;
            dims.body_width_mm = dims.cell_mm - random.pick(&[1, 2, 500]);
        }
        // Sizes with few whole places. See `swept`.
        2 => {
            dims.cell_mm = random.pick(&[2000, 2000, 2800]);
            dims.body_width_mm = dims.cell_mm / 4;
            steps = 2;
            if random.one_in(2) {
                dims.body_width_mm = random.pick(&[3, 1]) * dims.cell_mm / 4;
                dims.wall_thickness_mm = 100;
                steps = 3;
            }
        }
        _ => (),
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
    // No finish at all, a few, many of both, mostly ramps, or nothing but ramps. Any two tiles
    // beside each other can have one, also at one height, too far apart or with a wall between.
    let mut finishes = BTreeMap::new();
    let (painted, ramps) = [(0, 1), (1, 1), (3, 1), (2, 3), (4, 4)][round % 5];
    for &at in tiles.keys() {
        for to in [next(at, Side::East), next(at, Side::South)] {
            if tiles.contains_key(&to) && random.below(4) < painted {
                finishes.insert([at, to], random.below(4) < ramps);
            }
        }
    }
    Map {
        dims,
        exterior_walls: random.one_in(2),
        origin: [0; 2].map(|_| random.pick(&[0, -7, 1000])),
        tiles,
        walls,
        doors: BTreeMap::new(),
        finishes,
        steps,
        ways: Vec::new(),
    }
}

/// Places on a few ways: around the two where a lift can be, at the ends and in between.
fn add_ways(random: &mut Random, map: &mut Map, first: Option<(Spot, Side)>) {
    let Units { half, body, .. } = map.units();
    let spots: Vec<_> = map.tiles.keys().copied().collect();
    while map.ways.len() < 6 {
        let (mut at, mut side) = (random.pick(&spots), random.pick(&Side::ALL));
        if let (Some(way), true) = (first, map.ways.is_empty()) {
            (at, side) = way;
        }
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

/// Two maps in a row. The first has no ramp from `low` to `high`, and only one tile, wall or
/// finish somewhere else is different in the second.
#[derive(Clone, Copy, Debug)]
struct Twin {
    index: usize,
    low: Spot,
    high: Spot,
    change: Change,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Change {
    /// Gives `low` its ramp.
    FarTile,
    Wall,
    /// Changes nothing for `low`, though the ramp that crossed its own is painted over.
    Finish,
}

/// Writes four tiles of a corner into the map, each a number of ticks above one height, and
/// with Smooth uphill or not. Nothing else around the first three goes up, asks for a ramp or
/// has a wall or a finish.
fn corner(random: &mut Random, map: &mut Map, back: bool, four: [(i32, bool); 4]) -> [Spot; 4] {
    loop {
        let low = [0; 2].map(|_| random.below(SIZE as u64) as i32);
        let ahead = random.pick(&Side::ALL);
        let across = random.pick(&match ahead {
            Side::East | Side::West => [Side::North, Side::South],
            _ => [Side::East, Side::West],
        });
        let high = next(low, ahead);
        let beside = next(high, across);
        // On the far side of `beside`, or between it and `low`.
        let far = if back {
            next(low, across)
        } else {
            next(beside, ahead)
        };
        let spots = [low, high, beside, far];
        if spots.iter().flatten().any(|n| !(0..SIZE).contains(n)) {
            continue;
        }
        let base = map.tiles.values().next().unwrap().0;
        for around in [low, high, beside] {
            for side in Side::ALL {
                if let Some(tile) = map.tiles.get_mut(&next(around, side)) {
                    *tile = (base, false);
                }
            }
            map.walls.retain(|ends, _| !ends.contains(&around));
            map.finishes.retain(|ends, _| !ends.contains(&around));
        }
        for (at, (ticks, smooth)) in spots.into_iter().zip(four) {
            map.tiles.insert(at, (base + ticks, smooth));
        }
        return spots;
    }
}

fn line_of(a: Spot, b: Spot) -> [Spot; 2] {
    [a.min(b), a.max(b)]
}

fn generate_maps() -> (Vec<Map>, Vec<Twin>) {
    let mut random = Random(162);
    let (mut maps, mut twins) = (Vec::new(), Vec::new());
    for round in 0..260 {
        let mut map = generate_map(&mut random, round);
        let mut first = None;
        if round % 6 == 5 {
            // `low` can go up to `high`, and so can `beside`, across. Then neither gets a ramp.
            // A second way up for `beside`, to `far` or none through a wall, gives `low` its own.
            let four = [(5, true), (25, false), (15, true), (10, false)];
            let [low, high, beside, far] = corner(&mut random, &mut map, false, four);
            let mut twin = map.clone();
            let change = match round % 18 {
                5 => {
                    // Up from `beside` to `far` too.
                    twin.tiles.get_mut(&far).unwrap().0 += 20;
                    Change::FarTile
                }
                11 => {
                    let ends = line_of(beside, high);
                    twin.walls.insert(ends, random.one_in(2));
                    Change::Wall
                }
                _ => {
                    twin.finishes
                        .insert(line_of(beside, high), random.one_in(2));
                    Change::Finish
                }
            };
            twins.push(Twin {
                index: maps.len(),
                low,
                high,
                change,
            });
            add_ways(&mut random, &mut map, None);
            maps.push(map);
            map = twin;
        } else if round % 10 == 3 || round % 10 == 6 {
            // The highest lift there can be: 0.7 up onto a tile where ramps go on up around the
            // corner, 0.7 each.
            let four = [(0, false), (70, false), (140, false), (210, false)];
            let [low, high, beside, far] = corner(&mut random, &mut map, true, four);
            map.finishes.insert(line_of(high, beside), true);
            map.finishes.insert(line_of(beside, far), true);
            map.walls.remove(&line_of(beside, far));
            first = Some(match random.one_in(2) {
                true => (low, side_to(low, high)),
                false => (high, side_to(high, low)),
            });
        } else if round % 12 == 4 {
            // 0.7 is a tile's width here, or 1 mm more. There are ramps only in the first case:
            // one from Smooth uphill, and one that is painted around the corner from it.
            map.dims.elevation_mm = 250;
            map.dims.cell_mm = 1750 - (round % 24 / 12) as u32;
            let four = [(0, true), (70, false), (0, false), (0, false)];
            let [_, high, beside, _] = corner(&mut random, &mut map, true, four);
            map.finishes.insert(line_of(high, beside), true);
        }
        add_ways(&mut random, &mut map, first);
        maps.push(map);
    }
    (maps, twins)
}

#[derive(Debug, Default)]
struct Seen {
    ramps: usize,
    painted: usize,
    /// Exactly a tile's width up, from Smooth uphill and painted.
    steepest: [usize; 2],
    too_steep: usize,
    turning: usize,
    crossings: usize,
    raised: usize,
    joined: usize,
    swept: usize,
    beside_ramps: usize,
    plain_steps: usize,
    apart: usize,
    walled: usize,
    places: usize,
    lifts: usize,
    highest: usize,
    wide: usize,
    /// Ways through a door, how many of them are on a ramp, and the lifts there.
    doors: usize,
    door_ramps: usize,
    door_lifts: usize,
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
    let [ramps, heights, open, places] = answers[..] else {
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
    // How much more than a tile's width the rise between two tiles is, in tenths of a millimeter.
    let over = |a: Spot, b: Spot| {
        let rise = i64::from((map.tiles[&a].0 - map.tiles[&b].0).abs());
        rise * i64::from(map.dims.elevation_mm) - i64::from(map.dims.cell_mm) * 10
    };
    for &(a, b) in &ramps {
        let painted = map.finishes.contains_key(&line_of(a, b));
        let steepest = usize::from(over(a, b) == 0);
        seen.painted += usize::from(painted);
        seen.steepest[usize::from(painted)] += steepest;
    }
    // Two joined tiles with a painted Ramp that is 1 mm too steep, so there is none.
    seen.too_steep += map
        .finishes
        .iter()
        .filter(|(&[a, b], &ramp)| {
            let apart = i64::from((map.tiles[&a].0 - map.tiles[&b].0).abs()) > REACH;
            ramp && over(a, b) == 10 && !apart && !map.walls.contains_key(&[a, b])
        })
        .count();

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
    let (heights, open) = (grid(heights), grid(open));
    assert_eq!(heights.len(), (SIZE * SIZE) as usize);
    assert_eq!(open.len(), (SIZE * SIZE) as usize);

    let has_ramp = |a: Spot, b: Spot| ramps.contains(&(a, b)) || ramps.contains(&(b, a));
    let ways_up = |at: Spot| SIDES.map(|side| has_ramp(at, next(at, side)));
    let on_ramp = |at: Spot| ways_up(at).contains(&true);
    for (&at, height) in &heights {
        let Some(&(painted, _)) = map.tiles.get(&at) else {
            assert_eq!(height, "-");
            assert_eq!(open[&at], "----");
            continue;
        };
        let standing = ticks(height);
        near(compiled.standing_center(map.id(at)).unwrap()[1], standing);
        seen.raised += usize::from(standing > f64::from(painted) + 1e-9);
        let [east, south, west, north] = ways_up(at);
        seen.turning += usize::from((east || west) && (south || north));
        seen.crossings += usize::from(east && south && west && north);

        assert_eq!(open[&at].len(), 4);
        for (side, way) in SIDES.into_iter().zip(open[&at].chars()) {
            let to = next(at, side);
            let link = LinkId::Neighbor(map.id(at), map.id(to));
            let game = compiled.traversal(link);
            if way == '-' {
                assert_eq!(game, None, "{map:?} {at:?} {side:?}");
                if let Some(other) = map.tiles.get(&to) {
                    let far = i64::from((painted - other.0).abs()) > REACH;
                    seen.apart += usize::from(far);
                    seen.walled += usize::from(!far);
                }
                continue;
            }
            if map.doors.contains_key(&line_of(at, to)) {
                // Joined through the door. Whether it's open is up to the door and the body.
                let travel = compiled.links()[&link].travel;
                assert!(matches!(travel, Travel::Door(_)), "{map:?} {at:?} {side:?}");
                seen.doors += 1;
                seen.door_ramps += usize::from(has_ramp(at, to));
                continue;
            }
            // Open where the model moved the body along the way, or joined where it didn't.
            assert_eq!(
                way,
                if map.swept() { 'o' } else { 'j' },
                "{map:?} {at:?} {side:?}"
            );
            assert_eq!(game, Some(&Traversal::Walk), "{map:?} {at:?} {side:?}");
            seen.joined += 1;
            seen.swept += usize::from(map.swept());
            let beside = on_ramp(at) || on_ramp(to);
            seen.beside_ramps += usize::from(beside);
            seen.plain_steps += usize::from(!beside && painted != map.tiles[&to].0);
            seen.wide += usize::from(beside && 10 * units.body > 9 * units.half);
        }
    }

    // The most that the law allows, in ticks: 0.7, and for the part of a tile that the body is
    // wide the same part of 0.7, or of what a ramp can rise if that is less.
    let most = REACH as f64
        + (REACH as f64).min(units.tile as f64 / units.tick as f64) * units.body as f64
            / units.half as f64;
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
            let lift = lift_at(line, along);
            // On a lift both floors touch the body, so the player's height is the upper one.
            let (low, height) = match answer.split_once('^') {
                Some((low, high)) => (Some(ticks(low)), ticks(high)),
                None => (None, ticks(answer)),
            };
            near(height_at(line, along), height);
            assert_eq!(
                lift.is_some(),
                low.is_some(),
                "{map:?} {at:?} {side:?} {gone}"
            );
            if let (Some([from, to]), Some(low)) = (lift, low) {
                near(from, low);
                near(to, height);
                seen.lifts += 1;
                seen.highest += usize::from(height - low > most - 1e-6);
                let door = map.doors.contains_key(&line_of(*at, next(*at, *side)));
                seen.door_lifts += usize::from(door);
            }
            seen.places += 1;
        }
    }
    ramps
}

/// The model's answer for each of these maps.
fn answers(maps: &[Map]) -> Vec<&'static str> {
    // First the hashes of the files that gave the answers, for tools/verify.sh.
    let mut lines = MODEL.lines().skip(4);
    let answers = maps
        .iter()
        .map(|map| {
            let (query, answer) = lines.next().unwrap().split_once(" = ").unwrap();
            assert_eq!(query, map.query(), "{map:?}: maps.txt is out of date");
            answer
        })
        .collect();
    assert_eq!(lines.next(), None);
    answers
}

#[test]
fn generated_painted_maps_match_the_bend_model() {
    let (maps, twins) = generate_maps();
    let mut seen = Seen::default();
    let ramps: Vec<_> = maps
        .iter()
        .zip(answers(&maps))
        .map(|(map, answer)| check(map, answer, &mut seen))
        .collect();

    // One other tile or wall decides, and the tile is next to neither end of the ramp. A
    // finish painted over the other ramp doesn't.
    let [far, wall, finish] = [Change::FarTile, Change::Wall, Change::Finish].map(|change| {
        let twins = twins.iter().filter(|twin| twin.change == change);
        twins
            .map(|twin| {
                let ramp = (twin.low, twin.high);
                assert!(!ramps[twin.index].contains(&ramp), "{twin:?}");
                let has = ramps[twin.index + 1].contains(&ramp);
                assert_eq!(has, change != Change::Finish, "{twin:?}");
            })
            .count()
    });

    // Fixed seed, so these only fail if the generator stops reaching a kind of place.
    println!(
        "{} maps, {far} far tiles, {wall} walls, {finish} finishes, {seen:?}",
        maps.len()
    );
    assert!(maps.len() > 300 && far > 10 && wall > 10 && finish > 10);
    assert!(seen.ramps > 3_500 && seen.painted > 3_000, "{seen:?}");
    let [smooth, painted] = seen.steepest;
    assert!(smooth > 5 && painted > 5 && seen.too_steep > 5, "{seen:?}");
    assert!(seen.turning > 1_300 && seen.crossings > 120, "{seen:?}");
    assert!(seen.raised > 3_000 && seen.wide > 3_500, "{seen:?}");
    assert!(seen.joined > 27_000 && seen.swept > 8_000, "{seen:?}");
    assert!(
        seen.beside_ramps > 17_000 && seen.plain_steps > 6_000,
        "{seen:?}"
    );
    assert!(seen.apart > 1_400 && seen.walled > 1_300, "{seen:?}");
    assert!(
        seen.places > 11_000 && seen.lifts > 800 && seen.highest > 30,
        "{seen:?}"
    );
}

/// A door between two joined tiles changes no ramp, height or lift: the model's answers for
/// the same map without the door still hold. No law covers these maps.
#[test]
fn doors_change_no_ramp_height_or_lift() {
    let (maps, _) = generate_maps();
    let mut random = Random(356);
    let mut seen = Seen::default();
    for (map, answer) in maps.iter().zip(answers(&maps)).step_by(5) {
        let mut map = map.clone();
        for &at in map.tiles.keys() {
            for to in [next(at, Side::East), next(at, Side::South)] {
                let ends = [at, to];
                let free = map.tiles.contains_key(&to) && !map.walls.contains_key(&ends);
                if free && random.one_in(2) {
                    map.doors.insert(ends, random.one_in(2));
                }
            }
        }
        check(&map, answer, &mut seen);
    }
    println!("{seen:?}");
    assert!(seen.doors > 2_500 && seen.door_ramps > 600, "{seen:?}");
    assert!(seen.places > 2_000 && seen.door_lifts > 70, "{seen:?}");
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
