// Reviewer differential probe (AR1): compiled Debug + exhaustive try_follow outcomes.
use bdrpg::dungeon::*;
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{LinkId, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: u64) -> u64 { self.next() % n.max(1) }
    fn range(&mut self, lo: u32, hi: u32) -> u32 { lo + self.below(u64::from(hi - lo + 1)) as u32 }
}

fn apply(map: &mut Dungeon, e: Edit) -> bool { match map.edited(&[e]) { Ok(m) => { *map = m; true } Err(_) => false } }

fn random_dims(r: &mut Rng) -> Dimensions {
    let cell = r.range(800, 4000);
    let wall_h = r.range(1000, 5000);
    let body_h = r.range(400, 3500);
    Dimensions {
        cell_mm: cell,
        wall_height_mm: wall_h,
        wall_thickness_mm: r.range(10, cell / 3),
        elevation_mm: r.range(20, 1200),
        door_width_mm: r.range(100, cell - 1),
        door_height_mm: r.range(100, wall_h - 1),
        step_mm: r.range(5, 600),
        eye_mm: r.range(1, body_h),
        body_height_mm: body_h,
        body_width_mm: r.range(1, cell - 1),
        tread_min_mm: r.range(1, 400),
    }
}

fn main() {
    let seeds: u64 = std::env::args().nth(1).map_or(2000, |s| s.parse().unwrap());
    let mut out = String::new();
    let mut tally: BTreeMap<String, u64> = BTreeMap::new();
    for seed in 1..=seeds {
        let mut r = Rng(seed.wrapping_mul(0xD1B54A32D192ED03) | 1);
        let mode = seed % 4;
        let mut map = Dungeon::default();
        if mode == 3 || r.below(4) == 0 {
            let d = random_dims(&mut r);
            let ok = apply(&mut map, Edit::SetDimensions(d));
            *tally.entry(format!("dims_ok={ok}")).or_default() += 1;
        }
        let size = if mode == 2 { 2 + r.below(3) as i32 } else { 2 + r.below(5) as i32 };
        let mut nodes = Vec::new();
        let mut id = 1;
        // Stacked levels (mode 1): several floors per column create overhead slabs.
        let layers = if mode == 1 { 1 + r.below(4) } else { 1 };
        for x in 0..size { for z in 0..size { for _ in 0..layers {
            if r.below(5) == 0 { continue; }
            let level = (r.below(6) * 4) as i16 + if r.below(3) == 0 { r.below(8) as i16 - 2 } else { 0 };
            if apply(&mut map, Edit::Paint(NodeId(id), Cell::new(x, z, level))) { nodes.push(NodeId(id)); }
            id += 1;
        }}}
        // Long stairs (mode 2): far-apart cells on one axis with large rises.
        if mode == 2 {
            for _ in 0..(1 + r.below(6)) {
                let far = 3 + r.below(40) as i32;
                let x = r.below(size as u64) as i32; let z = r.below(size as u64) as i32;
                let lvl_a = r.below(4) as i16; let lvl_b = lvl_a + 1 + r.below(120) as i16;
                let (b, c) = if r.below(2) == 0 { (Cell::new(x + far, z, lvl_b), Cell::new(x, z, lvl_a)) } else { (Cell::new(x, z - far, lvl_b), Cell::new(x, z, lvl_a)) };
                let (b, c) = if r.below(2) == 0 { (b, c) } else { (c, b) };
                let ia = NodeId(id); id += 1; let ib = NodeId(id); id += 1;
                let oka = apply(&mut map, Edit::Paint(ia, b)); let okb = apply(&mut map, Edit::Paint(ib, c));
                if oka { nodes.push(ia); } if okb { nodes.push(ib); }
            }
            if r.below(2) == 0 { let mut d = map.dimensions(); d.step_mm = r.range(5, 60); apply(&mut map, Edit::SetDimensions(d)); }
        }
        apply(&mut map, Edit::SetExteriorWalls(r.below(2) == 0));
        let mut bid = 1;
        for _ in 0..r.below(14) {
            if nodes.is_empty() { break; }
            let n = nodes[r.below(nodes.len() as u64) as usize];
            let side = Side::ALL[r.below(4) as usize];
            let kind = [BoundaryKind::Wall, BoundaryKind::Door, BoundaryKind::Opening][r.below(3) as usize];
            apply(&mut map, Edit::SetBoundary(n, side, Boundary { id: BoundaryId(bid), kind })); bid += 1;
        }
        let mut tid = 1;
        let ntrans = if mode == 2 { 4 + r.below(12) } else { r.below(8) };
        for _ in 0..ntrans {
            if nodes.len() < 2 { break; }
            let (a, b) = if mode == 2 && r.below(3) != 0 && nodes.len() >= 2 {
                // Prefer pairs on one axis.
                let a = nodes[r.below(nodes.len() as u64) as usize];
                let ca = map.floors()[&a];
                let cands: Vec<_> = nodes.iter().copied().filter(|n| { let c = map.floors()[n]; (c.x == ca.x) ^ (c.z == ca.z) && c.level != ca.level }).collect();
                if cands.is_empty() { (a, nodes[r.below(nodes.len() as u64) as usize]) } else { (a, cands[r.below(cands.len() as u64) as usize]) }
            } else { (nodes[r.below(nodes.len() as u64) as usize], nodes[r.below(nodes.len() as u64) as usize]) };
            let kind = if r.below(4) == 0 { TransitionKind::Portal } else { TransitionKind::Stair };
            if apply(&mut map, Edit::AddTransition(Transition { id: TransitionId(tid), from: a, to: b, kind })) && kind == TransitionKind::Stair && r.below(5) != 0 {
                apply(&mut map, Edit::SetStairRun(TransitionId(tid), true));
            }
            tid += 1;
        }
        let nsurf = if mode == 0 { r.below(4) } else { r.below(25) };
        for s in 1..=nsurf {
            let sub = 4 * i64::from(map.layout().subdivisions().max(1)) / 4;
            let span = sub * size as i64;
            let x = r.below((span + 2) as u64) as i64 - 1; let z = r.below((span + 2) as u64) as i64 - 1;
            let surface = Surface { min: [x, z], max: [x + 1 + r.below(8) as i64, z + 1 + r.below(8) as i64], level: Elevation(r.below(40) as i16 - 4) };
            apply(&mut map, Edit::Layout(LayoutEdit::AddSurface(SurfaceId(s), surface)));
        }
        if !nodes.is_empty() { let n = nodes[r.below(nodes.len() as u64) as usize]; apply(&mut map, Edit::SetStart(Some(n))); }
        let compiled = map.compile();
        for link in compiled.links().keys() {
            let k = match compiled.traversal(*link) { Some(Traversal::Blocked(o)) => format!("blocked:{}", format!("{o:?}").split('(').next().unwrap()), Some(t) => format!("{t:?}"), None => "none".into() };
            *tally.entry(k).or_default() += 1;
        }
        writeln!(out, "{seed} m{mode}: {compiled:?}").unwrap();
        // Follow outcomes: BFS over nodes reachable from start, replaying the path each time.
        match compiled.try_preview() {
            Err(e) => { writeln!(out, "  preview={e:?}").unwrap(); }
            Ok(p) => {
                let start = p.current();
                let mut paths: BTreeMap<NodeId, Vec<LinkId>> = BTreeMap::new();
                paths.insert(start, vec![]);
                let mut queue = VecDeque::from([start]);
                let mut seen = BTreeSet::from([start]);
                while let Some(n) = queue.pop_front() {
                    if seen.len() > 40 { break; }
                    for (i, (&lid, link)) in compiled.links().iter().enumerate() {
                        let mut pv = compiled.try_preview().unwrap();
                        for &step in &paths[&n] { assert!(pv.follow(step)); }
                        let permit = (i + n.0 as usize) % 3 != 0;
                        let res = pv.try_follow(lid, |_| permit);
                        if link.from == n || i % 7 == 0 { writeln!(out, "  at {n:?} {lid:?} permit={permit} -> {res:?} now={:?}", pv.current()).unwrap(); }
                        if res.is_ok() && permit && seen.insert(link.to) {
                            let mut path = paths[&n].clone(); path.push(lid); paths.insert(link.to, path); queue.push_back(link.to);
                        }
                    }
                }
                let missing = pv_missing(&compiled);
                writeln!(out, "  missing={missing:?}").unwrap();
            }
        }
    }
    print!("{out}");
    eprintln!("seeds={seeds} {tally:?}");
}

fn pv_missing(c: &bdrpg::navigation::CompiledMap) -> Option<String> {
    let mut pv = c.try_preview().ok()?;
    Some(format!("{:?}", pv.try_follow(LinkId::Transition(TransitionId(u64::MAX)), |_| true)))
}
