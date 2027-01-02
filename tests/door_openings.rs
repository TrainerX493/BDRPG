//! A door's opening counts from the highest floor joined through the door (owner decision,
//! 2026-12-28, "Count from higher tile"), whichever tile the door is painted on. The jambs
//! start at the painted tile, and raising the opening only moves the bottom of the bar.
//! A ceiling can also shorten the entire frame (#449), so the resulting frame
//! is never in the way where the old nominal frame wasn't before.
#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Finish, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{Block, CompiledMap, FollowError, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use std::collections::{BTreeMap, BTreeSet};

#[path = "../fixtures/explicit_perimeter.rs"]
mod explicit_perimeter;

const LOW: NodeId = NodeId(4);
const HIGH: NodeId = NodeId(9);
/// Painted on the lower tile, and on the higher one.
const LOWER_DOOR: BoundaryId = BoundaryId(31);
const UPPER_DOOR: BoundaryId = BoundaryId(17);

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

fn door(at: NodeId, side: Side, id: BoundaryId) -> Edit {
    boundary(at, side, id, BoundaryKind::Door)
}

fn boundary(at: NodeId, side: Side, id: BoundaryId, kind: BoundaryKind) -> Edit {
    Edit::SetBoundary(at, side, Boundary { id, kind })
}

/// Two tiles, the higher one `side` of the lower one.
fn step(ticks: i32, side: Side) -> Dungeon {
    let low = cell(3, -2, 5);
    let high = Cell {
        level: Elevation::from_tenths(5 + ticks).unwrap(),
        ..low.neighbor(side).unwrap()
    };
    Dungeon::default()
        .edited(&[Edit::Paint(LOW, low), Edit::Paint(HIGH, high)])
        .unwrap()
}

fn verdicts(map: &CompiledMap) -> [Option<Traversal>; 2] {
    [(LOW, HIGH), (HIGH, LOW)].map(|(a, b)| map.traversal(LinkId::Neighbor(a, b)).copied())
}

const OPEN: [Option<Traversal>; 2] = [Some(Traversal::Walk); 2];

fn blocked_by(map: &Dungeon, at: NodeId, side: Side, id: BoundaryId) -> [Option<Traversal>; 2] {
    let edge = map.floors()[&at].edge(side);
    [Some(Traversal::Blocked(Obstruction::AuthoredBoundary(edge, id))); 2]
}

fn blocks(map: &CompiledMap, edge: Edge) -> &[Block] {
    let plan = map.boundaries().iter().find(|plan| plan.edge == edge);
    &plan.unwrap().blocks
}

/// Two jambs, and a bar over the opening if there is room for one under the frame's top.
/// Worked out from the description, in half millimeters and tenths of a millimeter.
fn height_mm10(dims: Dimensions, level: Elevation, mm: u32) -> i64 {
    i64::from(level.tenths()) * i64::from(dims.elevation_mm) + i64::from(mm) * 10
}

fn frame(edge: Edge, dims: Dimensions, opening: Elevation) -> Vec<Block> {
    frame_with_top(
        edge,
        dims,
        opening,
        height_mm10(dims, edge.level(), dims.wall_height_mm),
    )
}

fn frame_with_top(edge: Edge, dims: Dimensions, opening: Elevation, top: i64) -> Vec<Block> {
    let [[x, z], [end_x, _]] = edge.endpoints();
    let along = if x == end_x { 2 } else { 0 };
    let cell = i64::from(dims.cell_mm) * 2;
    let height = |level, mm| height_mm10(dims, level, mm);
    let part = |from: i64, to: i64, bottom: i64| {
        let (mut min, mut max) = ([x * cell, bottom, z * cell], [x * cell, top, z * cell]);
        min[along] += from;
        max[along] += to;
        min[2 - along] -= i64::from(dims.wall_thickness_mm);
        max[2 - along] += i64::from(dims.wall_thickness_mm);
        let meters = |[x, y, z]: [i64; 3]| [x as f64 / 2e3, y as f64 / 1e4, z as f64 / 2e3];
        Block {
            min: meters(min),
            max: meters(max),
        }
    };
    let jamb = i64::from(dims.cell_mm - dims.door_width_mm);
    let floor = height(edge.level(), 0);
    let mut parts = vec![part(0, jamb, floor), part(cell - jamb, cell, floor)];
    let bar = height(opening, dims.door_height_mm);
    if bar < top {
        parts.push(part(jamb, cell - jamb, bar));
    }
    parts
}

/// A ceiling oracle over the authored ordinary records, independent of the
/// production column index and compiled geometry. Compare complete lines, not
/// a guessed "owner" derived from the boundary's ID.
fn ceiling_top(dungeon: &Dungeon, edge: Edge) -> i64 {
    let dims = dungeon.dimensions();
    let ends = edge.endpoints();
    let base = edge.level();
    let support: BTreeSet<_> = dungeon
        .floors()
        .iter()
        .filter(|(_, c)| c.level == base)
        .map(|(_, c)| (c.x, c.z))
        .collect();
    let incident = |c: Cell| {
        let (x, z) = (i64::from(c.x), i64::from(c.z));
        [
            [[x, z], [x + 1, z]],
            [[x, z + 1], [x + 1, z + 1]],
            [[x, z], [x, z + 1]],
            [[x + 1, z], [x + 1, z + 1]],
        ]
        .contains(&ends)
    };
    dungeon
        .floors()
        .iter()
        .map(|(_, &c)| c)
        .filter(|&c| incident(c))
        .filter(|c| {
            let skip = if support.contains(&(c.x, c.z)) { 0 } else { 70 };
            c.level.tenths() > base.tenths() + skip
        })
        .map(|c| height_mm10(dims, c.level, 0))
        .fold(height_mm10(dims, base, dims.wall_height_mm), i64::min)
}

/// Independently derive the highest joined floor from authored incidence,
/// admission limit and both facing records, not compiled blocks or links.
fn highest_joined(dungeon: &Dungeon, edge: Edge, limit_mm: u32) -> Elevation {
    let dims = dungeon.dimensions();
    let wall = |at: Edge| {
        dungeon
            .boundaries()
            .get(&at)
            .is_some_and(|b| b.kind == BoundaryKind::Wall)
    };
    let within = |from: Cell, to: Cell| {
        i64::from(from.level.tenths().abs_diff(to.level.tenths())) * i64::from(dims.elevation_mm)
            <= i64::from(limit_mm) * 10
    };
    let mut highest = edge.level();
    for (_, &from) in dungeon.floors().iter() {
        for side in Side::ALL {
            if from.edge(side) != edge || wall(edge) {
                continue;
            }
            let Some(across) = from.neighbor(side) else {
                continue;
            };
            for (_, &to) in dungeon.floors().iter() {
                if (to.x, to.z) == (across.x, across.z)
                    && within(from, to)
                    && !wall(to.edge(side.opposite()))
                {
                    highest = highest.max(to.level);
                }
            }
        }
    }
    highest
}

/// Recover the highest actually linked floor separately from authored and
/// geometry expectations (the original randomized test's link observation).
fn observed_joined(map: &CompiledMap) -> BTreeMap<Edge, Elevation> {
    let mut joined = BTreeMap::<Edge, Elevation>::new();
    for link in map.links().values() {
        let [from, to] = [link.from, link.to].map(|id| map.floors()[&id]);
        let flat = Cell {
            level: from.level,
            ..to
        };
        let side = Side::ALL
            .into_iter()
            .find(|&s| from.neighbor(s) == Some(flat))
            .expect("these fixtures contain only ordinary neighbor links");
        for edge in [from.edge(side), to.edge(side.opposite())] {
            let highest = joined.entry(edge).or_insert(from.level);
            *highest = (*highest).max(from.level).max(to.level);
        }
    }
    joined
}

fn same(a: &[Block], b: &[Block]) -> bool {
    let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9);
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| near(a.min, b.min) && near(a.max, b.max))
}

#[test]
fn a_door_on_either_tile_is_open_on_every_step_a_player_can_walk() {
    for side in Side::ALL {
        let doors = [
            door(LOW, side, LOWER_DOOR),
            door(HIGH, side.opposite(), UPPER_DOOR),
        ];
        for (painted, gate) in [
            (&doors[..1], LOWER_DOOR),
            (&doors[1..], UPPER_DOOR),
            (&doors[..], LOWER_DOOR),
        ] {
            for ticks in 1..=71 {
                for finish in [Finish::Step, Finish::Ramp] {
                    let what = format!(
                        "{side:?}, {gate:?} of {}, {ticks} {finish:?}",
                        painted.len()
                    );
                    let mut edits = painted.to_vec();
                    edits.push(Edit::SetFinish(LOW, HIGH, finish));
                    let map = step(ticks, side).edited(&edits).unwrap().compile();
                    if ticks == 71 {
                        assert!(map.links().is_empty(), "{what}");
                        continue;
                    }
                    assert_eq!(map.ramps().len(), usize::from(finish == Finish::Ramp));
                    assert_eq!(verdicts(&map), OPEN, "{what}");
                    for (from, to) in [(LOW, HIGH), (HIGH, LOW)] {
                        let link = LinkId::Neighbor(from, to);
                        assert_eq!(map.links()[&link].travel, Travel::Door(gate), "{what}");
                        let mut player = map.try_preview_at(from).unwrap();
                        assert_eq!(player.try_follow(link, |_| true), Ok(()), "{what}");
                        assert_eq!(player.current(), to);
                    }
                }
            }
        }
    }
}

#[test]
fn the_opening_must_be_as_tall_as_the_body_over_the_higher_floor() {
    for side in Side::ALL {
        let doors = [
            door(LOW, side, LOWER_DOOR),
            door(HIGH, side.opposite(), UPPER_DOOR),
        ];
        // 0.47 leaves a bar of 25 mm over the lower tile's door.
        for ticks in [1, 20, 47] {
            for (painted, at, face, id) in [
                (&doors[..1], LOW, side, LOWER_DOOR),
                (&doors[1..], HIGH, side.opposite(), UPPER_DOOR),
            ] {
                let map = step(ticks, side).edited(painted).unwrap();
                let shut = blocked_by(&map, at, face, id);
                for (door_height_mm, expected) in [(1800, OPEN), (1799, shut)] {
                    let compiled = map
                        .edited(&[Edit::SetDimensions(Dimensions {
                            door_height_mm,
                            ..Dimensions::default()
                        })])
                        .unwrap()
                        .compile();
                    let what = format!("{side:?}, {ticks} ticks, {id:?}, {door_height_mm} mm");
                    assert_eq!(verdicts(&compiled), expected, "{what}");
                    assert_eq!(blocks(&compiled, map.floors()[&at].edge(face)).len(), 3);
                }
            }
        }
    }
}

#[test]
fn only_the_bars_bottom_rises_and_a_bar_without_height_is_left_out() {
    let dims = Dimensions::default();
    for side in Side::ALL {
        for ticks in 1..=71 {
            for finish in [Finish::Step, Finish::Ramp] {
                let map = step(ticks, side)
                    .edited(&[
                        door(LOW, side, LOWER_DOOR),
                        door(HIGH, side.opposite(), UPPER_DOOR),
                        Edit::SetFinish(LOW, HIGH, finish),
                    ])
                    .unwrap();
                let compiled = map.compile();
                let [low, high] = [LOW, HIGH].map(|id| map.floors()[&id]);
                let lower = blocks(&compiled, low.edge(side));
                let upper = blocks(&compiled, high.edge(side.opposite()));
                let base = dims.height(low.level);
                let rise = f64::from(ticks) * 0.025;
                // The doorway is 0.8 m lower than the wall, which is 0.32 at 2.5 m per 1.0.
                // The 71-tick opposite floor is instead a ceiling, so it also leaves no bar.
                let opening = if ticks == 71 { low.level } else { high.level };
                let cap = if ticks == 71 { base + rise } else { base + 3. };
                let cap_mm10 = if ticks == 71 {
                    height_mm10(dims, high.level, 0)
                } else {
                    height_mm10(dims, low.level, dims.wall_height_mm)
                };
                let joined = observed_joined(&compiled);
                assert_eq!(
                    joined.get(&low.edge(side)).copied().unwrap_or(low.level),
                    opening,
                    "{ticks}"
                );
                assert!(
                    same(
                        lower,
                        &frame_with_top(low.edge(side), dims, opening, cap_mm10)
                    ),
                    "{ticks}"
                );
                assert_eq!(lower.len(), if ticks >= 32 { 2 } else { 3 });
                for jamb in &lower[..2] {
                    assert!((jamb.min[1] - base).abs() < 1e-9);
                    assert!((jamb.max[1] - cap).abs() < 1e-9);
                }
                if let Some(bar) = lower.get(2) {
                    let floor = base + rise;
                    assert!((bar.min[1] - (floor + 2.2)).abs() < 1e-9, "{ticks}");
                    assert!((bar.max[1] - cap).abs() < 1e-9);
                    assert!(bar.min[1] < bar.max[1]);
                }
                let own = frame(high.edge(side.opposite()), dims, high.level);
                assert!(same(upper, &own), "{ticks}");
            }
        }
    }
}

/// The floors that count are the ones that the compiled links join through the door.
#[test]
fn an_opening_follows_the_highest_linked_floor_only() {
    let dims = Dimensions::default();
    let east = |ticks| cell(1, 0, ticks);
    let edge = cell(0, 0, 0).edge(Side::East);
    let map = |edits: &[Edit]| {
        let painted = [
            Edit::Paint(LOW, cell(0, 0, 0)),
            door(LOW, Side::East, LOWER_DOOR),
        ];
        let edits = [&painted, edits].concat();
        Dungeon::default().edited(&edits).unwrap()
    };
    let wall = |id| {
        boundary(
            NodeId(id),
            Side::West,
            BoundaryId(50 + id),
            BoundaryKind::Wall,
        )
    };
    let paint = |id, ticks| Edit::Paint(NodeId(id), east(ticks));
    // The last column is the exact ceiling top in saved ticks; 120 is nominal
    // with these dimensions. Graph admission limits do not change this cap.
    for (edits, limit, opening, cap) in [
        (vec![], 1750, 0, 120),
        (vec![paint(20, 0)], 1750, 0, 120),
        (vec![paint(20, -10)], 1750, 0, 120),
        (vec![paint(20, 25)], 1750, 25, 120),
        // Whichever of the two floors has the lower ID.
        (vec![paint(2, 25)], 1750, 25, 120),
        (vec![paint(20, 25), wall(20)], 1750, 0, 120),
        (vec![paint(20, 71)], 1750, 0, 71),
        // Several floors in the column, and the highest one behind a wall or out of reach.
        (
            vec![paint(20, 25), paint(21, 10), paint(22, 0)],
            1750,
            25,
            10,
        ),
        (vec![paint(20, 25), paint(21, 10), wall(20)], 1750, 10, 120),
        (vec![paint(20, 10), paint(21, 90)], 1750, 10, 90),
        // Another limit joins other floors.
        (vec![paint(20, 25), paint(21, 10)], 250, 10, 120),
        (vec![paint(20, 25), paint(21, 10)], 249, 0, 120),
        (vec![paint(20, 31), paint(21, 90)], 2250, 90, 90),
    ] {
        let what = format!("{edits:?} within {limit} mm");
        let authored = map(&edits);
        let compiled = authored.compile_with_ordinary_step_mm(limit);
        let level = Elevation::from_tenths(opening).unwrap();
        let top = height_mm10(dims, Elevation::from_tenths(cap).unwrap(), 0);
        assert_eq!(highest_joined(&authored, edge, limit), level, "{what}");
        assert_eq!(ceiling_top(&authored, edge), top, "{what}");
        assert_eq!(
            observed_joined(&compiled)
                .get(&edge)
                .copied()
                .unwrap_or(edge.level()),
            level,
            "{what}"
        );
        assert!(
            same(
                blocks(&compiled, edge),
                &frame_with_top(edge, dims, level, top)
            ),
            "{what}"
        );
    }

    // A level doorway with a second floor over one of its two tiles, seen from both sides.
    let authored = map(&[paint(20, 0), Edit::Paint(NodeId(21), cell(0, 0, 25))]);
    let compiled = authored.compile();
    let above = Elevation::from_tenths(25).unwrap();
    let top = height_mm10(dims, above, 0);
    assert_eq!(highest_joined(&authored, edge, 1750), above);
    assert_eq!(ceiling_top(&authored, edge), top);
    assert_eq!(observed_joined(&compiled).get(&edge).copied(), Some(above));
    assert!(same(
        blocks(&compiled, edge),
        &frame_with_top(edge, dims, above, top)
    ));
}

#[test]
fn a_walk_upstairs_over_a_raised_opening_stays_open() {
    // The upper floors are 3 m above the lower tiles, just over the frame's top. A frame that
    // moved up as a whole would block the walk between them.
    let upstairs = [NodeId(20), NodeId(21)];
    let map = step(20, Side::East)
        .edited(&[
            door(LOW, Side::East, LOWER_DOOR),
            Edit::Paint(upstairs[0], cell(3, -2, 125)),
            Edit::Paint(upstairs[1], cell(4, -2, 125)),
        ])
        .unwrap()
        .compile();
    assert_eq!(verdicts(&map), OPEN);
    let [a, b] = upstairs;
    for link in [LinkId::Neighbor(a, b), LinkId::Neighbor(b, a)] {
        assert_eq!(map.traversal(link), Some(&Traversal::Walk));
    }
}

/// The known exception. The opening counts from the painted heights, but where ramps go on
/// up around the corner, the body stands higher than the tile it steps onto.
#[test]
fn ramps_around_the_corner_can_still_lift_the_head_into_the_bar() {
    let [corner, end] = [NodeId(20), NodeId(21)];
    // Two level tiles or a plain step, then up to the south and on to the west.
    for (step, at, side) in [
        (0, LOW, Side::East),
        (20, LOW, Side::East),
        (20, HIGH, Side::West),
        (70, HIGH, Side::West),
    ] {
        for (ticks, expected) in [(64, Ok(())), (65, Err(()))] {
            let map = Dungeon::default()
                .edited(&[
                    Edit::Paint(LOW, cell(0, 0, 0)),
                    Edit::Paint(HIGH, cell(1, 0, step)),
                    Edit::Paint(corner, cell(1, 1, step + ticks)),
                    Edit::Paint(end, cell(0, 1, step + 2 * ticks)),
                    door(at, side, LOWER_DOOR),
                    Edit::SetFinish(HIGH, corner, Finish::Ramp),
                    Edit::SetFinish(corner, end, Finish::Ramp),
                ])
                .unwrap();
            let compiled = map.compile();
            assert_eq!(compiled.ramps().len(), 2);
            let edge = map.floors()[&at].edge(side);
            let cause = Obstruction::AuthoredBoundary(edge, LOWER_DOOR);
            for (from, to) in [(LOW, HIGH), (HIGH, LOW)] {
                let mut player = compiled.try_preview_at(from).unwrap();
                assert_eq!(
                    player.try_follow(LinkId::Neighbor(from, to), |_| true),
                    expected.map_err(|()| FollowError::Blocked(cause)),
                    "{step} {ticks}"
                );
            }
            // Without the door the way is open.
            let open = map.edited(&[Edit::ClearBoundary(at, side)]);
            assert_eq!(verdicts(&open.unwrap().compile()), OPEN);
        }
    }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }
}

/// Four by three columns with up to two floors each, many doors, and ramps, walls and
/// openings. Half of the maps also have walls on their outer sides.
fn random_map(random: &mut Random) -> (Dungeon, CompiledMap, u32) {
    let mut edits = vec![Edit::SetDimensions(Dimensions {
        door_height_mm: random.pick(&[2200, 2200, 1800, 2000, 2560, 2900]),
        wall_height_mm: random.pick(&[3000, 3000, 3550]),
        body_width_mm: random.pick(&[500, 500, 1, 1200]),
        elevation_mm: random.pick(&[250, 250, 251, 100]),
        ..Dimensions::default()
    })];
    let outer_walls = random.below(2) == 0;
    let mut sides = Vec::new();
    let mut edges = BTreeSet::new();
    let mut id = 0;
    for column in 0..12 {
        let mut ticks = random.pick(&[0, 0, 0, 1, 10, 16, 20, 31, 32, 45, 60, 64, 70, 80]);
        for _ in 0..random.pick(&[0, 1, 1, 2]) {
            id += 1;
            let at = cell(column % 4, column / 4, ticks);
            edits.push(Edit::Paint(NodeId(id), at));
            edits.push(Edit::SetSmoothUphill(NodeId(id), random.below(3) == 0));
            for side in Side::ALL {
                if random.below(3) == 0 && edges.insert(at.edge(side)) {
                    let kind = match random.below(8) {
                        0 => BoundaryKind::Wall,
                        1 => BoundaryKind::Opening,
                        _ => BoundaryKind::Door,
                    };
                    let number = BoundaryId(edges.len() as u64);
                    sides.push(boundary(NodeId(id), side, number, kind));
                }
            }
            ticks += random.pick(&[20, 45, 72, 100, 120, 140]);
        }
    }
    edits.extend(sides);
    let limit = random.pick(&[None, None, None, Some(600), Some(3_000)]);
    let mut map = Dungeon::default().edited(&edits).unwrap();
    // A few painted ramps, where two floors can have one.
    let floors: Vec<_> = map.floors().keys().copied().collect();
    for id in floors {
        let finish = Edit::PaintFinish(id, Finish::Ramp);
        if random.below(4) == 0 {
            map = map.edited(&[finish]).unwrap();
        }
    }
    if outer_walls {
        let elevation_mm = map.dimensions().elevation_mm;
        let reach = limit.map_or(70, |mm| mm * 10 / elevation_mm);
        map = explicit_perimeter::with_perimeter(&map, reach);
    }
    let compiled = match limit {
        Some(mm) => map.compile_with_ordinary_step_mm(mm),
        None => map.compile(),
    };
    let limit_mm = limit.unwrap_or(map.dimensions().elevation_mm * 70 / 10);
    (map, compiled, limit_mm)
}

/// Whether the body meets this block on a route, with `slack` more room for the block.
fn meets(route: &[[f64; 3]], block: &Block, dims: Dimensions, slack: f64) -> bool {
    let half = f64::from(dims.body_width_mm) / 2000.;
    let below = [half, f64::from(dims.body_height_mm) / 1000., half];
    let above = [half, 0., half];
    let leg = |[from, to]: [[f64; 3]; 2]| {
        let (mut enter, mut exit) = (0_f64, 1_f64);
        for axis in 0..3 {
            let low = block.min[axis] - below[axis] - slack - from[axis];
            let high = block.max[axis] + above[axis] + slack - from[axis];
            let go = to[axis] - from[axis];
            if go.abs() < 1e-12 {
                if low >= 0. || high <= 0. {
                    return false;
                }
            } else {
                enter = enter.max((low / go).min(high / go));
                exit = exit.min((low / go).max(high / go));
            }
        }
        enter < exit
    };
    route.windows(2).any(|pair| leg([pair[0], pair[1]]))
}

/// The new frame is a part of the old one, so a way that a door blocks was blocked before.
/// Other capped walls may change which routes as a whole are clear.
#[test]
fn a_raised_opening_never_closes_a_way() {
    const ORIGINAL_ROUNDS: usize = 1_500;
    const ROUNDS: usize = 7_500;
    let started = std::time::Instant::now();
    let mut random = Random(162);
    let (mut raised, mut gone, mut opened, mut shut, mut on_ramps) = (0, 0, 0, 0, 0);
    let (mut nominal_raised, mut nominal_gone, mut nominal_opened, mut nominal_on_ramps) =
        (0, 0, 0, 0);
    let (mut capped, mut cap_removed_bar) = (0, 0);
    // Keep the original fixed-seed 1,500-map prefix. Shortened frames
    // legitimately leave fewer blocked doors; sample further to retain the
    // same absolute encounter coverage, rather than lowering its floors.
    for round in 0..ROUNDS {
        let (authored, map, limit_mm) = random_map(&mut random);
        let dims = map.dimensions();
        let joined = observed_joined(&map);
        // Each door's frame now, and as it was.
        let mut doors = BTreeMap::new();
        for plan in map.boundaries() {
            if plan.boundary.kind != BoundaryKind::Door {
                continue;
            }
            let opening = highest_joined(&authored, plan.edge, limit_mm);
            assert_eq!(
                joined.get(&plan.edge).copied().unwrap_or(plan.edge.level()),
                opening,
                "{round} {:?}",
                plan.edge
            );
            let top = ceiling_top(&authored, plan.edge);
            let new = frame_with_top(plan.edge, dims, opening, top);
            let nominal = frame(plan.edge, dims, opening);
            let old = frame(plan.edge, dims, plan.edge.level());
            assert!(same(&plan.blocks, &new), "{round} {:?}", plan.edge);
            for (new, old) in new.iter().zip(&old) {
                let inside = |i: usize| old.min[i] <= new.min[i] && new.max[i] <= old.max[i];
                assert!((0..3).all(inside), "{round} {:?}", plan.edge);
            }
            // Count a raised bottom, not merely a changed roof: shortening the
            // top alone must not satisfy the original raised-opening coverage.
            raised += usize::from(new.len() == 3 && new[2].min[1] > old[2].min[1]);
            gone += usize::from(new.len() == 2);
            nominal_raised += usize::from(nominal.len() == 3 && nominal[2] != old[2]);
            nominal_gone += usize::from(nominal.len() == 2);
            capped += usize::from(new != nominal);
            cap_removed_bar += usize::from(new.len() == 2 && nominal.len() == 3);
            doors.insert(plan.edge, [new, old, nominal]);
        }

        let ramps = map.ramps();
        for (&id, verdict) in map.traversals() {
            let link = map.links()[&id];
            let route = map.walk_route(id).unwrap();
            let hit = |frame: &[Block], slack| {
                let mut blocks = frame.iter();
                blocks.any(|block| meets(route.points(), block, dims, slack))
            };
            if let Traversal::Blocked(Obstruction::AuthoredBoundary(edge, _)) = verdict {
                if let Some([new, old, _]) = doors.get(edge) {
                    assert!(hit(new, 1e-7) && hit(old, 1e-7), "{round} {id:?} {edge:?}");
                    shut += 1;
                }
            }
            if *verdict == Traversal::Walk {
                assert!(
                    !doors.values().any(|[new, _, _]| hit(new, -1e-7)),
                    "{round} {id:?}"
                );
                if doors.values().any(|[_, old, _]| hit(old, -1e-7)) {
                    opened += 1;
                    let on_ramp = ramps.contains_key(&(link.from, link.to))
                        || ramps.contains_key(&(link.to, link.from));
                    on_ramps += usize::from(on_ramp);
                    // Check nominal raised doors independently on candidate Walks.
                    // A door cleared solely by its cap cannot satisfy this count.
                    // Other capped walls can still affect the whole route.
                    if !doors.values().any(|[_, _, nominal]| hit(nominal, -1e-7)) {
                        nominal_opened += 1;
                        nominal_on_ramps += usize::from(on_ramp);
                    }
                }
            }
        }
        for (&id, cause) in map.obstructed_floors() {
            if let Obstruction::AuthoredBoundary(edge, _) = cause {
                if let Some([_, old, _]) = doors.get(edge) {
                    let at = map.standing_center(id).unwrap();
                    assert!(old.iter().any(|block| meets(&[at, at], block, dims, 1e-7)));
                }
            }
        }
        if round + 1 == ORIGINAL_ROUNDS {
            println!(
                "original prefix {ORIGINAL_ROUNDS} maps in {:.3}s: {raised} raised, {gone} without a bar, {opened} opened, {on_ramps} on a ramp, {shut} shut; {nominal_raised} nominal raised, {nominal_gone} nominal without a bar, {nominal_opened} nominal opened, {nominal_on_ramps} nominal on a ramp; {capped} capped, {cap_removed_bar} bar removed by cap",
                started.elapsed().as_secs_f64()
            );
        }
    }
    // Fixed seed, so these only fail if the generator stops reaching a kind of door.
    let seen = format!(
        "{raised} raised, {gone} without a bar, {opened} opened, {on_ramps} on a ramp, {shut} shut"
    );
    let nominal_seen = format!(
        "{nominal_raised} nominal raised, {nominal_gone} nominal without a bar, \
         {nominal_opened} nominal opened, {nominal_on_ramps} nominal on a ramp"
    );
    println!("{ROUNDS} maps in {:.3}s: {seen}; {nominal_seen}; {capped} capped, {cap_removed_bar} bar removed by cap", started.elapsed().as_secs_f64());
    assert!(raised > 1_000 && gone > 1_000 && shut > 1_000, "{seen}");
    assert!(opened > 1_000 && on_ramps > 200, "{seen}");
    assert!(
        nominal_raised > 1_000 && nominal_gone > 1_000,
        "{nominal_seen}"
    );
    assert!(
        nominal_opened > 1_000 && nominal_on_ramps > 200,
        "{nominal_seen}"
    );
    assert!(
        capped > 0 && cap_removed_bar > 0,
        "{capped}, {cap_removed_bar}"
    );
}
