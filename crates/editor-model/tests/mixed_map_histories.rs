//! #161: generated histories that mix every kind of map edit on several maps.
//!
//! [`Editor`] keeps a [`Session`] beside a reference that restates the editing rules of
//! docs/UI.md and docs/DATA-MODEL.md and never calls the kernel. After every step it compares
//! every map, not only the open one: all authored records with their IDs, the revision, Undo
//! and Redo, the IDs that may not come back, and whether the project counts as saved. Where a
//! signed Bend model covers the edits, src/bend_histories.rs asks the model itself. The module
//! `map_work` asks the model of MH1 which map an edit changes, and what Undo and Redo keep, and
//! `given_numbers` that of ID1 which number each floor, side and portal has.
#![cfg(not(target_family = "wasm"))]

#[path = "../../../tests/common/mod.rs"]
mod common;
#[cfg(target_os = "linux")]
mod given_numbers;
#[cfg(target_os = "linux")]
mod map_work;

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, Finish, NodeId, Transition,
    TransitionId, TransitionKind,
};
use bdrpg::layout::{Anchor, AnchorId, LayoutEdit, LayoutRecords, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::project::{MapEditError, MapId, Project};
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use common::TestDir;
use editor_model::{
    BrushShape, CellRect, Dependents, FillError, FillMode, Filter, Levels, PasteError, Removal,
    RemoveError, Selection, Session, SideState, Tool,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};

/// Edits stay in this square, so they often meet.
const SPAN: i32 = 5;
/// Hundredths of the toolbar's Elevation. A brush at one of the first four can move a floor
/// that is at most [`REACH`] away. 0 to 70 is just near enough, 5 to 76 just too far. Floors
/// in neighboring cells share a painted finish over the same distance.
const LEVELS: [i32; 6] = [0, 5, 70, 76, READ_ONLY, READ_ONLY + 5];
const REACH: i32 = 70;
/// Above the highest elevation that brushes edit, 120.
const READ_ONLY: i32 = 125;
const UNDO_LIMIT: usize = 50;

/// SplitMix64, so a history depends only on its seed.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }

    fn cell(&mut self) -> (i32, i32) {
        let mut along = || self.below(SPAN as usize) as i32;
        (along(), along())
    }

    fn level(&mut self) -> i32 {
        if self.one_in(20) {
            READ_ONLY
        } else {
            self.pick(&LEVELS[..4])
        }
    }

    /// Mostly small enough to leave something around it.
    fn area(&mut self, min: (i32, i32)) -> Area {
        let reach = self.pick(&[1, 2, 2, 3, 3, SPAN]) as usize;
        let mut end = |from: i32| (from + self.below(reach) as i32).min(SPAN - 1);
        let max = (end(min.0), end(min.1));
        Area { min, max }
    }
}

#[derive(Clone, Copy, Debug)]
struct Area {
    min: (i32, i32),
    max: (i32, i32),
}

const EVERYWHERE: Area = Area {
    min: (0, 0),
    max: (SPAN - 1, SPAN - 1),
};

impl Area {
    /// Row by row, from the north-west.
    fn cells(self) -> impl Iterator<Item = (i32, i32)> {
        let xs = self.min.0..=self.max.0;
        (self.min.1..=self.max.1).flat_map(move |z| xs.clone().map(move |x| (x, z)))
    }

    fn holds(self, (x, z, _): Place) -> bool {
        let along = self.min.0..=self.max.0;
        along.contains(&x) && (self.min.1..=self.max.1).contains(&z)
    }
}

/// x, z and elevation.
type Place = (i32, i32, i32);

fn editable(level: i32) -> bool {
    level.abs() <= 120
}

fn elevation(level: i32) -> Elevation {
    Elevation::from_tenths(level).unwrap()
}

/// A painted side by where it is: the west side of `(x, z)`, or its north side.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Line {
    x: i32,
    z: i32,
    level: i32,
    west: bool,
}

impl Line {
    fn beside((x, z, level): Place, side: Side) -> Self {
        let (x, z, west) = match side {
            Side::North => (x, z, false),
            Side::West => (x, z, true),
            Side::South => (x, z + 1, false),
            Side::East => (x + 1, z, true),
        };
        Self { x, z, level, west }
    }

    /// The two places that it separates.
    fn places(self) -> [Place; 2] {
        let Self { x, z, level, west } = self;
        let across = if west { (x - 1, z) } else { (x, z - 1) };
        [(x, z, level), (across.0, across.1, level)]
    }

    /// Its ends, from the west or the north.
    fn ends(self) -> [(i32, i32); 2] {
        let Self { x, z, west, .. } = self;
        [(x, z), if west { (x, z + 1) } else { (x + 1, z) }]
    }

    fn read(edge: Edge) -> Self {
        let ends = edge.endpoints().map(|[x, z]| (x as i32, z as i32));
        Self::between(ends, edge.level().tenths())
    }

    fn between([a, b]: [(i32, i32); 2], level: i32) -> Self {
        let (x, z) = a.min(b);
        let west = a.0 == b.0;
        Self { x, z, level, west }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Wall,
    Door,
    Opening,
}

impl Kind {
    fn read(kind: BoundaryKind) -> Self {
        match kind {
            BoundaryKind::Wall => Self::Wall,
            BoundaryKind::Door => Self::Door,
            BoundaryKind::Opening => Self::Opening,
        }
    }
}

/// A new record, until the reference has seen which ID the editor gave it.
const NEW: u64 = 0;

/// Two floors, the lower place first.
type Pair = (Place, Place);

fn pair(a: Place, b: Place) -> Pair {
    (a.min(b), a.max(b))
}

/// Everything authored on one map.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Authored {
    /// ID, and the ramp request that older files have. No brush sets it.
    floors: BTreeMap<Place, (u64, bool)>,
    /// Step or Ramp, painted between two floors in neighboring cells.
    finishes: BTreeMap<Pair, Finish>,
    sides: BTreeMap<Line, (u64, Kind)>,
    /// From one floor to another, by their IDs.
    portals: BTreeMap<u64, (u64, u64)>,
    start: Option<(u64, Side)>,
    /// Custom surfaces and anchors.
    layout: LayoutRecords,
    outer_walls: bool,
    dimensions: Dimensions,
}

/// What a Floor stroke moved, and how many sides stayed with a floor that didn't.
struct Moved {
    floors: usize,
    sides: usize,
    left: usize,
    /// Finishes that a moved floor took too far from the other one.
    apart: usize,
    /// Sides of a painted floor with more than one way to pair up.
    choices: usize,
    /// Walls that went because they met a door or an opening, or a wall with a lower number.
    gave_way: [usize; 2],
    walls: Walls,
}

/// What a change of floors did to the walls around them.
#[derive(Default)]
struct Walls {
    /// Those that went, and how many of them stood towards more than one near floor.
    opened: usize,
    stacked: usize,
    new: usize,
    /// Sides that would have got one, but were picked to be removed.
    left_open: usize,
}

/// Why a Floor stroke is refused.
#[derive(Debug)]
enum Refusal {
    Ambiguous(Place),
    /// The places where two doors or openings would meet.
    SideTaken(Vec<Line>),
}

impl Authored {
    fn read(map: &Dungeon) -> Self {
        let place = |id| {
            let at = map.floors()[&id];
            (at.x, at.z, at.level.tenths())
        };
        let finishes = map.finishes();
        Self {
            finishes: finishes
                // Loading refuses a pair that is stored the other way round.
                .inspect(|(a, b, _)| assert!(a < b, "finish of {a:?} and {b:?}"))
                .map(|(a, b, finish)| (pair(place(a), place(b)), finish))
                .collect(),
            floors: map
                .floors()
                .iter()
                .map(|(&id, at)| {
                    let place = (at.x, at.z, at.level.tenths());
                    (place, (id.0, map.smooth_uphill(id)))
                })
                .collect(),
            sides: map
                .boundaries()
                .iter()
                .map(|(&edge, side)| (Line::read(edge), (side.id.0, Kind::read(side.kind))))
                .collect(),
            portals: map
                .transitions()
                .iter()
                .map(|(id, t)| (id.0, (t.from.0, t.to.0)))
                .collect(),
            start: map.start().map(|id| (id.0, map.start_facing().unwrap())),
            layout: map.layout().records(),
            outer_walls: map.exterior_walls(),
            dimensions: map.dimensions(),
        }
    }

    /// By the IDs of the two floors, in place of where they are.
    fn finishes_by_id(&self) -> BTreeMap<[u64; 2], Finish> {
        let finishes = self.finishes.iter().map(|(&(a, b), &finish)| {
            let mut ids = [a, b].map(|at| self.floors[&at].0);
            ids.sort_unstable();
            (ids, finish)
        });
        finishes.collect()
    }

    fn place(&self, id: u64) -> Option<Place> {
        let mut floors = self.floors.iter();
        floors.find(|(_, floor)| floor.0 == id).map(|(&at, _)| at)
    }

    /// What needs a floor goes with the last floor that it needs.
    fn drop_orphans(&mut self) {
        let floors = &self.floors;
        let there: BTreeSet<_> = floors.values().map(|floor| floor.0).collect();
        self.sides
            .retain(|line, _| line.places().iter().any(|at| floors.contains_key(at)));
        self.finishes
            .retain(|(a, b), _| floors.contains_key(a) && floors.contains_key(b));
        self.portals
            .retain(|_, (from, to)| there.contains(from) && there.contains(to));
        self.start = self.start.filter(|(floor, _)| there.contains(floor));
        self.layout
            .anchors
            .retain(|(_, anchor)| match anchor.owner {
                SurfaceRef::Floor(floor) => there.contains(&floor.0),
                SurfaceRef::Custom(_) => true,
            });
    }

    /// Without the walls that this leaves room for: see [`Self::clear_away`].
    fn erase(&mut self, gone: impl Fn(Place) -> bool) {
        self.floors.retain(|&at, _| !gone(at));
        self.drop_orphans();
    }

    /// Erase floors and the sides that were picked with them. With Auto Wall on, what stays gets a
    /// wall where it had a floor within reach and now has none, but not on a picked side.
    fn clear_away(&mut self, gone: impl Fn(Place) -> bool, picked: &BTreeSet<Line>) -> Walls {
        let before = self.clone();
        self.sides.retain(|line, _| !picked.contains(line));
        self.erase(gone);
        self.walls(&before, |at| at, &BTreeSet::new(), picked)
    }

    /// The floors in the next cell on a side that are within reach of this one.
    fn near(&self, at: Place, side: Side) -> Vec<Place> {
        let (x, z, level) = step(at, side);
        let floors = self.floors.keys().copied();
        let near = floors.filter(|to| (to.0, to.1) == (x, z) && (to.2 - level).abs() <= REACH);
        near.collect()
    }

    /// The walls after floors came, went or moved. `now` says where a floor of `before` is, and
    /// `changed` holds the places of the new and the moved ones.
    ///
    /// Wherever one of these is newly within reach of a floor beside it, the wall on either side
    /// goes, also with several floors above each other there. Doors and openings stay. With Auto
    /// Wall on, a side with no floor within reach and nothing on it gets a wall, if its floor is new
    /// or moved, or had a floor within reach there before.
    fn walls(
        &mut self,
        before: &Self,
        now: impl Fn(Place) -> Place,
        changed: &BTreeSet<Place>,
        picked: &BTreeSet<Line>,
    ) -> Walls {
        let was: BTreeMap<_, _> = before.floors.keys().map(|&at| (now(at), at)).collect();
        let mut open = BTreeMap::new();
        for &at in changed {
            for side in Side::ALL {
                let near = self.near(at, side);
                for &to in &near {
                    // Floors only move up or down, so two that were side by side still are.
                    let old = was.get(&at).zip(was.get(&to));
                    if old.is_some_and(|(a, b)| (a.2 - b.2).abs() <= REACH) {
                        continue;
                    }
                    let lines = [Line::beside(at, side), Line::beside(to, side.opposite())];
                    for line in lines {
                        *open.entry(line).or_insert(false) |= near.len() > 1;
                    }
                }
            }
        }
        let mut new = BTreeSet::new();
        for &at in self.floors.keys().filter(|_| self.outer_walls) {
            for side in Side::ALL {
                let line = Line::beside(at, side);
                let ours = changed.contains(&at) || !before.near(at, side).is_empty();
                if ours && self.near(at, side).is_empty() && !self.sides.contains_key(&line) {
                    new.insert(line);
                }
            }
        }
        let mut walls = Walls::default();
        self.sides.retain(|line, side| {
            let Some(&stack) = open.get(line).filter(|_| side.1 == Kind::Wall) else {
                return true;
            };
            walls.opened += 1;
            walls.stacked += usize::from(stack);
            false
        });
        for line in new {
            if picked.contains(&line) {
                walls.left_open += 1;
            } else {
                self.sides.insert(line, (NEW, Kind::Wall));
                walls.new += 1;
            }
        }
        walls
    }

    /// The floors that one here can share a finish with, whatever wall is between them: on each
    /// side the one within reach, unless one of the two could also pair with another.
    fn neighbors(&self, here: Place) -> impl Iterator<Item = Place> + '_ {
        Side::ALL.into_iter().filter_map(move |side| {
            let there = step(here, side);
            let ours = self
                .floors
                .keys()
                .filter(|at| (at.0, at.1) == (here.0, here.1));
            let theirs = || {
                self.floors
                    .keys()
                    .filter(|at| (at.0, at.1) == (there.0, there.1))
            };
            let pairs = ours.flat_map(|a| theirs().map(move |b| (*a, *b)));
            let near = pairs.filter(|(a, b)| (a.2 - b.2).abs() <= REACH);
            let near: Vec<_> = near.collect();
            let &(_, other) = near.iter().find(|(a, _)| *a == here)?;
            let choices = near.iter().filter(|(a, b)| *a == here || *b == other);
            (choices.count() == 1).then_some(other)
        })
    }

    /// Paint Steps or Ramps on every side of a floor that has one neighbor to share them with.
    fn finish(&mut self, at: Place, finish: Finish) {
        let pairs: Vec<_> = self.neighbors(at).map(|other| pair(at, other)).collect();
        self.finishes
            .extend(pairs.into_iter().map(|pair| (pair, finish)));
    }

    /// Paint Floor over an area. A floor that is the only one near enough to its cell's new
    /// height moves there, with the sides that no other floor holds. Its finishes stay with it.
    /// Where two sides meet, a door or an opening stays before a wall, and of two walls the one with
    /// the lower number. Then every floor in the area gets the brush's finish, also one that was
    /// there already.
    fn paint(&mut self, area: Area, level: i32, finish: Finish) -> Result<Moved, Refusal> {
        let before = self.clone();
        let mut moves = BTreeMap::new();
        for (x, z) in area.cells() {
            let to = (x, z, level);
            if before.floors.contains_key(&to) {
                continue;
            }
            let near = before.floors.keys().copied().filter(|at| {
                (at.0, at.1) == (x, z) && (at.2 - level).abs() <= REACH && editable(at.2)
            });
            match near.collect::<Vec<_>>()[..] {
                [] => {
                    self.floors.insert(to, (NEW, false));
                }
                [from] => {
                    moves.insert(from, to);
                }
                _ => return Err(Refusal::Ambiguous(to)),
            }
        }
        for (from, to) in &moves {
            let floor = self.floors.remove(from).unwrap();
            self.floors.insert(*to, floor);
        }
        let now = |at: Place| moves.get(&at).copied().unwrap_or(at);
        let finishes = before.finishes.iter();
        self.finishes = finishes
            .map(|(&(a, b), &f)| (pair(now(a), now(b)), f))
            .collect();
        let far = |(a, b): &&Pair| (a.2 - b.2).abs() > REACH;
        let apart = |map: &Self| map.finishes.keys().filter(far).count();
        let apart = apart(self).saturating_sub(apart(&before));
        let mut choices = 0;
        for (x, z) in area.cells() {
            let at = (x, z, level);
            self.finish(at, finish);
            let near = Side::ALL.into_iter().filter(|&side| {
                let (x, z, _) = step(at, side);
                let mut floors = self.floors.keys();
                floors.any(|to| (to.0, to.1) == (x, z) && (to.2 - level).abs() <= REACH)
            });
            choices += near.count() - self.neighbors(at).count();
        }
        let (mut sides, mut left) = (0, 0);
        // What each side ends up with, before one of them stays.
        let mut meet: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (&line, &side) in &before.sides {
            let holders = line.places();
            let holders = holders.iter().filter(|at| before.floors.contains_key(at));
            let going = holders.clone().filter(|at| moves.contains_key(at)).count();
            if going == holders.count() {
                meet.entry(Line { level, ..line }).or_default().push(side);
                sides += 1;
            } else {
                meet.entry(line).or_default().push(side);
                left += going;
            }
        }
        let (mut taken, mut gave_way) = (Vec::new(), [0, 0]);
        self.sides.clear();
        for (line, mut there) in meet {
            there.sort_by_key(|&(number, kind)| (kind == Kind::Wall, number));
            let walls = there.iter().filter(|side| side.1 == Kind::Wall).count();
            if there.len() - walls > 1 {
                taken.push(line);
            }
            gave_way[usize::from(walls == there.len())] += there.len() - 1;
            self.sides.insert(line, there[0]);
        }
        if taken.is_empty() {
            let painted = area.cells().map(|(x, z)| (x, z, level));
            let changed = painted.filter(|at| !before.floors.contains_key(at));
            let changed = changed.collect();
            let walls = self.walls(&before, now, &changed, &BTreeSet::new());
            Ok(Moved {
                gave_way,
                walls,
                floors: moves.len(),
                sides,
                left,
                apart,
                choices,
            })
        } else {
            Err(Refusal::SideTaken(taken))
        }
    }

    /// Paint, change or clear the sides around an area, where there is a floor beside them.
    fn outline(&mut self, lines: BTreeSet<Line>, kind: Option<Kind>) {
        for line in lines {
            if !line.places().iter().any(|at| self.floors.contains_key(at)) {
                continue;
            }
            match kind {
                Some(kind) => self.sides.entry(line).or_insert((NEW, kind)).1 = kind,
                None => {
                    self.sides.remove(&line);
                }
            }
        }
    }

    /// What a drag leaves when it is let go.
    fn draw(&mut self, drag: Drag) -> Result<Option<Moved>, Refusal> {
        let Drag { area, level, .. } = drag;
        let Area { min, max } = area;
        let mut lines = BTreeSet::new();
        for x in min.0..=max.0 {
            lines.insert(Line::beside((x, min.1, level), Side::North));
            lines.insert(Line::beside((x, max.1, level), Side::South));
        }
        for z in min.1..=max.1 {
            lines.insert(Line::beside((min.0, z, level), Side::West));
            lines.insert(Line::beside((max.0, z, level), Side::East));
        }
        match drag.brush {
            Tool::Floor => return self.paint(area, level, drag.finish).map(Some),
            Tool::Erase => {
                self.clear_away(|at| at.2 == level && area.holds(at), &BTreeSet::new());
            }
            Tool::Wall => self.outline(lines, Some(Kind::Wall)),
            Tool::Opening => self.outline(lines, Some(Kind::Opening)),
            Tool::Clear => self.outline(lines, None),
            Tool::Door => {
                // One side, where the button went down.
                let side = Line::beside((min.0, min.1, level), Side::West);
                self.outline([side].into(), Some(Kind::Door));
            }
            Tool::Fill | Tool::Select => unreachable!(),
        }
        Ok(None)
    }

    /// Fill from a cell: erase what is joined to its floor, or paint the empty pocket that it
    /// is in. None where that reaches outside.
    fn fill(&mut self, seed: Place, mode: FillMode, finish: Finish) -> Option<Walls> {
        let level = seed.2;
        let floors: BTreeSet<_> = self.floors.keys().filter(|at| at.2 == level).collect();
        if floors.contains(&seed) {
            let joined = flood(seed, |at, side| {
                let wall = self.sides.get(&Line::beside(at, side));
                let shut = wall.is_some_and(|wall| wall.1 != Kind::Opening);
                floors.contains(&step(at, side)) && !(shut && mode == FillMode::BoundaryAware)
            });
            let gone = |at: Place| match mode {
                FillMode::AllMatching => at.2 == level,
                _ => joined.contains(&at),
            };
            return Some(self.clear_away(gone, &BTreeSet::new()));
        }
        // Every floor is well inside this, even one from a copy laid down at the far corner of the
        // widest place for a paste.
        let all = Area {
            min: (-1, -1),
            max: (4 * SPAN, 2 * SPAN),
        };
        assert!(floors
            .iter()
            .all(|&&at| at.0 < all.max.0 && at.1 < all.max.1));
        let empty = |at| all.holds(at) && !floors.contains(&at);
        let outside = flood((-1, -1, level), |at, side| empty(step(at, side)));
        if outside.contains(&seed) {
            return None;
        }
        let pocket = if mode == FillMode::AllMatching {
            let cells = all.cells().map(|(x, z)| (x, z, level));
            cells
                .filter(|&at| empty(at) && !outside.contains(&at))
                .collect()
        } else {
            flood(seed, |at, side| empty(step(at, side)))
        };
        let before = self.clone();
        let new = pocket.iter().map(|&at| (at, (NEW, false)));
        self.floors.extend(new);
        for &at in &pocket {
            self.finish(at, finish);
        }
        Some(self.walls(&before, |at| at, &pocket, &BTreeSet::new()))
    }

    fn found(&self, picked: Picked, active: i32) -> Found {
        let (low, high) = picked.levels.unwrap_or((active, active));
        let here = |level: i32| (low.min(high)..=low.max(high)).contains(&level);
        let floors = self.floors.keys().copied();
        let sides = self.sides.keys().copied();
        // A side counts when a cell on one of its two sides is in the area.
        Found {
            floors: floors
                .filter(|&at| picked.floors && here(at.2) && picked.area.holds(at))
                .collect(),
            sides: sides
                .filter(|line| picked.sides && here(line.level))
                .filter(|line| line.places().iter().any(|&at| picked.area.holds(at)))
                .collect(),
        }
    }

    fn remove(&mut self, found: &Found) -> Walls {
        self.clear_away(|at| found.floors.contains(&at), &found.sides)
    }

    /// What goes beyond what was picked when it is removed. A cut keeps some portals.
    fn losses(&self, found: &Found, picked: Picked, cut: bool) -> Dependents {
        let mut after = self.clone();
        after.sides.retain(|line, _| !found.sides.contains(line));
        after.erase(|at| found.floors.contains(&at));
        let gone = |id| found.floors.iter().any(|at| self.floors[at].0 == id);
        let stays = |line: &&Line| line.places().iter().any(|at| after.floors.contains_key(at));
        // A stored pair with exactly one floor left after the removal crosses the
        // selection. Finishes wholly erased were part of what was picked.
        let mut steps = 0;
        let mut ramps = 0;
        for (&(a, b), &finish) in &self.finishes {
            let ends = [after.floors.get(&a), after.floors.get(&b)];
            if matches!(ends, [Some(_), None] | [None, Some(_)]) {
                match finish {
                    Finish::Step => steps += 1,
                    Finish::Ramp => ramps += 1,
                }
            }
        }
        Dependents {
            steps,
            ramps,
            boundaries: self.sides.len() - after.sides.len() - found.sides.len(),
            kept_floor_sides: if picked.floors {
                found.sides.iter().filter(stays).count()
            } else {
                0
            },
            portals: self
                .portals
                .iter()
                .filter(|(id, _)| !after.portals.contains_key(id))
                .filter(|(_, &(from, to))| !(cut && gone(from) && gone(to)))
                .count(),
            anchors: self.layout.anchors.len() - after.layout.anchors.len(),
            start: self.start != after.start,
        }
    }

    /// Lay a copy down. None when any part of it can't go there. A side that is there already
    /// stays, if it is the same or if only a wall was copied.
    fn paste(&mut self, clip: &Clip, (x, z): (i32, i32), level: i32) -> Option<()> {
        let place = |(dx, dz, rise): Place| (x + dx, z + dz, level + rise);
        for &(at, smooth) in &clip.floors {
            let at = place(at);
            if !editable(at.2) || self.floors.insert(at, (NEW, smooth)).is_some() {
                return None;
            }
        }
        // Only what was copied. The floors around it keep their finishes.
        let finishes = clip.finishes.iter();
        self.finishes
            .extend(finishes.map(|&(a, b, finish)| (pair(place(a), place(b)), finish)));
        for &(line, kind) in &clip.sides {
            let line = Line {
                x: x + line.x,
                z: z + line.z,
                level: level + line.level,
                ..line
            };
            let held = line.places().iter().any(|at| self.floors.contains_key(at));
            let there = self.sides.entry(line).or_insert((NEW, kind)).1;
            let stays = there == kind || kind == Kind::Wall;
            if !editable(line.level) || !held || !stays {
                return None;
            }
        }
        Some(())
    }
}

fn step((x, z, level): Place, side: Side) -> Place {
    match side {
        Side::North => (x, z - 1, level),
        Side::East => (x + 1, z, level),
        Side::South => (x, z + 1, level),
        Side::West => (x - 1, z, level),
    }
}

/// Every place that steps lead to from here.
fn flood(from: Place, may_step: impl Fn(Place, Side) -> bool) -> BTreeSet<Place> {
    let mut reached = BTreeSet::from([from]);
    let mut next = vec![from];
    while let Some(at) = next.pop() {
        for side in Side::ALL {
            if may_step(at, side) && reached.insert(step(at, side)) {
                next.push(step(at, side));
            }
        }
    }
    reached
}

/// What a selection takes.
#[derive(Clone, Copy, Debug)]
struct Picked {
    area: Area,
    /// None takes the active elevation at the time that it is used.
    levels: Option<(i32, i32)>,
    floors: bool,
    sides: bool,
}

impl Picked {
    fn selection(self) -> Selection {
        Selection {
            area: CellRect::spanning(self.area.max, self.area.min),
            levels: self.levels.map_or(Levels::Active, |(a, b)| {
                Levels::Range(elevation(a), elevation(b))
            }),
            filter: Filter {
                floors: self.floors,
                boundaries: self.sides,
            },
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Found {
    floors: BTreeSet<Place>,
    sides: BTreeSet<Line>,
}

impl Found {
    fn is_empty(&self) -> bool {
        self.floors.is_empty() && self.sides.is_empty()
    }

    fn editable(&self) -> bool {
        let floors = self.floors.iter().map(|at| at.2);
        let mut levels = floors.chain(self.sides.iter().map(|line| line.level));
        levels.all(editable)
    }
}

/// Copied records, from the north-west corner and the lowest elevation of what was copied.
#[derive(Clone, Debug)]
struct Clip {
    /// Where it was copied.
    from: (i32, i32),
    width: i32,
    depth: i32,
    floors: Vec<(Place, bool)>,
    sides: Vec<(Line, Kind)>,
    /// Like the portals, only those with both floors in the copy.
    finishes: Vec<(Place, Place, Finish)>,
    portals: Vec<(Place, Place)>,
    turned: bool,
}

impl Clip {
    fn of(map: &Authored, found: &Found) -> Option<Self> {
        let floors = found.floors.iter();
        let corners: Vec<_> = floors
            .flat_map(|&(x, z, _)| [(x, z), (x + 1, z + 1)])
            .chain(found.sides.iter().flat_map(|line| line.ends()))
            .collect();
        let (xs, zs) = (corners.iter().map(|c| c.0), corners.iter().map(|c| c.1));
        let (x, z) = (xs.clone().min()?, zs.clone().min()?);
        let levels = found.floors.iter().map(|at| at.2);
        let low = levels
            .chain(found.sides.iter().map(|line| line.level))
            .min()?;
        let near = |at: Place| (at.0 - x, at.1 - z, at.2 - low);
        let ends = |(from, to)| Some((map.place(from)?, map.place(to)?));
        Some(Self {
            from: (x, z),
            width: xs.max()? - x,
            depth: zs.max()? - z,
            floors: found
                .floors
                .iter()
                .map(|&at| (near(at), map.floors[&at].1))
                .collect(),
            sides: found
                .sides
                .iter()
                .map(|&line| {
                    let (x, z, level) = near((line.x, line.z, line.level));
                    (
                        Line {
                            x,
                            z,
                            level,
                            ..line
                        },
                        map.sides[&line].1,
                    )
                })
                .collect(),
            finishes: map
                .finishes
                .iter()
                .filter(|((a, b), _)| found.floors.contains(a) && found.floors.contains(b))
                .map(|(&(a, b), &finish)| (near(a), near(b), finish))
                .collect(),
            portals: map
                .portals
                .values()
                .filter_map(|&portal| ends(portal))
                .filter(|(from, to)| found.floors.contains(from) && found.floors.contains(to))
                .map(|(from, to)| (near(from), near(to)))
                .collect(),
            turned: false,
        })
    }

    /// Turned a quarter clockwise, or mirrored from east to west.
    fn turned(&self, mirror: bool) -> Self {
        let Self { width, depth, .. } = *self;
        let point = |(x, z): (i32, i32)| {
            if mirror {
                (width - x, z)
            } else {
                (depth - z, x)
            }
        };
        let cell = |(x, z, level): Place| {
            let (a, b) = (point((x, z)), point((x + 1, z + 1)));
            (a.0.min(b.0), a.1.min(b.1), level)
        };
        let line = |line: Line| Line::between(line.ends().map(point), line.level);
        Self {
            from: self.from,
            width: if mirror { width } else { depth },
            depth: if mirror { depth } else { width },
            floors: self.floors.iter().map(|&(at, s)| (cell(at), s)).collect(),
            sides: self.sides.iter().map(|&(at, k)| (line(at), k)).collect(),
            finishes: self
                .finishes
                .iter()
                .map(|&(a, b, finish)| (cell(a), cell(b), finish))
                .collect(),
            portals: self
                .portals
                .iter()
                .map(|&(from, to)| (cell(from), cell(to)))
                .collect(),
            turned: true,
        }
    }
}

/// The highest floor, side and portal ID that a map ever used. The next one is above it.
type Used = [u64; 3];

#[derive(Clone, Debug)]
struct Frame {
    map: Authored,
    revision: u64,
}

#[derive(Clone, Debug)]
struct MapHistory {
    now: Frame,
    past: Vec<Frame>,
    /// The next Redo is last.
    future: Vec<Frame>,
    used: Used,
    saved: Option<(Authored, Used)>,
    name: String,
}

impl MapHistory {
    fn new(name: &str, map: Authored, used: Used, saved: bool) -> Self {
        Self {
            saved: saved.then(|| (map.clone(), used)),
            now: Frame { map, revision: 0 },
            past: Vec::new(),
            future: Vec::new(),
            used,
            name: name.into(),
        }
    }

    /// A map that was added counts from its first edit on. Until then only the list changed.
    fn unsaved(&self) -> bool {
        self.saved
            .as_ref()
            .is_some_and(|(map, used)| (map, used) != (&self.now.map, &self.used))
    }
}

/// A brush drag that hasn't been let go.
#[derive(Clone, Copy, Debug)]
struct Drag {
    brush: Tool,
    area: Area,
    level: i32,
    finish: Finish,
}

#[derive(Clone, Copy, Debug)]
enum Command {
    Open(MapId),
    AddMap,
    DeleteMap(MapId),
    RenameMap(MapId, &'static str),
    /// Typing a height.
    Level(i32),
    Press(Drag),
    Release,
    Cancel,
    Fill {
        seed: Place,
        mode: FillMode,
        finish: Finish,
    },
    WallHeight(MapId, u32),
    OuterWalls(bool),
    Start(u64),
    Facing(u64, Side),
    Smooth(u64, bool),
    Copy(Picked),
    Turn {
        mirror: bool,
    },
    Paste((i32, i32)),
    /// Ask to remove something, as the prompt does. The answer comes later.
    Ask(Picked),
    Confirm {
        cut: bool,
    },
    Undo,
    Redo,
    Save,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
    Changed,
    Unchanged,
    /// Only a drag is gone.
    Dropped,
    /// And why.
    Refused(&'static str),
}

struct Asked {
    plan: Removal,
    picked: Picked,
    found: Found,
    map: MapId,
    revision: u64,
}

struct Editor {
    session: Session,
    _folder: TestDir,
    maps: BTreeMap<MapId, MapHistory>,
    open: MapId,
    level: i32,
    last_map: u64,
    last_revision: u64,
    drag: Option<Drag>,
    clip: Option<Clip>,
    asked: Option<Asked>,
    maps_changed: bool,
    rejected: bool,
    /// Mostly edits the same map.
    steady: bool,
    /// How often something rarer than a command happened.
    notes: BTreeMap<&'static str, usize>,
}

const FINISHES: [Finish; 2] = [Finish::Step, Finish::Ramp];

/// For the sides that a map starts with.
const KINDS: [BoundaryKind; 3] = [
    BoundaryKind::Wall,
    BoundaryKind::Door,
    BoundaryKind::Opening,
];

/// Three maps that share cells and IDs but not contents, so that an edit to the wrong one
/// still finds something to change.
fn seed(random: &mut Random) -> Project {
    let mut project = Project::default();
    for n in 0..3 {
        // Some maps start with a ring of floors around a pocket, some with one that leaks at a
        // corner.
        let (ring, leaks) = (random.below(3) != 0, random.one_in(2));
        let mut cells = Vec::new();
        for (level, sparse) in LEVELS.into_iter().zip([4, 7, 7, 7, 12, 12]) {
            for (x, z) in (0..SPAN).flat_map(|x| (0..SPAN).map(move |z| (x, z))) {
                let floor = if ring && level == 0 && x.max(z) <= 3 {
                    (x % 3 == 0 || z % 3 == 0) && !(leaks && z == 0 && x < 2)
                } else {
                    random.one_in(sparse)
                };
                if floor {
                    let level = elevation(level);
                    cells.push(Cell { x, z, level });
                }
            }
        }
        let mut edits: Vec<_> = (1..)
            .zip(&cells)
            .map(|(id, &cell)| Edit::Paint(NodeId(id), cell))
            .collect();
        let last = cells.len() as u64;
        for id in 1..=9 {
            // Mostly to the same floor or the next one, so that a small copy has both ends.
            let from = 1 + random.below(cells.len()) as u64;
            let near = random.pick(&[from, (from + 1).min(last), (from + 1).min(last)]);
            let far = 1 + random.below(cells.len()) as u64;
            edits.push(Edit::AddTransition(Transition {
                id: TransitionId(id),
                from: NodeId(from),
                to: NodeId(if id % 3 == 0 { far } else { near }),
                kind: TransitionKind::Portal,
            }));
        }
        let mut sides = BTreeSet::new();
        for (id, cell) in (1..).zip(&cells) {
            for side in Side::ALL {
                let line = Line::beside((cell.x, cell.z, cell.level.tenths()), side);
                if random.one_in(3) && sides.insert(line) {
                    let boundary = Boundary {
                        id: BoundaryId(sides.len() as u64),
                        kind: random.pick(&KINDS),
                    };
                    edits.push(Edit::SetBoundary(NodeId(id), side, boundary));
                }
            }
        }
        // Between any two heights, and beside floors that ask for a ramp the older way.
        for (a, from) in (1..).zip(&cells) {
            for (b, to) in (1..).zip(&cells) {
                let apart = (from.x - to.x).abs() + (from.z - to.z).abs();
                if a < b && apart == 1 && random.one_in(4) {
                    let finish = random.pick(&FINISHES);
                    edits.push(Edit::SetFinish(NodeId(a), NodeId(b), finish));
                }
            }
            if random.one_in(6) {
                edits.push(Edit::SetSmoothUphill(NodeId(a), true));
            }
        }
        let mut floor = || NodeId(1 + random.below(cells.len()) as u64);
        edits.push(Edit::SetStart(Some(floor())));
        let surface = Surface {
            min: [1, 1],
            max: [6, 3],
            level: elevation(40),
        };
        edits.push(Edit::Layout(LayoutEdit::AddSurface(SurfaceId(1), surface)));
        let owners = [
            SurfaceRef::Custom(SurfaceId(1)),
            SurfaceRef::Floor(floor()),
            SurfaceRef::Floor(floor()),
        ];
        for (id, owner) in (1..).zip(owners) {
            let offset = [1, 2];
            let anchor = LayoutEdit::AddAnchor(AnchorId(id), Anchor { owner, offset });
            edits.push(Edit::Layout(anchor));
        }
        let map = Dungeon::default().edited(&edits).unwrap();
        project.add_map(format!("Map {n}"), map).unwrap();
    }
    project
}

fn used(map: &Dungeon) -> Used {
    let last = [
        map.next_node_id().unwrap().0,
        map.next_boundary_id().unwrap().0,
        map.next_transition_id().unwrap().0,
    ];
    last.map(|next| next - 1)
}

/// Nearer the west side of the cell than any other, for the Door brush.
fn point((x, z): (i32, i32)) -> (f32, f32) {
    (x as f32 + 0.25, z as f32 + 0.5)
}

fn refused(error: EditError) -> Result<bool, MapEditError> {
    Err(MapEditError::Edit(error))
}

impl Editor {
    fn new(random: &mut Random, steady: bool) -> Self {
        let project = seed(random);
        let folder = TestDir::new();
        project.save(&folder.0).unwrap();
        let session = Session::open(&folder.0, None).unwrap();
        let maps: BTreeMap<_, _> = project
            .maps()
            .iter()
            .map(|(&id, map)| {
                let (name, map) = (&map.name, map.dungeon());
                let history = MapHistory::new(name, Authored::read(map), used(map), true);
                (id, history)
            })
            .collect();
        Self {
            level: session.elevation.tenths(),
            session,
            _folder: folder,
            open: MapId(1),
            last_map: maps.len() as u64,
            maps,
            last_revision: 0,
            drag: None,
            clip: None,
            asked: None,
            maps_changed: false,
            rejected: false,
            steady,
            notes: BTreeMap::new(),
        }
    }

    fn here(&self) -> &MapHistory {
        &self.maps[&self.open]
    }

    fn map(&self) -> &Authored {
        &self.here().now.map
    }

    /// What a change makes of the open map, with the new portals, before the [`Session`] is asked.
    /// None when the editor refuses it.
    #[cfg(target_os = "linux")]
    fn drawn(&self, command: &Command) -> Option<(Authored, Vec<(Place, Place)>)> {
        let mut next = self.map().clone();
        let mut portals = Vec::new();
        match *command {
            Command::Release => {
                next.draw(self.drag.unwrap()).ok()?;
            }
            Command::Fill { seed, mode, finish } if editable(seed.2) => {
                next.fill(seed, mode, finish)?;
            }
            // Read-only. And doors are 2.2 m and need a lintel.
            Command::Fill { .. } | Command::WallHeight(_, 2_000) => return None,
            Command::WallHeight(_, mm) => next.dimensions.wall_height_mm = mm,
            Command::OuterWalls(on) => next.outer_walls = on,
            Command::Start(id) => {
                next.place(id)?;
                let there = next.start.filter(|(floor, _)| *floor == id);
                next.start = there.or(Some((id, Side::North)));
            }
            Command::Facing(id, facing) => {
                next.start.filter(|(floor, _)| *floor == id)?;
                next.start = Some((id, facing));
            }
            Command::Smooth(id, on) => {
                let at = next.place(id)?;
                if !editable(self.level) || !editable(at.2) {
                    return None;
                }
                let up: Vec<_> = next.neighbors(at).filter(|to| to.2 > at.2).collect();
                let finish = if on { Finish::Ramp } else { Finish::Step };
                let up = up.into_iter().map(|to| (pair(at, to), finish));
                next.finishes.extend(up);
            }
            Command::Paste((x, z)) => {
                let (clip, level) = (self.clip.as_ref()?, self.level);
                next.paste(clip, (x, z), level)?;
                let place = |at: Place| (x + at.0, z + at.1, level + at.2);
                portals.extend(clip.portals.iter().map(|&(a, b)| (place(a), place(b))));
            }
            Command::Ask(picked) => {
                let found = next.found(picked, self.level);
                next.remove(&found);
            }
            Command::Confirm { cut } => {
                let asked = self.asked.as_ref()?;
                let same = (asked.map, asked.revision) == (self.open, self.here().now.revision);
                let same = same && asked.found.editable();
                if !same || (cut && next.found(asked.picked, self.level) != asked.found) {
                    return None;
                }
                next.remove(&asked.found);
            }
            _ => unreachable!("{command:?} changes nothing"),
        }
        Some((next, portals))
    }

    /// Mostly something that the open map can act on, sometimes something that it must refuse
    /// or ignore.
    fn next(&self, random: &mut Random) -> Command {
        let ids: Vec<_> = self.maps.keys().copied().collect();
        let map = self.map();
        let floors: Vec<_> = map.floors.values().map(|floor| floor.0).collect();
        let floor = |random: &mut Random| {
            if floors.is_empty() || random.one_in(12) {
                self.here().used[0] + 1
            } else {
                random.pick(&floors)
            }
        };
        let start = map.start.map(|(floor, _)| floor);
        // Half of the time where a floor is.
        let places = map.floors.keys().copied();
        let places: Vec<_> = places.filter(|at| at.0 < SPAN && at.1 < SPAN).collect();
        let place = |random: &mut Random| {
            if places.is_empty() || random.one_in(2) {
                let (x, z) = random.cell();
                (x, z, random.level())
            } else {
                random.pick(&places)
            }
        };
        let picked = |random: &mut Random| {
            let what = random.below(6);
            Picked {
                area: if random.one_in(3) {
                    EVERYWHERE
                } else {
                    let (x, z, _) = place(random);
                    random.area((x, z))
                },
                levels: match random.below(6) {
                    0..=2 => None,
                    3 => Some((120, 0)),
                    4 => Some((0, READ_ONLY)),
                    _ => Some((random.pick(&LEVELS), random.pick(&LEVELS))),
                },
                floors: what != 0,
                sides: what != 1,
            }
        };
        if self.steady && random.below(4) != 0 {
            // Many edits to one map, to go past the limit on Undo.
            return Command::OuterWalls(!map.outer_walls);
        }
        if self.asked.is_some() && random.one_in(3) {
            return Command::Confirm {
                cut: random.one_in(2),
            };
        }
        if self.drag.is_some() && random.below(3) != 0 {
            return if random.one_in(6) {
                Command::Cancel
            } else {
                Command::Release
            };
        }
        match random.below(100) {
            _ if self.steady && random.one_in(2) => Command::Undo,
            0..=7 => Command::Open(random.pick(&ids)),
            8..=9 if ids.len() < 5 => Command::AddMap,
            10 => Command::DeleteMap(random.pick(&ids)),
            11 => Command::RenameMap(random.pick(&ids), random.pick(&["Crypt", " Hall ", " "])),
            12..=37 => {
                let (x, z, level) = place(random);
                // Where a floor that comes up or down with a side can meet another one.
                let beside = map.sides.keys().flat_map(|line| line.places());
                let beside = beside.filter(|&at| EVERYWHERE.holds(at) && editable(at.2));
                let beside: Vec<_> = beside.filter(|at| !map.floors.contains_key(at)).collect();
                if !beside.is_empty() && random.one_in(10) {
                    let (x, z, level) = random.pick(&beside);
                    return Command::Press(Drag {
                        brush: Tool::Floor,
                        area: random.area((x, z)),
                        level,
                        finish: random.pick(&FINISHES),
                    });
                }
                let brush = random.pick(&[
                    Tool::Floor,
                    Tool::Floor,
                    Tool::Floor,
                    Tool::Erase,
                    Tool::Wall,
                    Tool::Wall,
                    Tool::Door,
                    Tool::Opening,
                    Tool::Clear,
                ]);
                Command::Press(Drag {
                    brush,
                    area: random.area((x, z)),
                    // Near the floor there, more often than at it.
                    level: if brush == Tool::Floor {
                        random.level()
                    } else {
                        level
                    },
                    finish: random.pick(&FINISHES),
                })
            }
            38..=41 => {
                let (x, z) = random.cell();
                Command::Fill {
                    seed: match random.below(10) {
                        // Where a pocket starts.
                        0..=4 => (1, 1, 0),
                        5 => (x, z, READ_ONLY),
                        _ => place(random),
                    },
                    mode: random.pick(&[
                        FillMode::Contiguous,
                        FillMode::BoundaryAware,
                        FillMode::AllMatching,
                    ]),
                    finish: random.pick(&FINISHES),
                }
            }
            42..=44 => {
                let other = random.one_in(5);
                let id = if other { random.pick(&ids) } else { self.open };
                Command::WallHeight(id, random.pick(&[2_000, 2_500, 3_000, 3_500]))
            }
            45..=46 => Command::OuterWalls(random.one_in(2)),
            47..=49 => {
                let same = start.filter(|_| random.one_in(4));
                Command::Start(same.unwrap_or_else(|| floor(random)))
            }
            50..=52 => {
                let other = random.one_in(4);
                let id = start.filter(|_| !other).unwrap_or_else(|| floor(random));
                Command::Facing(id, random.pick(&Side::ALL))
            }
            53..=54 => {
                // Mostly a floor with a side that goes up, sometimes one that is read-only.
                let locked = random.one_in(3);
                let mut up = map.floors.clone();
                up.retain(|&at, _| !(locked && editable(at.2)));
                up.retain(|&at, _| map.neighbors(at).any(|to| to.2 > at.2));
                let up: Vec<_> = up.values().map(|floor| floor.0).collect();
                let any = up.is_empty() || random.one_in(4);
                let id = if any { floor(random) } else { random.pick(&up) };
                Command::Smooth(id, random.one_in(2))
            }
            55 => Command::Level(random.level()),
            56..=59 => Command::Copy(picked(random)),
            60..=61 => Command::Turn {
                mirror: random.one_in(2),
            },
            62..=69 => {
                let (x, z) = random.cell();
                // Mostly beside the rest, where there is room.
                let beside = SPAN * random.below(3) as i32;
                // Now and then back where it came from. Sides alone fit there.
                let back = self.clip.as_ref();
                let back =
                    back.filter(|clip| random.one_in(if clip.floors.is_empty() { 2 } else { 6 }));
                Command::Paste(back.map_or((x + beside, z), |clip| clip.from))
            }
            70..=76 => Command::Ask(picked(random)),
            77..=86 => Command::Undo,
            87..=94 if self.here().future.is_empty() => Command::Undo,
            87..=96 => Command::Redo,
            // Also without a drag.
            97 => random.pick(&[Command::Cancel, Command::Release]),
            _ => Command::Save,
        }
    }

    /// The open map becomes `next`, with `portals` between floors of it that are new. Checks
    /// what the editor said, and takes over the IDs that it gave.
    fn edit(
        &mut self,
        mut next: Authored,
        portals: &[(Place, Place)],
        said: Result<bool, MapEditError>,
    ) -> Outcome {
        let changed = &next != self.map() || !portals.is_empty();
        assert_eq!(said, Ok(changed), "whether there is a new revision");
        if !changed {
            return Outcome::Unchanged;
        }
        let game = Authored::read(self.session.map().dungeon());
        self.last_revision += 1;
        self.rejected = false;
        let here = self.maps.get_mut(&self.open).unwrap();
        let mut fresh = [const { Vec::new() }; 3];
        for (at, floor) in next.floors.iter_mut().filter(|(_, floor)| floor.0 == NEW) {
            floor.0 = game.floors.get(at).expect("a floor is missing").0;
            fresh[0].push(floor.0);
        }
        for (line, side) in next.sides.iter_mut().filter(|(_, side)| side.0 == NEW) {
            side.0 = game.sides.get(line).expect("a side is missing").0;
            fresh[1].push(side.0);
        }
        // Several new portals can join the same two floors, in any order.
        let ends = |(from, to)| (next.floors[from].0, next.floors[to].0);
        let mut expected: Vec<_> = portals.iter().map(|(from, to)| ends((from, to))).collect();
        for (&id, portal) in game.portals.iter().filter(|(&id, _)| id > here.used[2]) {
            let at = expected.iter().position(|ends| ends == portal);
            expected.remove(at.expect("a portal that nobody copied"));
            next.portals.insert(id, *portal);
            fresh[2].push(id);
        }
        assert!(expected.is_empty(), "missing portals: {expected:?}");
        for (used, mut fresh) in here.used.iter_mut().zip(fresh) {
            fresh.sort_unstable();
            let expected = *used + 1..=*used + fresh.len() as u64;
            assert!(
                fresh.iter().copied().eq(expected),
                "IDs {fresh:?} after {used}"
            );
            *used += fresh.len() as u64;
        }
        let (old, new) = (here.now.map.finishes_by_id(), next.finishes_by_id());
        let gone = old.keys().filter(|&ids| !new.contains_key(ids)).count();
        let to = |finish| {
            let changed = old.iter().filter(|(_, &old)| old != finish);
            changed
                .filter(|(ids, _)| new.get(*ids) == Some(&finish))
                .count()
        };
        let (steps, ramps) = (to(Finish::Step), to(Finish::Ramp));
        let frame = Frame {
            map: next,
            revision: self.last_revision,
        };
        here.past.push(std::mem::replace(&mut here.now, frame));
        let full = here.past.len() > UNDO_LIMIT;
        if full {
            here.past.remove(0);
        }
        here.future.clear();
        self.note("oldest steps dropped", usize::from(full));
        self.note("finishes gone with a floor", gone);
        self.note("Ramps turned into Steps", steps);
        self.note("Steps turned into Ramps", ramps);
        Outcome::Changed
    }

    /// The walls that a change of floors brought have their numbers in the order of where they
    /// are, not of how the drag went: west to east, then north to south, then a west side before a
    /// north side, then upwards.
    fn walls_in_order(&mut self, used: u64, note: &'static str) {
        let sides = self.map().sides.iter().filter(|(_, side)| side.0 > used);
        let new = sides.map(|(line, side)| ((line.x, line.z, !line.west, line.level), side.0));
        let new: BTreeMap<_, _> = new.collect();
        let numbers = new.values().copied();
        assert!(numbers.eq(used + 1..=used + new.len() as u64), "{new:?}");
        self.note(note, new.len());
    }

    fn go_to(&mut self, level: i32) {
        self.level = level;
        self.session.elevation = elevation(level);
    }

    /// The editor shows why, and nothing else changes.
    fn refuse(&mut self, why: &'static str) -> Outcome {
        self.rejected = true;
        Outcome::Refused(why)
    }

    fn note(&mut self, what: &'static str, times: usize) {
        *self.notes.entry(what).or_default() += times;
    }

    fn run(&mut self, command: &Command) -> Outcome {
        use Outcome::*;
        let mut next = self.map().clone();
        match *command {
            Command::Open(id) => {
                assert!(self.session.open_map(id));
                if id == self.open {
                    return Unchanged;
                }
                self.opened(id);
                Changed
            }
            Command::AddMap => {
                self.last_map += 1;
                let id = MapId(self.last_map);
                assert_eq!(self.session.add_map(" Added ").unwrap(), id);
                let empty = Authored {
                    outer_walls: true,
                    ..Authored::read(&Dungeon::default())
                };
                let history = MapHistory::new("Added", empty, [0; 3], false);
                self.maps.insert(id, history);
                self.maps_changed = true;
                Changed
            }
            Command::DeleteMap(id) => {
                let deleted = self.session.delete_map(id);
                assert_eq!(deleted, self.maps.len() > 1);
                if !deleted {
                    return Refused("the last map");
                }
                self.maps.remove(&id);
                self.maps_changed = true;
                if id == self.open {
                    let first = *self.maps.keys().next().unwrap();
                    self.opened(first);
                }
                Changed
            }
            Command::RenameMap(id, name) => {
                let renamed = self.session.rename_map(id, name);
                let map = self.maps.get_mut(&id).unwrap();
                assert_eq!(renamed, !name.trim().is_empty() && name.trim() != map.name);
                if name.trim().is_empty() {
                    return Refused("no name");
                }
                if !renamed {
                    return Unchanged;
                }
                map.name = name.trim().into();
                self.maps_changed = true;
                Changed
            }
            Command::Level(level) => {
                self.go_to(level);
                Unchanged
            }
            Command::Press(drag) => {
                self.go_to(drag.level);
                self.session.tool = drag.brush;
                self.session.brush_shape = BrushShape::Rectangle;
                let ramps = drag.finish == Finish::Ramp;
                self.session.set_smooth_paint_default(ramps);
                self.session.begin_stroke(point(drag.area.min));
                self.session.extend_stroke(point(drag.area.max));
                self.drag = Some(drag).filter(|drag| editable(drag.level));
                // The hint while the button is still down.
                let paint = self.drag.filter(|drag| drag.brush == Tool::Floor);
                let refusal = paint.map(|drag| next.paint(drag.area, drag.level, drag.finish));
                let warned = match refusal {
                    Some(Err(Refusal::Ambiguous((x, z, _)))) => {
                        let level = elevation(drag.level);
                        Some(EditError::AmbiguousFloorReplacement(Cell { x, z, level }))
                    }
                    _ => None,
                };
                assert_eq!(self.session.stroke_refusal(), warned);
                Unchanged
            }
            Command::Release => {
                let said = self.session.finish_stroke();
                match self.drag.take() {
                    Some(drag) => self.release(drag, said),
                    None => {
                        assert_eq!(said, Ok(false));
                        Unchanged
                    }
                }
            }
            Command::Cancel => {
                self.session.cancel_stroke();
                self.drag.take().map_or(Unchanged, |_| Dropped)
            }
            Command::Fill { seed, mode, finish } => {
                self.go_to(seed.2);
                self.session.fill_mode = mode;
                self.session
                    .set_smooth_paint_default(finish == Finish::Ramp);
                self.drag = None;
                let said = self.session.fill(point((seed.0, seed.1)));
                if !editable(seed.2) {
                    assert!(matches!(said, Err(FillError::Elevation)), "{said:?}");
                    return Refused("read-only elevation");
                }
                let Some(walls) = next.fill(seed, mode, finish) else {
                    assert!(matches!(said, Err(FillError::Unenclosed)), "{said:?}");
                    return Refused("no pocket");
                };
                let grew = next.floors.len() > self.map().floors.len();
                self.note("pockets filled", usize::from(grew));
                let painted = grew && next.finishes != self.map().finishes;
                self.note("finishes filled", usize::from(painted));
                self.note("walls opened to a pocket", walls.opened);
                let used = self.here().used[1];
                let outcome = self.edit(next, &[], Ok(said.unwrap()));
                self.walls_in_order(used, "walls after a Fill that erases");
                outcome
            }
            Command::WallHeight(id, mm) => {
                let said = self.session.set_wall_height(id, mm);
                if id != self.open {
                    assert_eq!(said, Ok(false), "a height for a map that isn't open");
                    return Refused("not the open map");
                }
                // Doors are 2.2 m and need a lintel.
                if mm == 2_000 {
                    let invalid = matches!(
                        said,
                        Err(MapEditError::Edit(EditError::InvalidDimensions(_)))
                    );
                    assert!(invalid, "{said:?}");
                    return Refused("too low");
                }
                next.dimensions.wall_height_mm = mm;
                self.edit(next, &[], said)
            }
            Command::OuterWalls(on) => {
                let said = self.session.set_exterior_walls(on);
                next.outer_walls = on;
                self.edit(next, &[], said)
            }
            Command::Start(id) => {
                let said = self.session.set_start(NodeId(id));
                if next.place(id).is_none() {
                    assert_eq!(said, refused(EditError::MissingNode(NodeId(id))));
                    return self.refuse("no such floor");
                }
                if next.start.is_none_or(|(start, _)| start != id) {
                    next.start = Some((id, Side::North));
                }
                self.edit(next, &[], said)
            }
            Command::Facing(id, facing) => {
                let said = self.session.set_start_facing(NodeId(id), facing);
                if next.start.is_none_or(|(start, _)| start != id) {
                    assert_eq!(said, refused(EditError::NotStart(NodeId(id))));
                    return self.refuse("not the Start");
                }
                next.start = Some((id, facing));
                self.edit(next, &[], said)
            }
            Command::Smooth(id, on) => {
                let said = self.session.set_smooth_uphill(NodeId(id), on);
                let Some(at) = next.place(id) else {
                    assert_eq!(said, Ok(false), "nothing to change");
                    return Refused("no such floor");
                };
                // Only the sides that go up. A ramp request from an older file stays.
                let up = next.neighbors(at).filter(|to| to.2 > at.2);
                let up: Vec<_> = up.map(|to| pair(at, to)).collect();
                let finish = if on { Finish::Ramp } else { Finish::Step };
                next.finishes
                    .extend(up.into_iter().map(|pair| (pair, finish)));
                if !editable(self.level) || !editable(at.2) {
                    assert_eq!(said, Ok(false), "read-only");
                    let kept = editable(self.level) && next.finishes != self.map().finishes;
                    self.note("finishes kept on a read-only floor", usize::from(kept));
                    return Refused("read-only elevation");
                }
                self.edit(next, &[], said)
            }
            Command::Copy(picked) => {
                let copied = self.session.copy(&picked.selection());
                let clip = Clip::of(&next, &next.found(picked, self.level));
                assert_eq!(copied, clip.is_some());
                if clip.is_none() {
                    return Refused("nothing there");
                }
                self.clip = clip;
                Unchanged
            }
            Command::Turn { mirror } => {
                let turned = if mirror {
                    self.session.mirror_clipboard()
                } else {
                    self.session.rotate_clipboard()
                };
                assert_eq!(turned, self.clip.is_some());
                let Some(clip) = &self.clip else {
                    return Refused("nothing copied");
                };
                self.clip = Some(clip.turned(mirror));
                Unchanged
            }
            Command::Paste((x, z)) => {
                let shown = self.session.placement((x.into(), z.into()));
                let said = self.session.paste((x.into(), z.into()));
                self.drag = None;
                let Some(clip) = self.clip.clone() else {
                    assert_eq!(said, Err(PasteError::Empty));
                    return Refused("nothing copied");
                };
                if next.paste(&clip, (x, z), self.level).is_none() {
                    assert!(matches!(said, Err(PasteError::Blocked(_))), "{said:?}");
                    return Refused("no room");
                }
                let level = self.level;
                let place = |at: Place| (x + at.0, z + at.1, level + at.2);
                let portals = clip.portals.iter().map(|&(a, b)| (place(a), place(b)));
                let portals: Vec<_> = portals.collect();
                self.note("portals pasted", portals.len());
                if clip.turned {
                    let apart = portals.iter().filter(|(from, to)| from != to);
                    self.note("turned portals pasted", apart.count());
                    self.note("turned finishes pasted", clip.finishes.len());
                }
                self.note("finishes pasted", clip.finishes.len());
                let requests = clip.floors.iter().filter(|(_, smooth)| *smooth);
                self.note("older ramp requests pasted", requests.count());
                let placed = |line: Line| {
                    let (x, z, level) = place((line.x, line.z, line.level));
                    Line {
                        x,
                        z,
                        level,
                        ..line
                    }
                };
                let sides = clip.sides.iter().map(|&(line, kind)| (placed(line), kind));
                let left_out = sides
                    .clone()
                    .filter(|(line, kind)| next.sides[line].1 != *kind);
                self.note("walls left out at a door or an opening", left_out.count());
                // The preview shows what will be there, and whether it's there already.
                let expected = sides.map(|(line, _)| {
                    let there = self.map().sides.contains_key(&line);
                    let state = [SideState::New, SideState::Kept][usize::from(there)];
                    (line, (next.sides[&line].1, state))
                });
                let shown = shown.unwrap().boundaries.into_iter();
                let shown =
                    shown.map(|(edge, kind, state)| (Line::read(edge), (Kind::read(kind), state)));
                let expected: BTreeMap<_, _> = expected.collect();
                assert_eq!(shown.collect::<BTreeMap<_, _>>(), expected);
                self.edit(next, &portals, Ok(said.unwrap()))
            }
            Command::Ask(picked) => {
                let found = next.found(picked, self.level);
                let plan = self.session.removal(&picked.selection());
                assert_eq!(plan.is_none(), found.is_empty());
                self.asked = plan.map(|plan| {
                    let sizes = (found.floors.len(), found.sides.len());
                    assert_eq!((plan.floors, plan.boundaries), sizes);
                    assert_eq!(plan.editable(), found.editable());
                    for cut in [false, true] {
                        let losses = next.losses(&found, picked, cut);
                        assert_eq!(plan.losses(cut), losses, "what else goes, cut: {cut}");
                    }
                    Asked {
                        plan,
                        picked,
                        found,
                        map: self.open,
                        revision: self.here().now.revision,
                    }
                });
                if self.asked.is_none() {
                    return Refused("nothing there");
                }
                Unchanged
            }
            Command::Confirm { cut } => {
                let asked = self.asked.take().expect("a question");
                let said = if cut {
                    self.session.cut(&asked.picked.selection(), &asked.plan)
                } else {
                    self.session.remove(&asked.plan)
                };
                if (asked.map, asked.revision) != (self.open, self.here().now.revision) {
                    // The answer was about something else. Only maps that nobody has changed
                    // yet have the same revision.
                    if asked.revision == self.here().now.revision {
                        self.note("same revision of another map", 1);
                    }
                    assert_eq!(said, Err(RemoveError::Stale));
                    return Refused("old question");
                }
                if !asked.found.editable() {
                    assert_eq!(said, Err(RemoveError::NotEditable));
                    return Refused("read-only elevation");
                }
                if cut && next.found(asked.picked, self.level) != asked.found {
                    // The selection now takes another elevation than the one asked about.
                    assert_eq!(said, Err(RemoveError::Stale));
                    return Refused("other elevation");
                }
                self.drag = None;
                if cut {
                    self.clip = Clip::of(&next, &asked.found);
                    let clip = self.clip.as_ref().unwrap();
                    let (portals, finishes) = (clip.portals.len(), clip.finishes.len());
                    self.note("portals cut", portals);
                    self.note("finishes cut", finishes);
                }
                let walls = next.remove(&asked.found);
                self.note("picked sides left open", walls.left_open);
                let used = self.here().used[1];
                let outcome = self.edit(next, &[], Ok(said.unwrap()));
                self.walls_in_order(
                    used,
                    ["walls after Delete", "walls after Cut"][usize::from(cut)],
                );
                outcome
            }
            Command::Undo | Command::Redo => self.travel(matches!(command, Command::Undo)),
            Command::Save => {
                self.session.save().unwrap();
                for map in self.maps.values_mut() {
                    map.saved = Some((map.now.map.clone(), map.used));
                }
                self.maps_changed = false;
                Unchanged
            }
        }
    }

    fn release(&mut self, drag: Drag, said: Result<bool, MapEditError>) -> Outcome {
        let mut next = self.map().clone();
        match next.draw(drag) {
            Ok(None) => {}
            Ok(Some(moved)) => {
                let map = self.map();
                let repainted = next.floors == map.floors && next.finishes != map.finishes;
                self.note("only finishes painted", usize::from(repainted));
                self.note("finishes moved apart", moved.apart);
                self.note("no finish beside a stack", moved.choices);
                self.note("floors moved", moved.floors);
                self.note("sides moved", moved.sides);
                self.note("sides left", moved.left);
                self.note("walls that met a door or an opening", moved.gave_way[0]);
                self.note("walls that met a lower number", moved.gave_way[1]);
                self.note("walls opened", moved.walls.opened);
                self.note("walls opened to a stack", moved.walls.stacked);
            }
            Err(Refusal::Ambiguous((x, z, _))) => {
                let level = elevation(drag.level);
                let at = Cell { x, z, level };
                assert_eq!(said, refused(EditError::AmbiguousFloorReplacement(at)));
                return self.refuse("several floors near");
            }
            Err(Refusal::SideTaken(lines)) => {
                let Err(MapEditError::Edit(EditError::EdgeOccupied(edge))) = said else {
                    panic!("{said:?}, not one of {lines:?} taken");
                };
                let named = Line::read(edge);
                assert!(lines.contains(&named), "{named:?} is free");
                return self.refuse("side taken");
            }
        }
        let used = self.here().used[1];
        let outcome = self.edit(next, &[], said);
        match drag.brush {
            Tool::Floor => self.walls_in_order(used, "walls around a painted floor"),
            Tool::Erase => self.walls_in_order(used, "walls after Erase"),
            _ => {}
        }
        outcome
    }

    fn travel(&mut self, undo: bool) -> Outcome {
        let moved = if undo {
            self.session.undo()
        } else {
            self.session.redo()
        };
        let here = self.maps.get_mut(&self.open).unwrap();
        let (from, to) = if undo {
            (&mut here.past, &mut here.future)
        } else {
            (&mut here.future, &mut here.past)
        };
        if self.drag.take().is_some() {
            assert!(!moved);
            return Outcome::Dropped;
        }
        let frame = from.pop();
        assert_eq!(moved, frame.is_some());
        let Some(frame) = frame else {
            return Outcome::Unchanged;
        };
        let old = std::mem::replace(&mut here.now, frame);
        let finishes = old.map.finishes != here.now.map.finishes;
        to.push(old);
        self.rejected = false;
        let what = if undo {
            "finishes undone"
        } else {
            "finishes redone"
        };
        self.note(what, usize::from(finishes));
        Outcome::Changed
    }

    /// Opening a map goes to the elevation of its Start, or of its first floor.
    fn opened(&mut self, id: MapId) {
        self.open = id;
        self.drag = None;
        self.rejected = false;
        let map = self.map();
        let first = map.floors.iter().min_by_key(|(_, floor)| floor.0);
        let start = map.start.and_then(|(floor, _)| map.place(floor));
        self.level = start.or(first.map(|(&at, _)| at)).map_or(0, |at| at.2);
    }

    fn compare(&self) {
        let session = &self.session;
        assert_eq!(session.map_id(), self.open, "open map");
        assert_eq!(session.elevation.tenths(), self.level, "elevation");
        assert_eq!(session.stroke().is_some(), self.drag.is_some(), "drag");
        assert_eq!(session.rejection().is_some(), self.rejected, "refusal");
        assert_eq!(session.clipboard().is_some(), self.clip.is_some());
        let unsaved = self.maps_changed || self.maps.values().any(MapHistory::unsaved);
        assert_eq!(session.unsaved(), unsaved, "unsaved");
        let maps = session.project().maps();
        assert!(maps.keys().eq(self.maps.keys()), "maps in the project");
        for (&id, expected) in &self.maps {
            let game = &maps[&id];
            let map = game.dungeon();
            assert_eq!(game.name, expected.name);
            assert_eq!(Authored::read(map), expected.now.map, "map {}", id.0);
            assert_eq!(used(map), expected.used, "map {}: used IDs", id.0);
            let revision = session.map_revision(id);
            assert_eq!(revision, expected.now.revision, "map {}: revision", id.0);
            let history = (game.can_undo(), game.can_redo());
            let kept = (!expected.past.is_empty(), !expected.future.is_empty());
            assert_eq!(history, kept, "map {}: Undo and Redo", id.0);
        }
    }

    /// Undo each map to its oldest step and Redo to its newest, checking every step.
    fn walk_histories(&mut self) {
        for id in self.maps.keys().copied().collect::<Vec<_>>() {
            self.run(&Command::Open(id));
            self.run(&Command::Cancel);
            for command in [Command::Undo, Command::Redo] {
                while self.run(&command) == Outcome::Changed {
                    self.compare();
                }
                self.compare();
            }
        }
    }
}

/// Names the history and the step when an assertion fails.
struct Context<'a>(u64, usize, &'a str);

impl Drop for Context<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("seed {}, step {}, {}", self.0, self.1, self.2);
        }
    }
}

/// How often things happened.
#[derive(Debug, Default)]
struct Seen {
    /// By command, or by brush for the end of a drag: see [`EVERY`].
    outcomes: BTreeMap<String, usize>,
    notes: BTreeMap<&'static str, usize>,
    /// Steps with this many maps.
    maps: BTreeMap<usize, usize>,
}

fn replay(seed: u64, length: usize, steady: bool) -> Seen {
    let mut seen = Seen::default();
    let mut random = Random(seed);
    let mut editor = Editor::new(&mut random, steady);
    editor.compare();
    // An answer on another map, before either has changed.
    let everything = Picked {
        area: EVERYWHERE,
        levels: Some((0, 120)),
        floors: true,
        sides: true,
    };
    let first = [
        Command::Ask(everything),
        Command::Open(MapId(2)),
        Command::Confirm { cut: false },
    ];
    let mut first = first.into_iter();
    for step in 0..length {
        let command = first.next().unwrap_or_else(|| editor.next(&mut random));
        let written = format!("{command:?}");
        let _context = Context(seed, step, &written);
        let name = match (&command, editor.drag) {
            (Command::Release, Some(drag)) => format!("{:?}", drag.brush),
            (Command::Fill { mode, .. }, _) => format!("Fill {mode:?}"),
            (Command::Turn { mirror: true }, _) => "Mirror".into(),
            (Command::Confirm { cut: true }, _) => "Cut".into(),
            (Command::Confirm { cut: false }, _) => "Remove".into(),
            _ => written.split(['(', ' ']).next().unwrap().into(),
        };
        let outcome = editor.run(&command);
        editor.compare();
        if step % 16 == 0 {
            let map = editor.session.map().dungeon();
            assert_eq!(editor.session.compiled(), &map.compile(), "shown map");
        }
        let what = match outcome {
            Outcome::Changed => "changed",
            Outcome::Unchanged => "unchanged",
            Outcome::Dropped => "only a drag is gone",
            Outcome::Refused(why) => why,
        };
        *seen.outcomes.entry(format!("{name}: {what}")).or_default() += 1;
        *seen.maps.entry(editor.maps.len()).or_default() += 1;
    }
    let _context = Context(seed, length, "walking the histories");
    editor.walk_histories();
    seen.notes = editor.notes;
    seen
}

/// All of them, on every core, and what came up.
fn replay_all(seeds: std::ops::Range<u64>, length: usize, steady: fn(u64) -> bool) -> Seen {
    let next = AtomicU64::new(seeds.start);
    let some = || {
        let mut all = Vec::new();
        loop {
            let seed = next.fetch_add(1, Ordering::Relaxed);
            if !seeds.contains(&seed) {
                return all;
            }
            all.push(replay(seed, length, steady(seed)));
        }
    };
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let all: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..cores).map(|_| scope.spawn(some)).collect();
        let threads = threads.into_iter();
        threads
            .flat_map(|thread| thread.join().expect("see the panic above"))
            .collect()
    });
    let mut seen = Seen::default();
    for one in all {
        for (what, times) in one.outcomes {
            *seen.outcomes.entry(what).or_default() += times;
        }
        for (what, times) in one.notes {
            *seen.notes.entry(what).or_default() += times;
        }
        for (maps, times) in one.maps {
            *seen.maps.entry(maps).or_default() += times;
        }
    }
    seen
}

/// Everything that the reference tells apart. The test fails when one never comes up, and when
/// something else does.
const EVERY: &str = "
Floor: changed | unchanged | several floors near | side taken
Erase: changed | unchanged
Wall: changed | unchanged
Door: changed | unchanged
Opening: changed | unchanged
Clear: changed | unchanged
Press: unchanged
Release: unchanged
Cancel: only a drag is gone | unchanged
Fill Contiguous: changed | no pocket | read-only elevation
Fill BoundaryAware: changed | no pocket | read-only elevation
Fill AllMatching: changed | no pocket | read-only elevation
Copy: unchanged | nothing there
Turn: unchanged | nothing copied
Mirror: unchanged | nothing copied
Paste: changed | unchanged | no room | nothing copied
Ask: unchanged | nothing there
Remove: changed | old question | read-only elevation
Cut: changed | old question | other elevation | read-only elevation
WallHeight: changed | unchanged | not the open map | too low
OuterWalls: changed | unchanged
Smooth: changed | unchanged | no such floor | read-only elevation
Start: changed | unchanged | no such floor
Facing: changed | unchanged | not the Start
Undo: changed | unchanged | only a drag is gone
Redo: changed | unchanged | only a drag is gone
Save: unchanged
Open: changed | unchanged
AddMap: changed
RenameMap: changed | unchanged | no name
DeleteMap: changed | the last map
Level: unchanged
";

fn everything_came_up(seen: &Seen) {
    println!("{seen:?}");
    let every = EVERY.trim().lines().flat_map(|line| {
        let (name, outcomes) = line.split_once(": ").unwrap();
        outcomes
            .split(" | ")
            .map(move |what| format!("{name}: {what}"))
    });
    let every: BTreeSet<_> = every.collect();
    let came_up = seen.outcomes.keys().cloned().collect();
    let differ: Vec<_> = every.symmetric_difference(&came_up).collect();
    assert!(differ.is_empty(), "never, or not in the list: {differ:?}");
    assert!(seen.maps.keys().copied().eq(1..=5), "{:?}", seen.maps);
    for rare in [
        "floors moved",
        "sides moved",
        "sides left",
        "pockets filled",
        "portals pasted",
        "turned portals pasted",
        "portals cut",
        "same revision of another map",
        "oldest steps dropped",
        "only finishes painted",
        "finishes moved apart",
        "no finish beside a stack",
        "Ramps turned into Steps",
        "Steps turned into Ramps",
        "finishes gone with a floor",
        "finishes filled",
        "finishes pasted",
        "turned finishes pasted",
        "older ramp requests pasted",
        "finishes cut",
        "finishes undone",
        "finishes redone",
        "finishes kept on a read-only floor",
        "walls that met a door or an opening",
        "walls that met a lower number",
        "walls opened",
        "walls opened to a stack",
        "walls around a painted floor",
        "walls after Erase",
        "walls after a Fill that erases",
        "walls opened to a pocket",
        "walls after Delete",
        "walls after Cut",
        "picked sides left open",
        "walls left out at a door or an opening",
    ] {
        assert!(seen.notes[rare] > 0, "{rare}");
    }
}

#[test]
fn mixed_edits_on_several_maps_follow_the_rules_at_every_step() {
    everything_came_up(&replay_all(161..251, 300, |seed| seed == 161));
}

#[test]
#[ignore = "takes a minute in release: the same with many more histories"]
fn many_more_mixed_histories() {
    everything_came_up(&replay_all(1_000..4_000, 400, |seed| seed % 16 == 0));
}
