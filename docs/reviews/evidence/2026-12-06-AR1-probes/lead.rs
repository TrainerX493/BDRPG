// Differential probe: print the full compiled map for seeded random dungeons.
use bdrpg::dungeon::*;
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::fmt::Write;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
}

fn main() {
    let seeds: u64 = std::env::args().nth(1).map_or(2000, |s| s.parse().unwrap());
    let mut out = String::new();
    let (mut walks, mut blocked, mut stairs) = (0, 0, 0);
    for seed in 1..=seeds {
        let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let mut map = Dungeon::default();
        let mut apply = |map: &mut Dungeon, e: Edit| { if let Ok(m) = map.edited(&[e]) { *map = m; } };
        let size = 2 + r.below(4) as i32;
        let mut nodes = Vec::new();
        let mut id = 1;
        for x in 0..size { for z in 0..size {
            if r.below(5) == 0 { continue; }
            let level = (r.below(4) * 4) as i16 + if r.below(3) == 0 { r.below(4) as i16 } else { 0 };
            apply(&mut map, Edit::Paint(NodeId(id), Cell::new(x, z, level)));
            nodes.push(NodeId(id)); id += 1;
        }}
        apply(&mut map, Edit::SetExteriorWalls(r.below(2) == 0));
        let mut bid = 1;
        for _ in 0..r.below(8) {
            if nodes.is_empty() { break; }
            let n = nodes[r.below(nodes.len() as u64) as usize];
            let side = Side::ALL[r.below(4) as usize];
            let kind = [BoundaryKind::Wall, BoundaryKind::Door, BoundaryKind::Opening][r.below(3) as usize];
            apply(&mut map, Edit::SetBoundary(n, side, Boundary { id: BoundaryId(bid), kind })); bid += 1;
        }
        let mut tid = 1;
        for _ in 0..r.below(6) {
            if nodes.len() < 2 { break; }
            let a = nodes[r.below(nodes.len() as u64) as usize];
            let b = nodes[r.below(nodes.len() as u64) as usize];
            let kind = if r.below(3) == 0 { TransitionKind::Portal } else { TransitionKind::Stair };
            apply(&mut map, Edit::AddTransition(Transition { id: TransitionId(tid), from: a, to: b, kind }));
            if kind == TransitionKind::Stair && r.below(4) != 0 { apply(&mut map, Edit::SetStairRun(TransitionId(tid), true)); }
            tid += 1;
        }
        for s in 1..=r.below(4) {
            let x = r.below(4 * size as u64) as i64 - 1; let z = r.below(4 * size as u64) as i64 - 1;
            let surface = Surface { min: [x, z], max: [x + 1 + r.below(6) as i64, z + 1 + r.below(6) as i64], level: Elevation(r.below(16) as i16) };
            apply(&mut map, Edit::Layout(LayoutEdit::AddSurface(SurfaceId(s), surface)));
        }
        if let Some(&n) = nodes.first() { apply(&mut map, Edit::SetStart(Some(n))); }
        let compiled = map.compile();
        for link in compiled.links().keys() {
            match compiled.traversal(*link) {
                Some(bdrpg::navigation::Traversal::Walk) => walks += 1,
                Some(bdrpg::navigation::Traversal::Stair) => stairs += 1,
                Some(bdrpg::navigation::Traversal::Blocked(_)) => blocked += 1,
                _ => {}
            }
        }
        let preview = compiled.try_preview().map(|p| p.current());
        writeln!(out, "{seed}: {compiled:?} preview={preview:?}").unwrap();
    }
    print!("{out}");
    eprintln!("seeds={seeds} walk={walks} stair={stairs} blocked={blocked}");
}
