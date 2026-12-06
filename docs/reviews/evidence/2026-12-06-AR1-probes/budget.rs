// Reviewer probe: many large flights that exceed the per-map riser budget, with crossing solids.
use bdrpg::dungeon::*;
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::collections::BTreeMap;
struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } fn below(&mut self, n: u64) -> u64 { self.next() % n.max(1) } }
fn apply(map: &mut Dungeon, e: Edit) -> bool { match map.edited(&[e]) { Ok(m) => { *map = m; true } Err(_) => false } }
fn main() {
    let seeds: u64 = std::env::args().nth(1).map_or(60, |s| s.parse().unwrap());
    let mut tally: BTreeMap<String, u64> = BTreeMap::new();
    for seed in 1..=seeds {
        let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let mut map = Dungeon::default();
        let mut d = map.dimensions(); d.step_mm = 5 + r.below(20) as u32; d.tread_min_mm = 1; apply(&mut map, Edit::SetDimensions(d));
        let mut id = 1; let mut tid = 1;
        let flights = 4 + r.below(8);
        for f in 0..flights {
            let z = (f as i32) * if r.below(3) == 0 { 0 } else { 1 };
            let far = 4 + r.below(10) as i32;
            let rise = 5 + r.below(25) as i16;
            let a = NodeId(id); let b = NodeId(id + 1); id += 2;
            apply(&mut map, Edit::Paint(a, Cell::new(0, z, (f as i16) * 2)));
            apply(&mut map, Edit::Paint(b, Cell::new(far, z, (f as i16) * 2 + rise)));
            let (from, to) = if r.below(2) == 0 { (a, b) } else { (b, a) };
            apply(&mut map, Edit::AddTransition(Transition { id: TransitionId(tid), from, to, kind: TransitionKind::Stair }));
            apply(&mut map, Edit::SetStairRun(TransitionId(tid), r.below(6) != 0)); tid += 1;
            if r.below(2) == 0 { apply(&mut map, Edit::SetBoundary(a, Side::ALL[r.below(4) as usize], Boundary { id: BoundaryId(tid), kind: [BoundaryKind::Wall, BoundaryKind::Door, BoundaryKind::Opening][r.below(3) as usize] })); }
        }
        apply(&mut map, Edit::SetExteriorWalls(r.below(2) == 0));
        let sub = i64::from(map.layout().subdivisions());
        for s in 1..=r.below(30) { let x = r.below((14 * sub) as u64) as i64; let z = r.below((12 * sub) as u64) as i64 - sub;
            apply(&mut map, Edit::Layout(LayoutEdit::AddSurface(SurfaceId(s), Surface { min: [x, z], max: [x + 1 + r.below(3 * sub as u64) as i64, z + 1 + r.below(3 * sub as u64) as i64], level: Elevation(r.below(80) as i16) }))); }
        apply(&mut map, Edit::SetStart(Some(NodeId(1))));
        let c = map.compile();
        for l in c.links().keys() { let t = c.traversal(*l).unwrap(); let k = format!("{t:?}"); *tally.entry(k.split('(').take(2).collect::<Vec<_>>().join("(")).or_default() += 1; }
        println!("{seed}: {c:?} preview={:?}", c.try_preview().map(|p| p.current()));
    }
    eprintln!("{tally:?}");
}
