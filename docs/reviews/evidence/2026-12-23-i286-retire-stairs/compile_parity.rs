//! Compile the same random maps, none holding a stair, before and after #286 and print one line
//! for each: what the compiler concluded, then a hash of everything it exposes. Copy this file to
//! examples/ in each tree and compare the two outputs byte for byte.
use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::fmt::Write;
use std::hash::{DefaultHasher, Hash, Hasher};

struct Random(u64);
impl Random {
    fn below(&mut self, n: u64) -> u64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) % n
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

fn map(random: &mut Random) -> Dungeon {
    let size = 2 + random.below(4) as i32;
    let dimensions = Dimensions {
        elevation_mm: [125, 250, 300][random.below(3) as usize],
        step_mm: [120, 250, 270][random.below(3) as usize],
        wall_height_mm: [600, 2400, 3000][random.below(3) as usize],
        body_height_mm: [1500, 1800, 2199][random.below(3) as usize],
        ..Dimensions::default()
    };
    let mut edits = vec![Edit::SetDimensions(dimensions)];
    let mut floors = Vec::new();
    // Heights that ramps, steps, low roofs and refusals all come from.
    let scale = [1, 5, 10, 24][random.below(4) as usize];
    for storey in 0..1 + random.below(3) as i32 {
        for x in 0..size {
            for z in 0..size {
                if random.chance(80) {
                    let id = NodeId(floors.len() as u64 + 1);
                    let level = storey * [60, 85, 120][random.below(3) as usize]
                        + scale * random.below(6) as i32;
                    let level = Elevation::from_tenths(level).unwrap();
                    let cell = Cell { x, z, level };
                    if floors.iter().all(|&(_, other)| other != cell) {
                        floors.push((id, cell));
                        edits.push(Edit::Paint(id, cell));
                    }
                }
            }
        }
    }
    let count = floors.len() as u64;
    if count == 0 {
        return Dungeon::default();
    }
    let any = |random: &mut Random| floors[random.below(count) as usize].0;
    for &(id, _) in &floors {
        if random.chance(40) {
            edits.push(Edit::SetSmoothUphill(id, true));
        }
    }
    for id in 1..=random.below(1 + count) {
        let kind = [BoundaryKind::Wall, BoundaryKind::Door, BoundaryKind::Opening]
            [random.below(3) as usize];
        let side = Side::ALL[random.below(4) as usize];
        let id = BoundaryId(id);
        edits.push(Edit::SetBoundary(any(random), side, Boundary { id, kind }));
    }
    for id in 1..=random.below(6) {
        let (from, to) = (any(random), any(random));
        let id = TransitionId(id);
        let kind = TransitionKind::Portal;
        edits.push(Edit::AddTransition(Transition { id, from, to, kind }));
    }
    edits.push(Edit::SetExteriorWalls(random.chance(50)));
    edits.push(Edit::SetStart(Some(any(random))));
    // A bad random edit, such as a portal to its own floor, is refused alone.
    let mut map = Dungeon::default();
    for edit in edits {
        map = map.edited(&[edit]).unwrap_or(map);
    }
    for id in 1..=random.below(4) {
        let low = [0, 1].map(|_| random.below(16) as i64 - 2);
        let min = low;
        let max = low.map(|v| v + 1 + random.below(6) as i64);
        let level = Elevation::from_tenths(random.below(260) as i32).unwrap();
        let surface = Surface { min, max, level };
        let edit = Edit::Layout(LayoutEdit::AddSurface(SurfaceId(id), surface));
        map = map.edited(&[edit]).unwrap_or(map);
    }
    map
}

fn describe(map: &CompiledMap) -> String {
    let mut all = String::new();
    write!(
        all,
        "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
        map.boundaries(),
        map.generated_walls(),
        map.links(),
        map.ramps(),
        map.smooth_runs(),
        map.step_risers(),
        map.traversals(),
        map.obstructed_floors(),
    )
    .unwrap();
    for (&id, _) in map.floors().iter() {
        write!(
            all,
            "{:?}{:?}{:?}{:?}",
            map.graded_floor_flats(id),
            map.standing_center(id),
            map.smooth_uphill_status(id),
            Side::ALL.map(|side| map.ordinary_rise_exceeded(id, side)),
        )
        .unwrap();
        if let Ok(mut player) = map.try_preview_at(id) {
            for (&link, l) in map.links() {
                if l.from == player.current() {
                    write!(all, "{:?}", player.try_follow(link, |_| true)).unwrap();
                }
            }
        }
    }
    for &id in map.links().keys() {
        write!(all, "{:?}", map.walk_route(id).map(|r| r.points().to_vec())).unwrap();
    }
    all
}

fn main() {
    let maps = std::env::args().nth(1).map_or(4000, |n| n.parse().unwrap());
    for seed in 1..=maps {
        let compiled = map(&mut Random(seed * 0x9E37_79B9)).compile();
        let mut hash = DefaultHasher::new();
        describe(&compiled).hash(&mut hash);
        let (mut walk, mut portal, mut blocked) = (0, 0, 0);
        for verdict in compiled.traversals().values() {
            match verdict {
                Traversal::Walk => walk += 1,
                Traversal::Portal => portal += 1,
                Traversal::Blocked(_) => blocked += 1,
                #[allow(unreachable_patterns)]
                _ => panic!("no map here holds a stair"),
            }
        }
        println!(
            "{seed}: floors {} walk {walk} portal {portal} blocked {blocked} ramps {} obstructed {} {:016x}",
            compiled.floors().len(),
            compiled.ramps().len(),
            compiled.obstructed_floors().len(),
            hash.finish()
        );
    }
}
