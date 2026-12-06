// AR1b reinspection probe: dense ties, stacked levels, subdivisions, budget refusal,
// and try_follow for every link from every start node with permit denied and allowed.
use bdrpg::dungeon::*;
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::Traversal;
use bdrpg::spatial::{Cell, Elevation, Side};
use std::collections::BTreeMap;
use std::fmt::Write;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    fn range(&mut self, lo: u32, hi: u32) -> u32 {
        lo + self.below(u64::from(hi - lo + 1)) as u32
    }
}

fn apply(map: &mut Dungeon, e: Edit) -> bool {
    match map.edited(&[e]) {
        Ok(m) => {
            *map = m;
            true
        }
        Err(_) => false,
    }
}

fn dims(r: &mut Rng) -> Dimensions {
    let cell = r.range(600, 3000);
    let wall_h = r.range(800, 4000);
    let body_h = r.range(300, 3000);
    Dimensions {
        cell_mm: cell,
        wall_height_mm: wall_h,
        wall_thickness_mm: r.range(10, cell / 2),
        elevation_mm: r.range(20, 900),
        door_width_mm: r.range(100, cell - 1),
        door_height_mm: r.range(100, wall_h - 1),
        step_mm: r.range(5, 400),
        eye_mm: r.range(1, body_h),
        body_height_mm: body_h,
        body_width_mm: r.range(1, cell - 1),
        tread_min_mm: r.range(1, 300),
    }
}

fn main() {
    let seeds: u64 = std::env::args().nth(1).map_or(1000, |s| s.parse().unwrap());
    let mut out = String::new();
    let mut tally: BTreeMap<String, u64> = BTreeMap::new();
    for seed in 1..=seeds {
        let mut r = Rng(seed.wrapping_mul(0xA24B_AED4_963E_E407) | 1);
        let mut map = Dungeon::default();
        if r.below(2) == 0 {
            let d = dims(&mut r);
            let ok = apply(&mut map, Edit::SetDimensions(d));
            *tally.entry(format!("dims={ok}")).or_default() += 1;
        }
        if r.below(3) == 0 {
            let s = [1u16, 2, 3, 4, 5, 8, 16][r.below(7) as usize];
            let ok = apply(&mut map, Edit::Layout(LayoutEdit::SetSubdivisions(s)));
            *tally.entry(format!("subdiv={ok}")).or_default() += 1;
        }
        let size = 2 + r.below(4) as i32;
        let mut nodes = Vec::new();
        let mut id = 1;
        // Stacked, closely spaced levels: overhead slabs inside the body height.
        for x in 0..size {
            for z in 0..size {
                for _ in 0..(1 + r.below(4)) {
                    if r.below(4) == 0 {
                        continue;
                    }
                    let level = r.below(10) as i16 - 2;
                    if apply(&mut map, Edit::Paint(NodeId(id), Cell::new(x, z, level))) {
                        nodes.push(NodeId(id));
                    }
                    id += 1;
                }
            }
        }
        // Long flights for budget refusal.
        if r.below(3) == 0 {
            let mut d = map.dimensions();
            d.step_mm = r.range(5, 30);
            d.tread_min_mm = 1;
            apply(&mut map, Edit::SetDimensions(d));
            for _ in 0..(2 + r.below(10)) {
                let far = 2 + r.below(12) as i32;
                let z = r.below(size as u64) as i32;
                let lo = r.below(4) as i16;
                let hi = lo + 2 + r.below(60) as i16;
                let (a, b) = (NodeId(id), NodeId(id + 1));
                id += 2;
                if apply(&mut map, Edit::Paint(a, Cell::new(-far, z, lo)))
                    & apply(&mut map, Edit::Paint(b, Cell::new(0, z, hi)))
                {
                    nodes.push(a);
                    nodes.push(b);
                }
            }
        }
        apply(&mut map, Edit::SetExteriorWalls(r.below(2) == 0));
        let mut bid = 1;
        for _ in 0..r.below(20) {
            if nodes.is_empty() {
                break;
            }
            let n = nodes[r.below(nodes.len() as u64) as usize];
            let side = Side::ALL[r.below(4) as usize];
            let kind = [BoundaryKind::Wall, BoundaryKind::Door, BoundaryKind::Opening]
                [r.below(3) as usize];
            apply(
                &mut map,
                Edit::SetBoundary(n, side, Boundary { id: BoundaryId(bid), kind }),
            );
            bid += 1;
        }
        let mut tid = 1;
        for _ in 0..r.below(14) {
            if nodes.len() < 2 {
                break;
            }
            let a = nodes[r.below(nodes.len() as u64) as usize];
            let ca = map.floors()[&a];
            let cands: Vec<_> = nodes
                .iter()
                .copied()
                .filter(|n| {
                    let c = map.floors()[n];
                    ((c.x == ca.x) ^ (c.z == ca.z)) && c.level != ca.level
                })
                .collect();
            let b = if !cands.is_empty() && r.below(3) != 0 {
                cands[r.below(cands.len() as u64) as usize]
            } else {
                nodes[r.below(nodes.len() as u64) as usize]
            };
            let kind = if r.below(4) == 0 {
                TransitionKind::Portal
            } else {
                TransitionKind::Stair
            };
            if apply(
                &mut map,
                Edit::AddTransition(Transition { id: TransitionId(tid), from: a, to: b, kind }),
            ) && kind == TransitionKind::Stair
                && r.below(5) != 0
            {
                apply(&mut map, Edit::SetStairRun(TransitionId(tid), true));
            }
            tid += 1;
        }
        // Many overlapping custom surfaces at few levels: ties between surfaces.
        let sub = i64::from(map.layout().subdivisions());
        let levels: Vec<i16> = (0..3).map(|_| r.below(10) as i16 - 2).collect();
        for s in 1..=r.below(40) {
            let span = sub * size as i64;
            let x = r.below((span + 2) as u64) as i64 - 1;
            let z = r.below((span + 2) as u64) as i64 - 1;
            let w = 1 + r.below((2 * sub) as u64) as i64;
            let h = 1 + r.below((2 * sub) as u64) as i64;
            let level = Elevation(levels[r.below(3) as usize]);
            apply(
                &mut map,
                Edit::Layout(LayoutEdit::AddSurface(
                    SurfaceId(s),
                    Surface { min: [x, z], max: [x + w, z + h], level },
                )),
            );
        }
        let compiled = map.compile();
        for link in compiled.links().keys() {
            let k = match compiled.traversal(*link) {
                Some(Traversal::Blocked(o)) => {
                    format!("blocked:{}", format!("{o:?}").split('(').next().unwrap())
                }
                Some(t) => format!("{t:?}"),
                None => "none".into(),
            };
            *tally.entry(k).or_default() += 1;
        }
        writeln!(out, "{seed}: {compiled:?}").unwrap();
        // Every start node (up to 16), every link, permit both ways.
        let starts: Vec<NodeId> = nodes.iter().copied().take(16).collect();
        for &start in &starts {
            let mut m = map.clone();
            if !apply(&mut m, Edit::SetStart(Some(start))) {
                continue;
            }
            let c = m.compile();
            match c.try_preview() {
                Err(e) => {
                    *tally.entry(format!("preview:{e:?}").split('(').next().unwrap().to_string()).or_default() += 1;
                    writeln!(out, " s{start:?} preview={e:?}").unwrap();
                }
                Ok(_) => {
                    for &lid in c.links().keys() {
                        for permit in [false, true] {
                            let mut pv = c.try_preview().unwrap();
                            let res = pv.try_follow(lid, |_| permit);
                            let key = match &res {
                                Ok(()) => "follow:Ok".to_string(),
                                Err(e) => format!("follow:{}", format!("{e:?}").split('(').next().unwrap()),
                            };
                            *tally.entry(key).or_default() += 1;
                            writeln!(out, " s{start:?} {lid:?} {permit} {res:?} {:?}", pv.current()).unwrap();
                        }
                    }
                    let mut pv = c.try_preview().unwrap();
                    let res = pv.try_follow(
                        bdrpg::navigation::LinkId::Transition(TransitionId(u64::MAX)),
                        |_| true,
                    );
                    writeln!(out, " s{start:?} missing {res:?}").unwrap();
                }
            }
        }
    }
    print!("{out}");
    eprintln!("seeds={seeds} {tally:?}");
}
