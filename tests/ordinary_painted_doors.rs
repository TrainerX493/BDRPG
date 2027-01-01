//! Which ways are open on painted maps with doors (#162).
//!
//! The expected answers were made by the Bend model of verification/painted-doors-162, from the
//! same painted map: tiles, walls, finishes, Smooth uphill, doors and sizes. This test never
//! works out by itself which way a door shuts. Bounded generated evidence, not a proof.
#![cfg(not(target_family = "wasm"))]

#[path = "../fixtures/explicit_perimeter.rs"]
mod explicit_perimeter;

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Finish, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::collections::{BTreeMap, BTreeSet};

/// Painted maps and the model's answers. The format is in answers.bend beside it, and how to
/// make it again is in the README there.
const MODEL: &str = include_str!("../verification/painted-doors-162/maps.txt");

/// Rows and columns of every map.
const SIZE: i32 = 5;

/// Two joined tiles are at most 0.7 apart, in the ticks that heights are painted in.
const REACH: i32 = 70;

/// The order of a tile's ways in the model's answers.
const SIDES: [Side; 4] = [Side::East, Side::South, Side::West, Side::North];

const LETTERS: [char; 4] = ['E', 'S', 'W', 'N'];

type Spot = [i32; 2];

/// One side of one tile, by its place in `SIDES`. Walls and doors are painted there. It's also
/// the way from that tile to the next one.
type Face = (Spot, usize);

/// The same edge from the next tile, and the way back.
fn facing(([x, z], side): Face) -> Face {
    let to = [[x + 1, z], [x, z + 1], [x - 1, z], [x, z - 1]];
    (to[side], (side + 2) % 4)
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
    walls: BTreeSet<Face>,
    doors: BTreeSet<Face>,
    /// Ramp or Step, painted on the east or south side of a spot.
    finishes: BTreeMap<Face, bool>,
    ways: Vec<(Face, Vec<i64>)>,
}

/// One map in the whole units that the model works in.
struct Units {
    /// Steps in half a tile, from the body's center to its edge, in half a doorway's width and
    /// in half a frame's thickness.
    half: i64,
    body: i64,
    wide: i64,
    thick: i64,
    /// Height units in one tick, and how high the body, a doorway and a frame are.
    tick: i64,
    tall: i64,
    room: i64,
    top: i64,
    /// The most that a ramp can rise: one tile's width.
    steep: i64,
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

impl Map {
    fn units(&self) -> Units {
        let d = &self.dims;
        // Half of each length, in half millimeters.
        let lengths = [
            d.cell_mm,
            d.body_width_mm,
            d.door_width_mm,
            d.wall_thickness_mm,
        ];
        let step = lengths.map(i64::from).into_iter().fold(0, gcd);
        let [half, body, wide, thick] = lengths.map(|mm| i64::from(mm) / step);
        // A tick is a tenth of `elevation_mm`, so heights are in tenths of a millimeter.
        let elevation = i64::from(d.elevation_mm);
        let heights =
            [d.body_height_mm, d.door_height_mm, d.wall_height_mm].map(|mm| i64::from(mm) * 10);
        let unit = heights.into_iter().fold(elevation, gcd);
        let [tall, room, top] = heights.map(|height| height / unit);
        Units {
            half,
            body,
            wide,
            thick,
            tick: elevation / unit,
            tall,
            room,
            top,
            // Rounding down is exact here: a rise is a whole number of units.
            steep: i64::from(d.cell_mm) * 10 / unit,
        }
    }

    fn lowest(&self) -> i32 {
        self.tiles.values().map(|tile| tile.0).min().unwrap()
    }

    /// The painted map and the questions, as the model reads them.
    fn query(&self) -> String {
        let units = self.units();
        let list = |words: Vec<String>| match words.is_empty() {
            true => "-".into(),
            false => words.join(","),
        };
        let face = |([x, z], side): Face| format!("{x}:{z}:{}", LETTERS[side]);
        let rows = (0..SIZE).map(|z| {
            let row = (0..SIZE).map(|x| match self.tiles.get(&[x, z]) {
                None => "-".into(),
                Some(&(ticks, smooth)) => {
                    let height = i64::from(ticks - self.lowest()) * units.tick;
                    format!("{}{height}", if smooth { "s" } else { "" })
                }
            });
            row.collect::<Vec<_>>().join(",")
        });
        // PM1's map has a wall on the line between two spots, from either side.
        let lines: BTreeSet<_> = self
            .walls
            .iter()
            .map(|&wall| if wall.1 < 2 { wall } else { facing(wall) })
            .collect();
        let finishes = self.finishes.iter().map(|(&at, &ramp)| {
            let finish = if ramp { 'R' } else { 'S' };
            format!("{}:{finish}", face(at))
        });
        let ways = self.ways.iter().map(|(way, places)| {
            let places: Vec<_> = places.iter().map(|at| format!(":{at}")).collect();
            format!("{}{}", face(*way), places.concat())
        });
        let Units {
            half,
            body,
            wide,
            thick,
            tall,
            room,
            top,
            ..
        } = units;
        format!(
            "{half} {body} {tall} {wide} {thick} {room} {top} {} {} {} {} {} {} {}",
            i64::from(REACH) * units.tick,
            units.steep,
            rows.collect::<Vec<_>>().join("/"),
            list(lines.into_iter().map(face).collect()),
            list(finishes.collect()),
            list(self.doors.iter().copied().map(face).collect()),
            list(ways.collect()),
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

    fn link(&self, way: Face) -> LinkId {
        LinkId::Neighbor(self.id(way.0), self.id(facing(way).0))
    }

    fn compile(&self) -> CompiledMap {
        let mut edits = vec![
            Edit::SetDimensions(self.dims),
            Edit::SetExteriorWalls(self.exterior_walls),
        ];
        let tiles = self.tiles.keys();
        edits.extend(tiles.map(|&at| Edit::Paint(self.id(at), self.cell(at))));
        let tiles = self.tiles.iter();
        edits.extend(tiles.map(|(&at, tile)| Edit::SetSmoothUphill(self.id(at), tile.1)));
        let walls = self.walls.iter().map(|face| (BoundaryKind::Wall, face));
        let doors = self.doors.iter().map(|face| (BoundaryKind::Door, face));
        for (i, (kind, &(at, side))) in walls.chain(doors).enumerate() {
            let id = BoundaryId(i as u64 + 1);
            edits.push(Edit::SetBoundary(
                self.id(at),
                SIDES[side],
                Boundary { id, kind },
            ));
        }
        edits.extend(self.finishes.iter().map(|(&at, &ramp)| {
            let finish = if ramp { Finish::Ramp } else { Finish::Step };
            Edit::SetFinish(self.id(at.0), self.id(facing(at).0), finish)
        }));
        let map = Dungeon::default().edited(&edits).unwrap();
        match self.exterior_walls {
            true => explicit_perimeter::with_perimeter(&map, REACH as u32).compile(),
            false => map.compile(),
        }
    }

    /// The route of a way, as height in meters over distance walked in tiles.
    fn route(&self, map: &CompiledMap, way: Face) -> Option<Vec<[f64; 2]>> {
        let start = map.dimensions().center(self.cell(way.0));
        let (axis, sign) = match SIDES[way.1] {
            Side::East => (0, 1.0),
            Side::West => (0, -1.0),
            Side::South => (2, 1.0),
            Side::North => (2, -1.0),
        };
        let cell = map.dimensions().cell_meters();
        let route = map.walk_route(self.link(way))?;
        let along = |p: &[f64; 3]| [(p[axis] - start[axis]) * sign / cell, p[1]];
        Some(route.points().iter().map(along).collect())
    }

    /// The doors on a way: on this tile's side, and on the side of the next one.
    fn doors_on(&self, way: Face) -> Vec<Face> {
        let faces = [way, facing(way)];
        faces
            .into_iter()
            .filter(|face| self.doors.contains(face))
            .collect()
    }

    fn joined(&self, way: Face) -> bool {
        let other = facing(way);
        let (Some(a), Some(b)) = (self.tiles.get(&way.0), self.tiles.get(&other.0)) else {
            return false;
        };
        (a.0 - b.0).abs() <= REACH && !self.walls.contains(&way) && !self.walls.contains(&other)
    }
}

/// The lowest and the highest that a route gets at `x`. They differ where it goes straight up
/// or down.
fn heights_at(line: &[[f64; 2]], x: f64) -> [f64; 2] {
    let near = line
        .windows(2)
        .filter(|p| p[0][0] - 1e-9 <= x && x <= p[1][0] + 1e-9);
    let ends = near.flat_map(|p| {
        let [[from, y0], [to, y1]] = [p[0], p[1]];
        if to - from < 1e-9 {
            return [y0, y1];
        }
        [y0 + (y1 - y0) * ((x - from) / (to - from)).clamp(0.0, 1.0); 2]
    });
    ends.fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], y| {
        [low.min(y), high.max(y)]
    })
}

fn sizes(random: &mut Random, round: usize) -> Dimensions {
    let mut dims = Dimensions {
        body_width_mm: random.pick(&[500, 500, 1000]),
        wall_thickness_mm: random.pick(&[200, 200, 100, 400]),
        door_width_mm: random.pick(&[1200, 1200, 1000, 500]),
        door_height_mm: random.pick(&[2200, 2200, 2250, 2237, 2238, 2000, 1800, 1799]),
        elevation_mm: random.pick(&[250, 250, 251, 100, 400]),
        ..Dimensions::default()
    };
    // From frames that lose their bar on the lowest step to ones that keep it on every step.
    dims.wall_height_mm = dims.door_height_mm + random.pick(&[800, 800, 1, 50, 400, 1750, 2801]);
    match round % 5 {
        // A body as wide as fits between two walls, or about as wide as the doorway.
        1 => {
            let (body, wall) = random.pick(&[
                (1800, 200),
                (1600, 400),
                (1200, 200),
                (1200, 800),
                (1300, 200),
            ]);
            dims.body_width_mm = body;
            dims.wall_thickness_mm = wall;
            dims.door_width_mm = body + random.pick(&[0, 0, 100, 180]) - random.pick(&[0, 0, 20]);
        }
        // Low frames that the body can go over, and a body that can go beneath them on a ramp.
        2 => {
            let wall = random.pick(&[2, 40, 100, 300]);
            dims.wall_height_mm = wall;
            dims.door_height_mm = random.pick(&[1, wall / 2, wall - 1]);
            dims.door_width_mm = random.pick(&[1200, 300]);
            dims.body_height_mm = random.pick(&[20, 100, 300, 1800]);
            dims.eye_mm = 10;
            dims.elevation_mm = random.pick(&[250, 400]);
        }
        // Lengths that share no larger unit than 1 mm.
        4 if round % 15 == 4 => {
            dims.cell_mm = random.pick(&[1999, 1601]);
            dims.body_width_mm = random.pick(&[333, 500, 1201]);
            dims.wall_thickness_mm = random.pick(&[57, 200, 1]);
        }
        _ => (),
    }
    dims
}

fn generate_map(random: &mut Random, round: usize) -> Map {
    let dims = sizes(random, round);
    // The model takes long over fine steps, so those maps are small.
    let size = if dims.cell_mm.is_multiple_of(100) {
        SIZE
    } else {
        2
    };
    let base = random.pick(&[0, 0, -400, 327_000, -327_600]);
    let style = random.below(5);
    let mut tiles = BTreeMap::new();
    for z in 0..size {
        for x in 0..size {
            if size == SIZE && random.one_in(12) {
                continue;
            }
            let ticks = match style {
                0 => random.pick(&[0, 0, 1, 3, 6, 10, 30, 60, 70, 71]),
                1 => 10 * x + random.pick(&[0, 0, 0, 10 * z]),
                2 => random.pick(&[0, 0, 10, 10, 20, 30]),
                3 => random.pick(&[0, 0, 16, 20, 31, 32, 33, 64]),
                _ => 35 * (x + z) + random.pick(&[0, 0, 5]),
            };
            tiles.insert([x, z], (base + ticks, random.below(3) > 0));
        }
    }
    let mut map = Map {
        dims,
        exterior_walls: random.one_in(2),
        origin: [0; 2].map(|_| random.pick(&[0, -7, 1000])),
        tiles,
        walls: BTreeSet::new(),
        doors: BTreeSet::new(),
        finishes: BTreeMap::new(),
        ways: Vec::new(),
    };
    let painted = random.below(4);
    let spots: Vec<_> = map.tiles.keys().copied().collect();
    for &at in &spots {
        for side in 0..4 {
            let (face, other) = ((at, side), facing((at, side)));
            let Some(&(height, _)) = map.tiles.get(&other.0) else {
                // A door to nothing.
                if random.one_in(10) {
                    map.doors.insert(face);
                }
                continue;
            };
            if side > 1 {
                continue;
            }
            if random.below(4) < painted {
                map.finishes.insert(face, random.below(4) > 0);
            }
            // The two sides of a step are painted on their own. Two level tiles share one.
            let sides = match random.below(6) {
                0 => vec![face],
                1 => vec![other],
                2 if height != map.tiles[&at].0 => vec![face, other],
                _ => vec![],
            };
            for side in sides {
                match random.one_in(12) {
                    true => map.walls.insert(side),
                    false => map.doors.insert(side),
                };
            }
        }
    }
    map
}

/// Places on a few ways: at the ends, where a lift can be and just before and after, and where
/// the body comes to a frame and leaves it.
fn add_ways(random: &mut Random, map: &mut Map) {
    let Units {
        half, body, thick, ..
    } = map.units();
    let spots: Vec<_> = map.tiles.keys().copied().collect();
    while map.ways.len() < 4 {
        let way = (random.pick(&spots), random.pick(&[0, 1, 2, 3]));
        if !map.tiles.contains_key(&facing(way).0) {
            continue;
        }
        let mut places = vec![
            random.pick(&[0, 2 * half]),
            half - body - thick,
            half - body - 1,
            half - body,
            half + body,
            half + body + 1,
            half + body + thick,
        ];
        places.retain(|at| (0..=2 * half).contains(at));
        places.sort_unstable();
        places.dedup();
        map.ways.push((way, places));
    }
}

/// The lowest and the highest that the game's route gets on its way through a frame, in
/// millimeters above the tile that the door is on.
fn in_doorway(map: &Map, line: &[[f64; 2]], door: Face) -> [f64; 2] {
    let dims = &map.dims;
    let reach =
        f64::from(dims.body_width_mm + dims.wall_thickness_mm) / 2.0 / f64::from(dims.cell_mm);
    let turns = line.iter().map(|p| p[0]);
    let places = turns.filter(|x| (x - 0.5).abs() < reach);
    let base = dims.height(map.cell(door.0).level);
    let ends = places
        .chain([0.5 - reach, 0.5 + reach])
        .flat_map(|x| heights_at(line, x))
        .map(|y| (y - base) * 1000.0);
    ends.fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], y| {
        [low.min(y), high.max(y)]
    })
}

/// How far the higher tile of a way is above the tile that this door is painted on, in tenths of
/// a millimeter.
fn step_up(map: &Map, way: Face, door: Face) -> i64 {
    let higher = map.tiles[&way.0].0.max(map.tiles[&facing(way).0].0);
    i64::from(higher - map.tiles[&door.0].0) * i64::from(map.dims.elevation_mm)
}

/// The lowest whole doorway, in millimeters, that the head fits under on this way through one
/// door with a bar. It only picks a size to test: the model still has to say where the way is
/// shut.
fn lowest_doorway(map: &Map, way: Face, door: Face) -> u32 {
    let line = map.route(&map.compile(), way).unwrap();
    let head = in_doorway(map, &line, door)[1] + f64::from(map.dims.body_height_mm);
    (head - step_up(map, way, door) as f64 / 10.0 - 1e-6).ceil() as u32
}

/// A way that has to be open, or shut, there and back in the map at `index`.
struct Known {
    index: usize,
    way: Face,
    open: bool,
}

/// The examples on the law's page, PD1.md, most at the default sizes: heights in ticks, doors, and
/// whether the way from the first tile to the second one is open.
fn examples() -> Vec<(Map, bool)> {
    let map = |heights: [Option<i32>; 4], doors: &[Face], ramps: &[Face]| {
        let spots = [[0, 0], [1, 0], [1, 1], [0, 1]];
        let tiles = spots.into_iter().zip(heights);
        Map {
            dims: Dimensions::default(),
            exterior_walls: false,
            origin: [0, 0],
            tiles: tiles
                .filter_map(|(at, h)| Some((at, (h?, false))))
                .collect(),
            walls: BTreeSet::new(),
            doors: doors.iter().copied().collect(),
            finishes: ramps.iter().map(|&at| (at, true)).collect(),
            ways: vec![(WAY, vec![15])],
        }
    };
    const WAY: Face = ([0, 0], 0);
    let (first, second) = (WAY, facing(WAY));
    let step = |h, doors: &[Face]| map([Some(0), Some(h), None, None], doors, &[]);
    let slope = |h, doors: &[Face]| map([Some(0), Some(h), None, None], doors, &[WAY]);
    // Up from the second tile by `a`, and by `b` more around the corner to the tile beside the
    // first one.
    let around = [([1, 0], 1), ([0, 1], 0)];
    let turn = |h, a, b, door| {
        let heights = [Some(0), Some(h), Some(h + a), Some(h + a + b)];
        map(heights, &[door], &around)
    };
    // The same from the first tile, which is `h` lower than the second one here.
    let from_lower = |h, a, b, door| {
        let heights = [Some(0), Some(h), Some(a + b), Some(a)];
        map(heights, &[door], &[([0, 0], 1), ([0, 1], 0)])
    };
    let through = |mut map: Map| {
        map.finishes.insert(WAY, true);
        map
    };
    let wind = |doors: &[Face]| {
        let heights = [Some(0), Some(70), Some(140), Some(210)];
        map(heights, doors, &[WAY, around[0], around[1]])
    };
    let one = |a, c, door| map([Some(a), Some(a), Some(c), None], &[door], &around[..1]);
    let sized = |mut map: Map, change: fn(&mut Dimensions, u32), to| {
        change(&mut map.dims, to);
        map
    };
    let doorway = |map, to| sized(map, |dims, mm| dims.door_height_mm = mm, to);
    let body = |map, to| sized(map, |dims, mm| dims.body_width_mm = mm, to);
    let elsewhere = [([0, 0], 1), ([0, 0], 2), ([0, 0], 3)];
    let elsewhere = elsewhere
        .into_iter()
        .chain([([1, 0], 0), ([1, 0], 1), ([1, 0], 3)]);
    let elsewhere: Vec<_> = elsewhere.collect();
    let mut examples = Vec::new();
    // A door on either tile, or on both, of any step or ramp that a player can walk.
    for doors in [&[first][..], &[second], &[first, second]] {
        for h in [1, 20, 31, 32, 70] {
            examples.push((step(h, doors), true));
            examples.push((slope(h, doors), true));
        }
    }
    examples.extend([
        // As high as the player, and 1 mm lower.
        (doorway(step(20, &[first]), 1800), true),
        (doorway(step(20, &[first]), 1799), false),
        (doorway(step(20, &[second]), 1800), true),
        (doorway(step(20, &[second]), 1799), false),
        // The doorway of 1000 mm in a frame of 3000 mm on the lower tile has no bar at 2000 mm.
        (doorway(step(70, &[first]), 1250), true),
        (doorway(step(70, &[first]), 1249), false),
        (doorway(step(70, &[second]), 1250), false),
        // On a ramp the player is still below the higher tile while in the frame.
        (doorway(slope(70, &[second]), 1450), true),
        (doorway(slope(70, &[second]), 1449), false),
        // Ramps around the corner: between level tiles, and on a step with the door on either.
        (turn(0, 64, 64, first), true),
        (turn(0, 65, 65, first), false),
        (turn(20, 64, 64, first), true),
        (turn(20, 65, 65, first), false),
        (turn(20, 64, 64, second), true),
        (turn(20, 65, 65, second), false),
        // From the lower tile they lift the player less above the higher one.
        (from_lower(1, 70, 70, first), false),
        (from_lower(2, 70, 70, first), true),
        (from_lower(2, 70, 70, second), true),
        // A ramp through the door joins the higher tile to those ramps, and can shut the door.
        (from_lower(4, 70, 70, first), true),
        (through(from_lower(4, 70, 70, first)), false),
        (through(from_lower(4, 70, 70, second)), false),
        (through(from_lower(5, 70, 70, first)), true),
        // What counts is how far they climb together.
        (turn(0, 70, 58, first), true),
        (turn(0, 70, 59, first), false),
        (turn(0, 58, 70, first), true),
        (turn(0, 59, 70, first), false),
        // Without a bar no ramp shuts it.
        (turn(31, 70, 70, first), false),
        (turn(32, 70, 70, first), true),
        (turn(32, 70, 70, second), false),
        // Room for the highest ramps.
        (doorway(turn(0, 70, 70, first), 2238), true),
        (doorway(turn(0, 70, 70, first), 2237), false),
        (doorway(turn(70, 70, 70, second), 2238), true),
        // One ramp up beside the way, one down, and three that wind up around the corner.
        (one(0, 70, first), true),
        (doorway(one(0, 70, first), 2019), true),
        (doorway(one(0, 70, first), 2018), false),
        (doorway(one(70, 0, first), 1800), true),
        // Up from the second tile and then down below it: that corner lifts no one.
        (doorway(turn(0, 30, -60, first), 1800), true),
        (doorway(turn(0, 30, -60, first), 1799), false),
        (wind(&[first]), true),
        (wind(&[second]), true),
        (body(step(0, &[first]), 1200), true),
        (body(step(0, &[first]), 1201), false),
        (
            doorway(map([Some(0), Some(17), None, None], &elsewhere, &[]), 1),
            true,
        ),
    ]);
    // Not at the default sizes: a door that only a lift shuts. The body is wider than the doorway.
    // On the lower tile the head just touches the bottom of the low frame. The ramps lift the feet
    // to its top as soon as the front of the body comes to the higher tile.
    let mut past = turn(12, 16, 16, second);
    past.dims = Dimensions {
        body_height_mm: 300,
        eye_mm: 10,
        door_width_mm: 300,
        door_height_mm: 50,
        wall_height_mm: 100,
        ..past.dims
    };
    examples.push((past, false));
    // A body wider than the doorway goes beneath the frame on the higher tile, and meets the posts
    // of the one on the lower tile.
    for (doors, open) in [(&[second][..], true), (&[first, second], false)] {
        let mut beneath = slope(70, doors);
        beneath.dims = Dimensions {
            body_height_mm: 300,
            eye_mm: 10,
            door_width_mm: 300,
            ..beneath.dims
        };
        examples.push((beneath, open));
    }
    examples
}

fn generate_maps() -> (Vec<Map>, Vec<Known>) {
    let mut random = Random(1620);
    let (mut maps, mut known) = (Vec::new(), Vec::new());
    for round in 0..180 {
        let mut map = generate_map(&mut random, round);
        add_ways(&mut random, &mut map);
        let ways = map
            .tiles
            .keys()
            .flat_map(|&at| (0..4).map(move |side| (at, side)));
        let through = ways.filter_map(|way| {
            let one = <[Face; 1]>::try_from(map.doors_on(way)).ok()?;
            map.joined(way).then_some((way, one[0]))
        });
        let through: Vec<_> = through.collect();
        let fits = map.dims.body_width_mm <= map.dims.door_width_mm;
        if round % 5 != 2 && round % 4 < 3 && fits && !through.is_empty() {
            // Doors on a lower tile, by a whole number of millimeters.
            let mut on_lower = through.clone();
            on_lower.retain(|&(way, door)| {
                let step = step_up(&map, way, door);
                step > 0 && step % 10 == 0
            });
            let bar = round % 4 == 1 && !on_lower.is_empty();
            let (way, door) = random.pick(if bar { &on_lower } else { &through });
            let room = lowest_doorway(&map, way, door);
            let step = step_up(&map, way, door);
            // The way is open here, and shut in the next map.
            for (index, open) in [(maps.len(), true), (maps.len() + 1, false)] {
                known.push(Known { index, way, open });
            }
            if bar {
                // The doorways are 1 mm too low, but this door has no bar. In the next map each
                // frame is 1 mm higher, and so this one has a bar of 1 mm.
                map.dims.door_height_mm = room - 1;
                map.dims.wall_height_mm = room - 1 + (step / 10) as u32;
                maps.push(map.clone());
                map.dims.wall_height_mm += 1;
            } else {
                // This door has a bar. In the next map each doorway is 1 mm lower.
                map.dims.door_height_mm = room;
                let least = room + (step / 10) as u32 + 2;
                map.dims.wall_height_mm = map.dims.wall_height_mm.max(least);
                maps.push(map.clone());
                map.dims.door_height_mm = room - 1;
            }
        }
        maps.push(map);
    }
    for (map, open) in examples() {
        known.push(Known {
            index: maps.len(),
            way: map.ways[0].0,
            open,
        });
        maps.push(map);
    }
    (maps, known)
}

#[derive(Debug, Default)]
struct Seen {
    ramps: usize,
    raised: usize,
    places: usize,
    lifts: usize,
    /// Ways with no door on them, all open, though doors are around.
    clear: usize,
    open: usize,
    shut: usize,
    /// Ways through a door on the lower tile's side, the higher one's, both, or between two
    /// level tiles.
    lower: usize,
    higher: usize,
    both: usize,
    level: usize,
    /// The two tiles are joined by a ramp, or they aren't and one of them has another ramp.
    door_ramps: usize,
    other_ramps: usize,
    /// Without ramps the size of the doorway would let the player through, or not, and here it's
    /// the other way.
    shut_by_ramp: usize,
    open_by_ramp: usize,
    /// Without ramps, open only because the opening counts from the higher tile. And open through
    /// a doorway lower than the player, because there is no bar.
    from_higher: usize,
    no_bar: usize,
    /// Open because the feet are over the whole frame, or because the head is beneath it where
    /// it stands above a ramp.
    over: usize,
    beneath: usize,
    too_wide: usize,
}

fn face(text: &str) -> Face {
    let mut parts = text.split(':');
    let spot = [0; 2].map(|_| parts.next().unwrap().parse().unwrap());
    let side = parts.next().unwrap().parse().unwrap();
    (spot, LETTERS.into_iter().position(|c| c == side).unwrap())
}

fn check(map: &Map, answer: &str, seen: &mut Seen) -> BTreeMap<Face, bool> {
    let answers: Vec<_> = answer.split(' ').collect();
    let [ramps, heights, open, places] = answers[..] else {
        panic!("{answer}");
    };
    let compiled = map.compile();
    assert!(compiled.obstructed_floors().is_empty(), "{map:?}");

    let ramps: BTreeSet<_> = ramps.split(',').filter(|r| *r != "-").map(face).collect();
    let game: BTreeSet<_> = compiled.ramps().values().map(|r| (r.from, r.to)).collect();
    let model = ramps.iter().map(|&r| (map.id(r.0), map.id(facing(r).0)));
    assert_eq!(game, model.collect(), "{map:?}");
    seen.ramps += ramps.len();
    let has_ramp = |at: Face| ramps.contains(&at) || ramps.contains(&facing(at));
    let on_ramp = |at: Spot| (0..4).any(|side| has_ramp((at, side)));

    let units = map.units();
    let whole = (2 * units.half * units.tick) as f64;
    let near = |y: f64, answer: &str| {
        let ticks = answer.parse::<i64>().unwrap() as f64 / whole + f64::from(map.lowest());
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
    let mut ways = BTreeMap::new();
    for (&at, height) in &heights {
        let Some(&(painted, _)) = map.tiles.get(&at) else {
            assert_eq!([height, &open[&at]], ["-", "----"]);
            continue;
        };
        let standing = compiled.standing_center(map.id(at)).unwrap()[1];
        near(standing, height);
        let floor = compiled.dimensions().height(map.cell(at).level);
        seen.raised += usize::from(standing > floor + 1e-9);
        assert_eq!(open[&at].len(), 4);
        for (side, answer) in open[&at].chars().enumerate() {
            let way = (at, side);
            let game = compiled.traversal(map.link(way));
            if answer == '-' {
                assert_eq!(game, None, "{map:?} {way:?}");
                continue;
            }
            let doors = map.doors_on(way);
            let travel = compiled.links()[&map.link(way)].travel;
            assert_eq!(matches!(travel, Travel::Door(_)), !doors.is_empty());
            let is_open = match game.unwrap() {
                Traversal::Walk => true,
                // Only ever by a door on this way.
                Traversal::Blocked(Obstruction::AuthoredBoundary(edge, _)) => {
                    let mut edges = doors
                        .iter()
                        .map(|door| map.cell(door.0).edge(SIDES[door.1]));
                    assert!(edges.any(|door| door == *edge), "{map:?} {way:?} {edge:?}");
                    false
                }
                other => panic!("{map:?} {way:?}: {other:?}"),
            };
            assert_eq!(answer, if is_open { 'o' } else { 'x' }, "{map:?} {way:?}");
            ways.insert(way, is_open);
            if doors.is_empty() {
                seen.clear += 1;
                continue;
            }

            let other = map.tiles[&facing(way).0].0;
            let fits = map.dims.body_width_mm <= map.dims.door_width_mm;
            let higher = painted.max(other);
            let up = |door: &Face| i64::from(higher - map.tiles[&door.0].0) * units.tick;
            let bar = |door: &Face| up(door) + units.room < units.top;
            let by_size = doors.iter().all(|d| units.tall <= units.room || !bar(d));
            *if is_open {
                &mut seen.open
            } else {
                &mut seen.shut
            } += 1;
            let lower = doors.iter().any(|d| map.tiles[&d.0].0 < higher);
            *match (painted == other, doors.len(), lower) {
                (true, ..) => &mut seen.level,
                (_, 2, _) => &mut seen.both,
                (_, _, true) => &mut seen.lower,
                _ => &mut seen.higher,
            } += 1;
            let through = has_ramp(way);
            seen.door_ramps += usize::from(through);
            seen.other_ramps += usize::from(!through && (on_ramp(at) || on_ramp(facing(way).0)));
            seen.shut_by_ramp += usize::from(fits && by_size && !is_open);
            seen.open_by_ramp += usize::from(fits && !by_size && is_open);
            // Counted from the door's own tile, the bar would be in the way after the step up.
            let level = !on_ramp(at) && !on_ramp(facing(way).0);
            let hit = |d: &Face| up(d) < units.top && up(d) + units.tall > units.room;
            seen.from_higher += usize::from(fits && level && is_open && doors.iter().any(hit));
            seen.no_bar += usize::from(fits && is_open && units.tall > units.room && by_size);
            seen.too_wide += usize::from(!fits && !is_open);
            let line = map.route(&compiled, way).unwrap();
            let (mut over, mut beneath) = (false, false);
            for &door in &doors {
                let [low, high] = in_doorway(map, &line, door);
                over |= low + 1e-6 >= f64::from(map.dims.wall_height_mm);
                beneath |= high + f64::from(map.dims.body_height_mm) <= 1e-6;
            }
            seen.over += usize::from(is_open && over);
            seen.beneath += usize::from(is_open && !fits && beneath);
        }
    }

    let answers: Vec<_> = places.split(',').collect();
    assert_eq!(answers.len(), map.ways.len());
    for ((way, gone), answer) in map.ways.iter().zip(answers) {
        let line = map.route(&compiled, *way);
        let answer: Vec<_> = answer.split(':').collect();
        assert_eq!(answer.len(), gone.len());
        for (&gone, answer) in gone.iter().zip(answer) {
            let Some(line) = &line else {
                assert_eq!(answer, "-", "{map:?} {way:?}");
                continue;
            };
            let [low, high] = heights_at(line, gone as f64 / (2 * units.half) as f64);
            let lift = answer.split_once('^');
            assert_eq!(high - low > 1e-8, lift.is_some(), "{map:?} {way:?} {gone}");
            let (from, to) = lift.unwrap_or((answer, answer));
            near(low, from);
            near(high, to);
            seen.places += 1;
            seen.lifts += usize::from(lift.is_some());
        }
    }
    ways
}

#[test]
fn ways_through_doors_match_the_bend_model() {
    let (maps, known) = generate_maps();
    let mut seen = Seen::default();
    // First the hashes of the files that gave the answers.
    let mut lines = MODEL.lines().skip(7);
    let ways: Vec<_> = maps
        .iter()
        .map(|map| {
            let (query, answer) = lines.next().unwrap().split_once(" = ").unwrap();
            assert_eq!(query, map.query(), "{map:?}: maps.txt is out of date");
            check(map, answer, &mut seen)
        })
        .collect();
    assert_eq!(lines.next(), None);

    for &Known { index, way, open } in &known {
        for way in [way, facing(way)] {
            assert_eq!(ways[index][&way], open, "{:?} {way:?}", maps[index]);
        }
    }

    // Fixed seed, so these only fail if the generator stops reaching a kind of way.
    println!("{} maps, {} known ways, {seen:?}", maps.len(), known.len());
    assert!(maps.len() > 320 && known.len() > 230, "{seen:?}");
    assert!(seen.ramps > 2_300 && seen.raised > 2_000, "{seen:?}");
    assert!(seen.places > 6_000 && seen.lifts > 550, "{seen:?}");
    assert!(seen.clear > 8_500 && seen.open > 3_300 && seen.shut > 3_200);
    assert!(seen.lower > 1_800 && seen.higher > 1_900, "{seen:?}");
    assert!(seen.both > 1_800 && seen.level > 850, "{seen:?}");
    assert!(seen.door_ramps > 2_100 && seen.other_ramps > 2_700);
    assert!(seen.shut_by_ramp > 350 && seen.open_by_ramp > 280);
    assert!(seen.from_higher > 320 && seen.no_bar > 270, "{seen:?}");
    assert!(seen.over > 150 && seen.beneath > 25 && seen.too_wide > 800);
}

/// Writes the questions for the Bend model; its answers are maps.txt.
#[test]
#[ignore = "only for making maps.txt again"]
fn write_painted_doors_for_the_bend_model() {
    let path = concat!(env!("CARGO_TARGET_TMPDIR"), "/painted-doors.txt");
    let (maps, _) = generate_maps();
    let queries: Vec<_> = maps.iter().map(|map| map.query() + "\n").collect();
    std::fs::write(path, queries.concat()).unwrap();
    println!("{path}");
}
