//! What the game compiles against the owner-signed Bend models (#97).
//!
//! Each question is made here, from authored records only, and the signed model has
//! already answered it. How to make the answers again: verification/production-97/README.md.
//! Agreement on these inputs, not a proof.
#![cfg(not(target_family = "wasm"))]

#[path = "common/bend_scene.rs"]
mod bend_scene;
#[path = "../fixtures/explicit_perimeter.rs"]
mod explicit_perimeter;

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, FollowError, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};
use bend_scene::{contacts, label, list, Place, Query, Random, Scene, Solid};
use std::collections::{BTreeMap, BTreeSet};

/// The signed First Contact model's answers for `authored_maps`.
const MAPS: &str = include_str!("../verification/production-97/maps.txt");

/// The signed plan model's answers for `plans`.
const PLANS: &str = include_str!("../verification/production-97/plans.txt");

/// The outer walls that Auto Wall paints have the numbers above this one.
const OUTER: u64 = 1_000;

/// Authored records. Horizontal positions are exact in units of 1/(2S) mm, where S is the
/// layout's subdivisions, and heights in tenths of a millimeter.
#[derive(Clone, Debug)]
struct Map {
    dims: Dimensions,
    subdivisions: u16,
    /// Auto Wall. Maps with it have the walls that it paints: see `with_outer_walls`.
    exterior_walls: bool,
    floors: BTreeMap<u64, Cell>,
    /// By ID: the floor, its side and the kind.
    boundaries: BTreeMap<u64, (u64, Side, BoundaryKind)>,
    surfaces: BTreeMap<u64, Surface>,
    portals: Vec<(u64, u64)>,
}

/// What a map compiles to. Auto Wall is only a setting for the brush: the walls that it painted
/// count, and it never adds one here.
fn compile_either_way(map: &Dungeon) -> CompiledMap {
    let compiled = map.compile();
    let switch = Edit::SetExteriorWalls(!map.exterior_walls());
    let other = map.edited(&[switch]).unwrap();
    assert!(other.compile() == compiled, "Auto Wall changes {map:?}");
    compiled
}

fn step(side: Side) -> [i32; 2] {
    match side {
        Side::North => [0, -1],
        Side::East => [1, 0],
        Side::South => [0, 1],
        Side::West => [-1, 0],
    }
}

/// The line under a wall, by its ends, west to east or north to south.
fn line(cell: Cell, side: Side) -> [[i64; 2]; 2] {
    let (x, z) = (i64::from(cell.x), i64::from(cell.z));
    match side {
        Side::North => [[x, z], [x + 1, z]],
        Side::South => [[x, z + 1], [x + 1, z + 1]],
        Side::West => [[x, z], [x, z + 1]],
        Side::East => [[x + 1, z], [x + 1, z + 1]],
    }
}

type Wall = ([[i64; 2]; 2], i32);

impl Map {
    fn compile(&self) -> CompiledMap {
        let mut edits = vec![
            Edit::SetDimensions(self.dims),
            Edit::SetExteriorWalls(self.exterior_walls),
            Edit::Layout(LayoutEdit::SetSubdivisions(self.subdivisions)),
        ];
        edits.extend(
            self.floors
                .iter()
                .map(|(&id, &c)| Edit::Paint(NodeId(id), c)),
        );
        edits.extend(self.boundaries.iter().map(|(&id, &(floor, side, kind))| {
            let id = BoundaryId(id);
            Edit::SetBoundary(NodeId(floor), side, Boundary { id, kind })
        }));
        edits.extend(
            self.surfaces
                .iter()
                .map(|(&id, &s)| Edit::Layout(LayoutEdit::AddSurface(SurfaceId(id), s))),
        );
        edits.extend(self.portals.iter().zip(1..).map(|(&(from, to), id)| {
            Edit::AddTransition(Transition {
                id: TransitionId(id),
                from: NodeId(from),
                to: NodeId(to),
                kind: TransitionKind::Portal,
            })
        }));
        compile_either_way(&Dungeon::default().edited(&edits).unwrap())
    }

    /// With a wall on every side that has no floor within reach and nothing on it yet.
    fn with_outer_walls(mut self) -> Self {
        let taken = self.walls();
        let mut id = OUTER;
        for (&floor, &cell) in &self.floors {
            for side in Side::ALL {
                let place = (line(cell, side), cell.level.tenths());
                if self.next_to(cell, side).next().is_none() && !taken.contains_key(&place) {
                    id += 1;
                    let wall = (floor, side, BoundaryKind::Wall);
                    self.boundaries.insert(id, wall);
                }
            }
        }
        self
    }

    /// The same map with this many times as many subdivisions, where the game's positions
    /// are still fine enough.
    fn finer(&self, times: u16) -> Option<Self> {
        let subdivisions = self.subdivisions.checked_mul(times)?;
        let fine = |c: &Cell| holds_exactly(self.dims.cell_mm, subdivisions, [c.x, c.z]);
        self.floors.values().all(fine).then(|| {
            let mut map = self.clone();
            map.subdivisions = subdivisions;
            for surface in map.surfaces.values_mut() {
                for corner in [&mut surface.min, &mut surface.max] {
                    *corner = corner.map(|v| v * i64::from(times));
                }
            }
            map
        })
    }

    /// Millimeters in units.
    fn mm(&self, mm: i128) -> i128 {
        2 * mm * i128::from(self.subdivisions)
    }

    /// Half millimeters in units.
    fn half(&self, mm: u32) -> i128 {
        i128::from(mm) * i128::from(self.subdivisions)
    }

    /// A height, in tenths of a millimeter, `mm` above an Elevation.
    fn height(&self, level: Elevation, mm: u32) -> i128 {
        i128::from(level.tenths()) * i128::from(self.dims.elevation_mm) + 10 * i128::from(mm)
    }

    fn center(&self, cell: Cell) -> Place {
        let at = |c: i32| (2 * i128::from(c) + 1) * self.half(self.dims.cell_mm);
        [at(cell.x), self.height(cell.level, 0), at(cell.z)]
    }

    fn meters(&self, [x, y, z]: Place) -> [f64; 3] {
        let across = |v: i128| v as f64 / self.mm(1) as f64 / 1000.0;
        [across(x), y as f64 / 10_000.0, across(z)]
    }

    fn walls(&self) -> BTreeMap<Wall, u64> {
        self.boundaries
            .iter()
            .map(|(&id, &(floor, side, _))| {
                let cell = self.floors[&floor];
                ((line(cell, side), cell.level.tenths()), id)
            })
            .collect()
    }

    /// Floors next to `cell` on this side, close enough to step to: 0.7 Elevation.
    fn next_to(&self, cell: Cell, side: Side) -> impl Iterator<Item = (u64, Cell)> + '_ {
        let [dx, dz] = step(side).map(i64::from);
        self.floors
            .iter()
            .map(|(&id, &c)| (id, c))
            .filter(move |(_, c)| {
                i64::from(c.x) == i64::from(cell.x) + dx
                    && i64::from(c.z) == i64::from(cell.z) + dz
                    && c.level.tenths().abs_diff(cell.level.tenths()) <= 70
            })
    }

    /// The same without the ones behind a wall on either facing side.
    fn joined(&self, cell: Cell, side: Side) -> impl Iterator<Item = (u64, Cell)> + '_ {
        let walls = self.walls();
        let wall = move |cell: Cell, side| {
            let id = walls.get(&(line(cell, side), cell.level.tenths()));
            id.is_some_and(|id| self.boundaries[id].2 == BoundaryKind::Wall)
        };
        self.next_to(cell, side)
            .filter(move |&(_, next)| !wall(cell, side) && !wall(next, side.opposite()))
    }

    /// The highest floor that a door joins, on either side of it. Its own if it joins none.
    fn highest_joined(&self, door: Wall) -> i32 {
        let faces = self
            .floors
            .values()
            .flat_map(|&c| Side::ALL.map(|s| (c, s)));
        faces
            .filter(|&(cell, side)| (line(cell, side), cell.level.tenths()) == door)
            .flat_map(|(cell, side)| self.joined(cell, side))
            .fold(door.1, |highest, (_, next)| {
                highest.max(next.level.tenths())
            })
    }

    /// Independent ordinary-ceiling rule over authored records and this model's
    /// own line geometry. Only the two incident columns can qualify.
    fn capped_top(&self, place: Wall) -> i128 {
        let (ends, base) = place;
        let height = |ticks| self.height(Elevation::from_tenths(ticks).unwrap(), 0);
        let nominal = height(base) + 10 * i128::from(self.dims.wall_height_mm);
        let supporting: BTreeSet<_> = self
            .floors
            .values()
            .filter(|c| c.level.tenths() == base)
            .map(|c| (c.x, c.z))
            .collect();
        self.floors
            .values()
            .filter(|&&c| Side::ALL.into_iter().any(|side| line(c, side) == ends))
            .filter(|c| {
                let minimum = if supporting.contains(&(c.x, c.z)) {
                    base
                } else {
                    base + 70
                };
                c.level.tenths() > minimum
            })
            .map(|c| height(c.level.tenths()))
            .fold(nominal, i128::min)
    }

    /// A wall, or the parts of a door: both jambs and what is above the opening. That counts
    /// from the highest floor that the door joins. From the frame's top up, nothing is above.
    fn blocks(&self, place: Wall, door: bool) -> Vec<[Place; 2]> {
        let d = self.dims;
        let ([[x, z], [end_x, _]], level) = place;
        let level = Elevation::from_tenths(level).unwrap();
        let along = usize::from(x == end_x) * 2;
        let corner = [x, z].map(|c| self.mm(i128::from(c) * i128::from(d.cell_mm)));
        let (floor, top) = (self.height(level, 0), self.capped_top(place));
        let part = |from: i128, to: i128, bottom: i128| {
            let mut low = [corner[0], bottom, corner[1]];
            let mut high = [corner[0], top, corner[1]];
            low[along] += from;
            high[along] += to;
            low[2 - along] -= self.half(d.wall_thickness_mm);
            high[2 - along] += self.half(d.wall_thickness_mm);
            [low, high]
        };
        let cell = self.mm(d.cell_mm.into());
        if !door {
            return vec![part(0, cell, floor)];
        }
        let jamb = self.half(d.cell_mm - d.door_width_mm);
        let mut parts = vec![part(0, jamb, floor), part(cell - jamb, cell, floor)];
        let highest = Elevation::from_tenths(self.highest_joined(place)).unwrap();
        let bottom = self.height(highest, d.door_height_mm);
        if bottom < top {
            parts.push(part(jamb, cell - jamb, bottom));
        }
        parts
    }

    /// Everything a body can meet, in the order that decides ties: walls and doors by
    /// where they are, then floors, then other surfaces. The names are in the order of
    /// their tags.
    fn solids(&self) -> (Vec<Solid>, Vec<Obstruction>) {
        let (mut solids, mut names) = (Vec::new(), Vec::new());
        let mut add = |name, blocks: Vec<[Place; 2]>| {
            let tag = names.len();
            names.push(name);
            solids.extend(
                blocks
                    .into_iter()
                    .map(|[low, high]| Solid { tag, low, high }),
            );
        };
        let walls = self.walls();
        for (&place, id) in &walls {
            let (floor, side, kind) = self.boundaries[id];
            let name =
                Obstruction::AuthoredBoundary(self.floors[&floor].edge(side), BoundaryId(*id));
            if kind != BoundaryKind::Opening {
                add(name, self.blocks(place, kind == BoundaryKind::Door));
            }
        }
        for (&id, &cell) in &self.floors {
            let ([x, y, z], half) = (self.center(cell), self.half(self.dims.cell_mm));
            let slab = [[x - half, y, z - half], [x + half, y, z + half]];
            add(
                Obstruction::Surface(SurfaceRef::Floor(NodeId(id))),
                vec![slab],
            );
        }
        for (&id, s) in &self.surfaces {
            let at = |v: i64| 2 * i128::from(v) * i128::from(self.dims.cell_mm);
            let y = self.height(s.level, 0);
            let slab = [s.min, s.max].map(|[x, z]| [at(x), y, at(z)]);
            add(
                Obstruction::Surface(SurfaceRef::Custom(SurfaceId(id))),
                vec![slab],
            );
        }
        (solids, names)
    }

    /// Center to center. Up a step, the body rises as soon as it reaches the upper floor.
    /// Down is the same way back.
    fn route(&self, from: Cell, to: Cell) -> Vec<Place> {
        let [a, b] = [self.center(from), self.center(to)];
        if a[1] == b[1] {
            return vec![a, b];
        }
        let (low, high) = if a[1] < b[1] { (a, b) } else { (b, a) };
        let axis = if low[0] == high[0] { 2 } else { 0 };
        let mut foot = low;
        let reach = self.half(self.dims.cell_mm) - self.half(self.dims.body_width_mm);
        foot[axis] += (high[axis] - low[axis]).signum() * reach;
        let mut top = foot;
        top[1] = high[1];
        let mut route = vec![low, foot, top, high];
        if low != a {
            route.reverse();
        }
        route
    }

    /// Walks and doorways: neighbors within reach with no wall on either facing side.
    fn neighbors(&self) -> Vec<(u64, u64)> {
        let mut links = Vec::new();
        for (&from, &cell) in &self.floors {
            for side in Side::ALL {
                links.extend(self.joined(cell, side).map(|(to, _)| (from, to)));
            }
        }
        links.sort_unstable();
        links
    }

    /// Stand on every floor, then walk every link.
    fn scene(&self, solids: Vec<Solid>) -> Scene {
        let stand = self.floors.values().map(|&c| Query::Stand(self.center(c)));
        let walk = self
            .neighbors()
            .into_iter()
            .map(|(a, b)| Query::Route(self.route(self.floors[&a], self.floors[&b])));
        Scene {
            half_width: self.half(self.dims.body_width_mm),
            height: 10 * i128::from(self.dims.body_height_mm),
            solids,
            queries: stand.chain(walk).collect(),
        }
    }
}

/// Rises between floors in ticks, around the limit of 70, a default body and default walls.
const RISES: [i32; 16] = [0, 0, 0, 1, 3, 10, 30, 60, 69, 70, 71, 72, 73, 100, 120, 121];

/// Whether every position in a map at this corner is as fine in the game's doubles as in
/// the model. Where it isn't, the two can differ: `known_difference`.
fn holds_exactly(cell_mm: u32, subdivisions: u16, corner: [i32; 2]) -> bool {
    let [cell, s] = [i128::from(cell_mm), i128::from(subdivisions)];
    // A corner of a surface between two half millimeters must round to less than the
    // 1/(2S) mm between two positions.
    let mut corner = corner.into_iter();
    corner.all(|c| i128::from(c).abs() * cell * s < 1 << 50)
}

/// Whether the rounded size of a subdivision still adds up to whole Tile Spaces here. The
/// game used to rely on that, so `random_map` has no other numbers. It stays that way to
/// keep the pinned answers. `finer` makes the others.
fn adds_up(cell_mm: u32, subdivisions: u16, corner: [i32; 2]) -> bool {
    let [cell, s] = [i128::from(cell_mm), i128::from(subdivisions)];
    let step = f64::from(cell_mm) / f64::from(subdivisions);
    corner.into_iter().all(|c| {
        let mut edges = (0..5).map(|n| i128::from(c) + n - 1);
        edges.all(|n| (n * s) as f64 * step == (n * cell) as f64)
    })
}

fn random_map(r: &mut Random) -> Map {
    let cell = r.pick(&[2000, 2000, 2880, 1999, 401, 100_000]);
    let thickness = r.pick(&[200, 199, 1, cell / 2, cell * 2 / 3, cell]);
    let elevation_mm = r.pick(&[250, 250, 100, 251, 1000, 10]);
    // Bodies that just fit between two walls or under a roof, or just don't.
    let near = |r: &mut Random, mm: u32| (mm + r.pick(&[0, 1, 2])).saturating_sub(1);
    let gap = near(r, cell - thickness);
    let body_width_mm = r
        .pick(&[500, 1, cell / 3, cell - 1, gap, gap])
        .clamp(1, cell - 1);
    let rise = r.pick(&RISES) as u32 * elevation_mm / 10;
    let roof = near(r, rise);
    let body_height_mm = r.pick(&[1800, 1800, roof, roof]).clamp(1, 100_000);
    let wall_height_mm = r.pick(&[3000, body_height_mm, rise]).clamp(2, 100_000);
    let door = [near(r, body_width_mm), near(r, body_height_mm)];
    let dims = Dimensions {
        cell_mm: cell,
        wall_height_mm,
        wall_thickness_mm: thickness,
        elevation_mm,
        door_width_mm: r.pick(&[1200, door[0], door[0]]).clamp(1, cell - 1),
        door_height_mm: r
            .pick(&[2200, door[1], door[1]])
            .clamp(1, wall_height_mm - 1),
        step_mm: r.pick(&[250, 1, 1750]),
        eye_mm: body_height_mm.min(1650),
        body_height_mm,
        body_width_mm,
    };
    let corner = [0; 2].map(|_| r.pick(&[0, 0, -7, 1000, i32::MIN, i32::MAX - 2]));
    let bottom = r.pick(&[
        0,
        0,
        -43,
        Elevation::MIN_TENTHS,
        Elevation::MAX_TENTHS - 300,
    ]);
    let fine: Vec<_> = [2, 4, 6, 10, 22, 30, 38, 66, 132, 480, 65_534]
        .into_iter()
        .filter(|&s| holds_exactly(cell, s, corner) && adds_up(cell, s, corner))
        .collect();
    let subdivisions = r.pick(&fine);

    let mut floors = BTreeMap::new();
    let mut ids = [3, 40, 7, 1000, 1, 33, 12].into_iter();
    for i in 0..2 + r.below(6) {
        let [x, z] = match i {
            0 => [0, 0],
            1 => [1, 0],
            _ => [r.below(3) as i32, r.below(2) as i32],
        };
        let cell = Cell {
            x: corner[0] + x,
            z: corner[1] + z,
            level: Elevation::from_tenths(bottom + r.pick(&RISES) + r.pick(&[0, 0, 70])).unwrap(),
        };
        if floors.values().all(|&c| c != cell) {
            floors.insert(ids.next().unwrap(), cell);
        }
    }
    let mut boundaries = BTreeMap::new();
    let mut taken = BTreeSet::new();
    for (&id, &cell) in &floors {
        for side in Side::ALL {
            if r.below(3) == 0 && taken.insert((line(cell, side), cell.level)) {
                let kind = r.pick(&[
                    BoundaryKind::Wall,
                    BoundaryKind::Door,
                    BoundaryKind::Opening,
                ]);
                boundaries.insert(1 + taken.len() as u64 * 29 % 97, (id, side, kind));
            }
        }
    }
    let mut surfaces = BTreeMap::new();
    for id in 0..r.below(4) {
        let s = i64::from(subdivisions);
        // A body's or a wall's side, in half millimeters from the edge of a Tile Space.
        let [cell, width, thickness] = [cell, body_width_mm, thickness].map(i64::from);
        let marks = [
            thickness,
            2 * cell - thickness,
            cell - width,
            cell + width,
            cell,
            0,
        ];
        let mut corners = [0; 2].map(|_| [0; 2]);
        for axis in 0..2 {
            let near = r.pick(&marks) * s / (2 * cell) + r.below(3) as i64 - 1;
            let from = r.below(2) as i64 * s + near;
            let any = 1 + r.below(2 * s as u64) as i64;
            let length = r.pick(&[1, s / 2, s, any]);
            let start = i64::from(corner[axis]) * s;
            corners[0][axis] = (start + from).max(i64::from(i32::MIN) * s);
            corners[1][axis] = (corners[0][axis] + length).min((i64::from(i32::MAX) + 1) * s);
        }
        let over = r.pick(&RISES) + r.pick(&RISES);
        surfaces.insert(
            90 - 7 * id,
            Surface {
                min: corners[0],
                max: corners[1],
                level: Elevation::from_tenths(bottom + over).unwrap(),
            },
        );
    }
    let all: Vec<_> = floors.keys().copied().collect();
    let portals = (0..r.below(3))
        .map(|_| (r.pick(&all), r.pick(&all)))
        .collect();
    let map = Map {
        dims,
        subdivisions,
        exterior_walls: r.below(3) == 0,
        portals,
        floors,
        boundaries,
        surfaces,
    };
    match map.exterior_walls {
        true => map.with_outer_walls(),
        false => map,
    }
}

/// Two floors and nothing else.
fn pair(dims: Dimensions, subdivisions: u16, [a, b]: [Cell; 2]) -> Map {
    Map {
        dims,
        subdivisions,
        exterior_walls: false,
        floors: [(1, a), (2, b)].into(),
        boundaries: BTreeMap::new(),
        surfaces: BTreeMap::new(),
        portals: Vec::new(),
    }
}

/// The 420 maps of docs/reviews/evidence/2026-12-14-i95-contact/kernel/first.rs. In 56 of
/// them a body meets a lower wall and a roof at the same place, and the wall comes first.
/// On 2026-12-14 the game named the roof in 8 of those.
fn wall_and_roof_maps() -> Vec<Map> {
    let mut maps = Vec::new();
    for s in [6, 66, 132, 65_532_u16] {
        for d in if s == 6 { 0..=0 } else { -1..=1 } {
            for wall_thickness_mm in [1919, 1920, 1921] {
                for x in [0, -2, 2, -1, 1, i32::MIN, i32::MAX - 1] {
                    for turned in [false, true] {
                        let at = |x, level| match turned {
                            true => Cell::new(0, x, level),
                            false => Cell::new(x, 0, level),
                        };
                        let dims = Dimensions {
                            cell_mm: 2880,
                            wall_thickness_mm,
                            ..Dimensions::default()
                        };
                        let mut map = pair(dims, s, [at(x, 4), at(x + 1, 4)]);
                        map.floors.insert(3, at(x, 0));
                        let side = if turned { Side::South } else { Side::East };
                        map.boundaries.insert(1, (3, side, BoundaryKind::Wall));
                        let (s, x) = (i64::from(s), i64::from(x));
                        let turn = |[a, b]: [i64; 2]| if turned { [b, a] } else { [a, b] };
                        let roof = Surface {
                            min: turn([x * s + 2 * s / 3 + d, 0]),
                            max: turn([(x + 1) * s, s]),
                            level: Elevation::from_level(5),
                        };
                        map.surfaces.insert(1, roof);
                        maps.push(map);
                    }
                }
            }
        }
    }
    maps
}

/// The 23 maps of kernel/observations.rs in the same folder: a roof over the place where a
/// body arrives (#99), and two roofs over a step (#34).
fn arrival_and_step_maps() -> Vec<Map> {
    let mut maps = Vec::new();
    for (s, m, body_width_mm, x) in [
        (66, 43, 960, 0),
        (66, 44, 960, 0),
        (66, 45, 960, 0),
        (66, 44, 959, 0),
        (66, 44, 961, 0),
        (6, 4, 960, 0),
        (66, 44, 960, 2),
    ] {
        let dims = Dimensions {
            cell_mm: 2880,
            body_width_mm,
            ..Dimensions::default()
        };
        let mut map = pair(dims, s, [Cell::new(x - 1, 0, 0), Cell::new(x, 0, 0)]);
        let (s, x) = (i64::from(s), i64::from(x));
        let roof = Surface {
            min: [x * s + m, 0],
            max: [(x + 1) * s, s],
            level: Elevation::from_level(1),
        };
        map.surfaces.insert(1, roof);
        maps.push(map);
    }
    for (x, z, level) in [(0, 0, 0), (-9, 7, -6)] {
        for side in Side::ALL {
            for ids in [[1, 2], [2, 1]] {
                let [dx, dz] = step(side);
                let floors = [Cell::new(x, z, level), Cell::new(x + dx, z + dz, level + 1)];
                let mut map = pair(Dimensions::default(), 4, floors);
                for (id, [near, far]) in ids.into_iter().zip([[3, 4], [6, 8]]) {
                    let span = |cell: i32, step| {
                        let base = 4 * i64::from(cell);
                        match step {
                            1 => [base + near, base + far],
                            -1 => [base + 4 - far, base + 4 - near],
                            _ => [base, base + 4],
                        }
                    };
                    let ([x0, x1], [z0, z1]) = (span(x, dx), span(z, dz));
                    let roof = Surface {
                        min: [x0, z0],
                        max: [x1, z1],
                        level: Elevation::from_level(level + 8),
                    };
                    map.surfaces.insert(id, roof);
                }
                maps.push(map);
            }
        }
    }
    maps
}

/// A step up beside a low wall that starts just where the upper floor does. The body
/// touches the wall's end, rises past it and walks over it.
fn step_beside_a_wall(subdivisions: u16) -> Map {
    let dims = Dimensions {
        wall_height_mm: 1000,
        wall_thickness_mm: 1600,
        door_height_mm: 900,
        ..Dimensions::default()
    };
    let mut map = pair(dims, subdivisions, [Cell::new(0, 0, 0), Cell::new(1, 0, 4)]);
    map.floors.insert(3, Cell::new(1, 0, 0));
    map.boundaries
        .insert(1, (3, Side::North, BoundaryKind::Wall));
    map
}

/// A map where the game's rounded positions give another answer than the model: a roof that
/// reaches 3/65,534 mm into the body, 402,653 km from the middle of the map.
fn known_difference() -> Map {
    let dims = Dimensions {
        cell_mm: 3000,
        body_width_mm: 309,
        ..Dimensions::default()
    };
    let x = 134_217_727;
    let mut map = pair(dims, 65_534, [Cell::new(x, 0, 0), Cell::new(x + 1, 0, 0)]);
    let start = i64::from(x) * 65_534;
    let surface = Surface {
        min: [start + 36_142, 0],
        max: [start + 65_534, 65_534],
        level: Elevation::from_level(1),
    };
    map.surfaces.insert(1, surface);
    map
}

/// The two maps of the signed wall-grazing laws (WG-W500 and WG-W600): the body just fits
/// beside a thick wall, or reaches it 250 mm along the way.
fn wall_grazing_maps() -> [Map; 2] {
    [500, 600].map(|wall_thickness_mm| {
        let dims = Dimensions {
            wall_thickness_mm,
            body_width_mm: 1500,
            ..Dimensions::default()
        };
        let mut map = pair(dims, 2, [Cell::new(0, 0, 0), Cell::new(1, 0, 0)]);
        map.boundaries
            .insert(83, (2, Side::South, BoundaryKind::Wall));
        map
    })
}

/// Four strips, each half a millimeter wide or deep, around a standing body that touches
/// all of them. Only the one in the way stops a walk.
fn thin_surfaces_map() -> Map {
    let floors = [Cell::new(0, 0, 0), Cell::new(1, 0, 0)];
    let mut map = pair(Dimensions::default(), 4_000, floors);
    // In half millimeters, the body stands from 1,500 to 2,500 along both axes.
    let strips = [
        ([1_499, 1_500], [1_500, 2_500]),
        ([2_500, 1_500], [2_501, 2_500]),
        ([1_500, 1_499], [2_500, 1_500]),
        ([1_500, 2_500], [2_500, 2_501]),
    ];
    for (id, (min, max)) in (1..).zip(strips) {
        let level = Elevation::from_level(1);
        map.surfaces.insert(id, Surface { min, max, level });
    }
    map
}

fn authored_maps() -> Vec<Map> {
    let mut maps = wall_and_roof_maps();
    assert_eq!(maps.len(), 420);
    maps.extend(arrival_and_step_maps());
    assert_eq!(maps.len(), 443);
    maps.push(step_beside_a_wall(4));
    maps.extend(wall_grazing_maps());
    maps.push(thin_surfaces_map());
    let mut random = Random(95);
    maps.extend((0..1_554).map(|_| random_map(&mut random)));
    // 30 steps of 66.66666666666667 mm come to 2000.0000000000002. When the game placed the
    // edge of the upper floor there, the body rose too late and the wall stopped it.
    maps.push(step_beside_a_wall(30));
    maps
}

type Seen = BTreeMap<(&'static str, &'static str), usize>;

/// Compares what a map compiled to with the model's answers to its scene.
fn check_map(map: &Map, compiled: &CompiledMap, answers: &str, seen: &mut Seen) {
    let (solids, names) = map.solids();
    let contacts = contacts(&map.scene(solids), answers);
    let first: Vec<_> = contacts.iter().map(|c| c.map(|c| names[c.tag])).collect();
    let (standing, walks) = first.split_at(map.floors.len());

    let floors = map.floors.keys().map(|&id| NodeId(id));
    let standing: BTreeMap<_, _> = floors.zip(standing.iter().copied()).collect();
    for (id, blocked) in &standing {
        let obstructed = compiled.obstructed_floors().get(id);
        assert_eq!(obstructed, blocked.as_ref(), "{id:?} in {map:?}");
    }
    let sides = compiled.boundaries().iter().map(|b| b.boundary.id.0);
    let sides: BTreeSet<_> = sides.collect();
    assert!(
        sides.iter().eq(map.boundaries.keys()),
        "{sides:?} in {map:?}"
    );
    assert_eq!(compiled.boundaries().len(), sides.len(), "{map:?}");

    let neighbors = map.neighbors();
    let on_foot = compiled.links().values().filter(|l| match l.travel {
        Travel::Walk | Travel::Door(_) => true,
        Travel::Transition(_) => false,
    });
    assert!(
        on_foot
            .map(|l| (l.from.0, l.to.0))
            .eq(neighbors.iter().copied()),
        "{map:?}"
    );
    for (&(a, b), &blocked) in neighbors.iter().zip(walks) {
        let what = format!("{a} to {b} in {map:?}");
        let (from, to) = (NodeId(a), NodeId(b));
        let link = LinkId::Neighbor(from, to);
        let verdict = blocked.map_or(Traversal::Walk, Traversal::Blocked);
        assert_eq!(compiled.traversal(link), Some(&verdict), "{what}");
        let route = map.route(map.floors[&a], map.floors[&b]);
        let route: Vec<_> = route.into_iter().map(|p| map.meters(p)).collect();
        assert_eq!(compiled.walk_route(link).unwrap().points(), route, "{what}");
        // One Preview step there, from wherever a body can stand.
        let moved = compiled.try_preview_at(from).map(|mut player| {
            let result = player.try_follow(link, |_| true);
            (result, player.current())
        });
        let expected = match (standing[&from], blocked) {
            (Some(name), _) => Err(FollowError::Blocked(name)),
            (None, Some(name)) => Ok((Err(FollowError::Blocked(name)), from)),
            (None, None) => Ok((Ok(()), to)),
        };
        assert_eq!(moved, expected, "{what}");
    }
    for (&(from, to), id) in map.portals.iter().zip(1..) {
        let blocked = standing[&NodeId(from)].or(standing[&NodeId(to)]);
        let verdict = blocked.map_or(Traversal::Portal, Traversal::Blocked);
        let link = LinkId::Transition(TransitionId(id));
        assert_eq!(compiled.traversal(link), Some(&verdict), "{map:?}");
    }

    let standing = standing.values().map(|c| ("standing", c));
    for (what, contact) in standing.chain(walks.iter().map(|c| ("walk", c))) {
        let cause = match contact {
            None => "clear",
            Some(Obstruction::AuthoredBoundary(_, id)) if id.0 > OUTER => "exterior wall",
            Some(Obstruction::AuthoredBoundary(..)) => "wall or door",
            Some(Obstruction::Surface(SurfaceRef::Floor(_))) => "floor",
            Some(Obstruction::Surface(SurfaceRef::Custom(_))) => "other surface",
        };
        *seen.entry((what, cause)).or_default() += 1;
    }
    let later = contacts.iter().flatten().filter(|c| c.leg > 0);
    *seen.entry(("walk", "on a later leg")).or_default() += later.count();
}

#[test]
fn authored_maps_match_the_first_contact_model() {
    let mut answers = MAPS.lines();
    let mut seen = Seen::new();
    for map in authored_maps() {
        check_map(&map, &map.compile(), answers.next().unwrap(), &mut seen);
    }
    // The last line is for the known difference.
    assert_eq!(answers.count(), 1);
    println!("{seen:?}");
    for what in ["standing", "walk"] {
        assert!(seen[&(what, "exterior wall")] > 0, "{what}");
    }
}

/// Finer subdivisions change only the unit of a question, so the model's answers to the
/// same maps still hold, but for distances, which `check_map` doesn't read. With 15 or 19
/// times as many, a double often can't hold the size of one.
#[test]
fn finer_subdivisions_change_no_answer() {
    let mut seen = Seen::new();
    let mut compared = BTreeMap::new();
    for (map, answers) in authored_maps().iter().zip(MAPS.lines()) {
        for times in [15, 19] {
            if let Some(finer) = map.finer(times) {
                check_map(map, &finer.compile(), answers, &mut seen);
                *compared.entry(times).or_default() += 1;
            }
        }
    }
    // `finer` leaves some maps out. This notices when it leaves out others too.
    assert_eq!(compared, BTreeMap::from([(15, 1_273), (19, 1_258)]));
    println!("{seen:?}");
}

#[test]
#[ignore = "fails: see Known difference in verification/production-97/README.md"]
fn known_difference_under_a_faraway_roof() {
    let map = known_difference();
    let answers = MAPS.lines().last().unwrap();
    check_map(&map, &map.compile(), answers, &mut Seen::new());
}

/// What the plan law covers: floors, walls and doors, and Portals. IDs ascend, so the
/// model's order is the game's.
#[derive(Clone, Debug, Default)]
struct Plan {
    floors: Vec<(u64, Cell)>,
    /// The model numbers them from 1, in this order.
    boundaries: Vec<(u64, Side, BoundaryKind)>,
    portals: Vec<(u64, u64)>,
    /// Settings that must not matter, and the outer walls that come with the second one. Those
    /// join nothing, so the model isn't asked about them.
    dims: Dimensions,
    exterior_walls: bool,
    smooth: Vec<u64>,
}

/// The IDs that the game gets for the model's numbers.
fn boundary_id(number: u64) -> BoundaryId {
    BoundaryId(1_000 - 7 * number)
}

fn boundary_number(id: BoundaryId) -> u64 {
    (1_000 - id.0) / 7
}

fn portal_id(number: u64) -> TransitionId {
    TransitionId(5 * number - 2)
}

impl Plan {
    /// As verification/connection_parity.bend reads it. Levels are ticks, so the default
    /// reach of 0.7 Elevation is 70.
    fn text(&self) -> String {
        let floors = self
            .floors
            .iter()
            .map(|(id, c)| format!("{id}:{}:{}:{}", c.x, c.z, c.level.tenths()));
        let boundaries = self.boundaries.iter().map(|(floor, side, kind)| {
            let side = match side {
                Side::North => "N",
                Side::East => "E",
                Side::South => "S",
                Side::West => "W",
            };
            let kind = match kind {
                BoundaryKind::Wall => "wall",
                BoundaryKind::Door => "door",
                BoundaryKind::Opening => "open",
            };
            format!("{floor}:{side}:{kind}")
        });
        let portals = self.portals.iter().map(|(from, to)| format!("{from}:{to}"));
        format!("70 {} {} {}", list(floors), list(boundaries), list(portals))
    }

    fn map(&self) -> Result<Dungeon, EditError> {
        let mut edits = vec![
            Edit::SetDimensions(self.dims),
            Edit::SetExteriorWalls(self.exterior_walls),
        ];
        edits.extend(
            self.floors
                .iter()
                .map(|&(id, cell)| Edit::Paint(NodeId(id), cell)),
        );
        edits.extend(
            (1..)
                .zip(&self.boundaries)
                .map(|(n, &(floor, side, kind))| {
                    let id = boundary_id(n);
                    Edit::SetBoundary(NodeId(floor), side, Boundary { id, kind })
                }),
        );
        edits.extend((1..).zip(&self.portals).map(|(n, &(from, to))| {
            Edit::AddTransition(Transition {
                id: portal_id(n),
                from: NodeId(from),
                to: NodeId(to),
                kind: TransitionKind::Portal,
            })
        }));
        edits.extend(
            self.smooth
                .iter()
                .map(|&id| Edit::SetSmoothUphill(NodeId(id), true)),
        );
        let map = Dungeon::default().edited(&edits)?;
        Ok(match self.exterior_walls {
            true => explicit_perimeter::with_perimeter(&map, 70),
            false => map,
        })
    }

    /// The game's links in its own order, as the model writes them.
    fn links(&self) -> String {
        let map = match self.map() {
            Ok(map) => compile_either_way(&map),
            // The four ways in which a plan is invalid.
            Err(
                EditError::DuplicateNode(_)
                | EditError::Occupied(_)
                | EditError::MissingNode(_)
                | EditError::EdgeOccupied(_),
            ) => return "invalid".into(),
            Err(error) => panic!("{error:?} for {self:?}"),
        };
        let mut portals = 0;
        list(map.links().iter().map(|(&id, link)| {
            let (from, to) = (link.from, link.to);
            let (key, how) = match link.travel {
                Travel::Walk => (LinkId::Neighbor(from, to), "walk".into()),
                Travel::Door(door) => {
                    let number = boundary_number(door);
                    (LinkId::Neighbor(from, to), format!("door:{number}"))
                }
                Travel::Transition(TransitionKind::Portal) => {
                    portals += 1;
                    (LinkId::Transition(portal_id(portals)), "portal".into())
                }
            };
            assert_eq!(id, key, "{self:?}");
            format!("{}>{}:{how}", from.0, to.0)
        }))
    }
}

/// The two floors and five walls of the signed reciprocity law (OR-RC1).
fn reciprocity_plans(r: &mut Random) -> Vec<Plan> {
    let mut plans = Vec::new();
    for rise in [
        1, 2, 10, 35, 60, 69, 70, 71, 72, 80, 140, 700, 3_000, 655_350,
    ] {
        for wall in [None, Some((1, Side::North)), Some((2, Side::South))]
            .into_iter()
            .chain([Some((1, Side::South)), Some((2, Side::North))])
        {
            let room = (Elevation::MAX_TENTHS - Elevation::MIN_TENTHS - rise) as u64;
            let low = Elevation::MIN_TENTHS + r.below(room + 1) as i32;
            let at = |z, level| Cell {
                x: 0,
                z,
                level: Elevation::from_tenths(level).unwrap(),
            };
            plans.push(Plan {
                floors: vec![(1, at(1, low)), (2, at(0, low + rise))],
                boundaries: wall
                    .map(|(floor, side)| (floor, side, BoundaryKind::Wall))
                    .into_iter()
                    .collect(),
                dims: any_heights(r),
                ..Plan::default()
            });
        }
    }
    plans
}

/// Every way that a wall, a door, an opening or nothing can stand on the two sides between
/// two floors, in every direction, up, down and level.
fn facing_plans(r: &mut Random) -> Vec<Plan> {
    let faces = [
        None,
        Some(BoundaryKind::Wall),
        Some(BoundaryKind::Door),
        Some(BoundaryKind::Opening),
    ];
    let mut plans = Vec::new();
    for side in Side::ALL {
        for rise in [-71, -70, -1, 0, 1, 70, 71] {
            for (near, far) in faces.iter().flat_map(|&a| faces.map(|b| (a, b))) {
                let [dx, dz] = step(side);
                let at = |x, z, level| Cell {
                    x,
                    z,
                    level: Elevation::from_tenths(level).unwrap(),
                };
                let near = near.map(|kind| (4, side, kind));
                let far = far.map(|kind| (9, side.opposite(), kind));
                plans.push(Plan {
                    floors: vec![(4, at(3, -2, 5)), (9, at(3 + dx, dz - 2, 5 + rise))],
                    // Between level floors both sides are one edge, so two are invalid.
                    boundaries: far.into_iter().chain(near).collect(),
                    dims: any_heights(r),
                    ..Plan::default()
                });
            }
        }
    }
    plans
}

/// Neither the size of a level nor the stored step size moves the limit of 70 ticks.
fn any_heights(r: &mut Random) -> Dimensions {
    let [elevation, step_mm] = [0; 2].map(|_| 1 + r.below(100_000) as u32);
    Dimensions {
        elevation_mm: r.pick(&[250, elevation, elevation]),
        step_mm,
        ..Dimensions::default()
    }
}

fn random_plan(r: &mut Random) -> Plan {
    // Both ends of the grid and of the Elevation range, where the search stops early.
    let [x, z] = [0; 2].map(|_| r.pick(&[0, -1, 12, i32::MIN, i32::MAX - 2]));
    let level = r.pick(&[0, -100, Elevation::MIN_TENTHS, Elevation::MAX_TENTHS - 212]);
    let mut plan = Plan {
        dims: any_heights(r),
        exterior_walls: r.below(2) == 0,
        ..Plan::default()
    };
    let mut id = 0;
    for _ in 0..r.below(8) {
        id += 1 + r.pick(&[0, 0, 1, 6, 1 << 40]);
        let any = r.below(213) as i32;
        let rise = r.pick(&[0, 1, 69, 70, 71, 139, 140, 141, 142, 212, any]);
        let cell = Cell {
            x: x + r.below(3) as i32,
            z: z + r.below(2) as i32,
            level: Elevation::from_tenths(level + rise).unwrap(),
        };
        if plan.floors.iter().all(|&(_, c)| c != cell) {
            plan.floors.push((id, cell));
        }
    }
    if plan.floors.is_empty() {
        return plan;
    }
    let mut taken = BTreeSet::new();
    let kinds = [
        BoundaryKind::Wall,
        BoundaryKind::Door,
        BoundaryKind::Opening,
    ];
    for &(id, cell) in &plan.floors {
        for side in Side::ALL {
            if r.below(3) == 0 && taken.insert((line(cell, side), cell.level)) {
                let to = r.below(plan.boundaries.len() as u64 + 1) as usize;
                let kind = r.pick(&[kinds[0], kinds[1], kinds[1], kinds[2]]);
                plan.boundaries.insert(to, (id, side, kind));
            }
        }
    }
    let floor = |r: &mut Random| r.pick(&plan.floors);
    plan.portals = (0..r.below(4)).map(|_| (floor(r).0, floor(r).0)).collect();
    if r.below(3) == 0 {
        plan.portals.extend(plan.portals.first().copied());
    }
    plan.smooth = plan
        .floors
        .iter()
        .map(|f| f.0)
        .filter(|_| r.below(4) == 0)
        .collect();
    // One plan in twelve breaks one of the rules for a valid one.
    let (some, unused) = (floor(r), id + 1);
    match r.below(72) {
        0 => plan.floors.push((
            some.0,
            Cell {
                x: x + 1,
                z: z + 1,
                ..some.1
            },
        )),
        1 => plan.floors.push((unused, some.1)),
        2 => plan.boundaries.push((unused, Side::East, r.pick(&kinds))),
        3 => {
            if let Some(&(id, side, _)) = plan.boundaries.first() {
                plan.boundaries.push((id, side, r.pick(&kinds)));
            }
        }
        4 => plan.portals.push((some.0, unused)),
        5 => plan.portals.push((unused, some.0)),
        _ => {}
    }
    plan
}

fn plans() -> Vec<Plan> {
    let mut random = Random(55);
    let mut plans = reciprocity_plans(&mut random);
    plans.extend(facing_plans(&mut random));
    plans.extend((0..1_482).map(|_| random_plan(&mut random)));
    plans
}

/// The editor's own `compile`, with its 0.7 limit and heights in ticks. The older
/// comparison in connection_cases.rs has whole levels and picks the limit itself.
#[test]
fn compiled_links_match_the_plan_model() {
    let mut answers = PLANS.lines();
    let mut seen = BTreeMap::new();
    for plan in plans() {
        let (name, links) = answers.next().unwrap().split_once(' ').unwrap();
        assert_eq!(name, label(&plan.text()), "plans.txt is out of date");
        assert_eq!(plan.links(), links, "{plan:?}");
        for link in links.split(',') {
            let how = link.split(':').nth(1).unwrap_or(link);
            *seen.entry(how).or_insert(0) += 1;
        }
    }
    assert_eq!(answers.next(), None);
    println!("{seen:?}");
}

#[test]
#[ignore = "only for making the answers again"]
fn write_questions_for_the_bend_models() {
    let write = |name, lines: Vec<String>| {
        let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::write(path, lines.concat()).unwrap();
    };
    let maps = authored_maps().into_iter().chain([known_difference()]);
    let maps = maps.map(|map| {
        let question = map.scene(map.solids().0).text();
        format!("{} {question}\n", label(&question))
    });
    write("maps.txt", maps.collect());
    let plans = plans().into_iter().map(|plan| {
        let question = plan.text();
        format!("M {} {question}\n", label(&question))
    });
    write("plans.txt", plans.collect());
}
