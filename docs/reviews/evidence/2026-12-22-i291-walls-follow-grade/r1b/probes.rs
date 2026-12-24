
#[cfg(test)]
mod r1b {
    use super::*;
    use bdrpg::dungeon::{Boundary, BoundaryId, Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
    use bdrpg::metrics::Dimensions;
    use bdrpg::spatial::{Cell, Elevation, Side};
    fn at(x: i32, z: i32, t: i32) -> Cell { Cell { x, z, level: Elevation::from_tenths(t).unwrap() } }
    fn bnd(id: u64, s: Side, b: u64, kind: BoundaryKind) -> Edit { Edit::SetBoundary(NodeId(id), s, Boundary { id: BoundaryId(b), kind }) }
    struct R(u64);
    impl R { fn n(&mut self, k: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) % k } }

    /// Every drawn walkable surface: slabs, flats, ramps, legacy treads.
    enum S { Flat(Block), Ramp(Block, Plane) }
    fn surfaces(map: &CompiledMap, flights: &[&StairFlight]) -> Vec<S> {
        let d = map.dimensions(); let c = d.cell_meters(); let mut v = vec![];
        for (&id, cell) in map.floors().iter() {
            if let Some(f) = map.graded_floor_flats(id) { v.extend(f.iter().map(|&b| S::Flat(b))); continue; }
            let y = d.height(cell.level);
            v.push(S::Flat(Block { min: [cell.x as f64 * c, y, cell.z as f64 * c], max: [(cell.x + 1) as f64 * c, y, (cell.z + 1) as f64 * c] }));
        }
        for r in map.ramps().values() { v.push(S::Ramp(r.bounds, Plane::ramp(r))); }
        for f in flights { v.extend(f.treads.iter().map(|&b| S::Flat(b))); }
        v
    }
    fn heights(s: &[S], x: f64, z: f64) -> Vec<f64> {
        let inside = |b: &Block| x > b.min[0] - 1e-9 && x < b.max[0] + 1e-9 && z > b.min[2] - 1e-9 && z < b.max[2] + 1e-9;
        s.iter().filter_map(|s| match s { S::Flat(b) if inside(b) => Some(b.max[1]), S::Ramp(b, p) if inside(b) => Some(p.height_at([x, 0., z][p.axis])), _ => None }).collect()
    }
    fn flights(map: &CompiledMap) -> Vec<&StairFlight> { (0..9).filter_map(|i| map.stair_flight(TransitionId(i))).collect() }

    #[derive(Default, Debug)]
    struct T { walls: usize, raised: usize, held: usize, samples: usize, pierced: usize, worst: f64, needless: usize, farther: usize, footgap: usize, short: usize, both_axes: usize, asym: usize }
    fn check(map: &CompiledMap, t: &mut T, show: &mut usize, tag: &str) {
        let fl = flights(map); let s = surfaces(map, &fl);
        let d = map.dimensions(); let c = d.cell_meters(); let th = f64::from(d.wall_thickness_mm) / 2000.; let wh = f64::from(d.wall_height_mm) / 1000.;
        let slopes = grade_walls::slopes(map, &fl, [0.; 3], f64::INFINITY);
        for (&edge, _) in &slopes {
            let plan = map.boundaries().iter().find(|p| p.edge == edge);
            let door = plan.is_some_and(|p| p.boundary.kind == BoundaryKind::Door);
            let blocks: Vec<Block> = plan.map_or_else(|| vec![map.generated_walls()[&edge]], |p| p.blocks.clone());
            let mut parts = vec![];
            grade_walls::draw(map, &slopes, edge, &blocks, |b, p| parts.push((b, p)));
            let [a, b] = edge.endpoints(); let axis = if a[0] == b[0] { 2 } else { 0 }; let i = axis / 2; let o = 1 - i;
            let base = d.height(edge.level()); let level = base + wh;
            t.walls += 1;
            // own floors: ones at the wall's level on either side
            for half in 0..2 { 
              let ks: Vec<f64> = (0..=10).map(|k| half as f64 * 0.5 + k as f64 * 0.05).collect();
              let mut raise = 0f64; let mut hit = false; let mut wouldhit = false;
              // true rise of adjoining same-level floors in this half
              let mut want = 0f64;
              for &k in &ks {
                let along = (a[i] as f64 + k) * c;
                let near = if half == 0 { along - 1e-7 } else { along + 1e-7 };
                let near = near.clamp(a[i] as f64 * c + 1e-7, (a[i] + 1) as f64 * c - 1e-7);
                let Some((bb, prof)) = parts.iter().find(|(p, _)| p.min[axis] - 1e-9 <= along && along <= p.max[axis] + 1e-9 && ((p.min[axis]+p.max[axis])*0.5 - (a[i] as f64 + 0.25 + 0.5*half as f64)*c).abs() < c*0.55) else { continue };
                let (foot, crest) = match prof { Some(Profile::Wall { foot, crest }) => (foot.height_at(along), crest.height_at(along)), _ => (bb.min[1], bb.max[1]) };
                raise = raise.max(crest - level);
                for off in [-th, -th * 0.5, -1e-7, 1e-7, th * 0.5, th] {
                    let mut p = [0.; 3]; p[axis] = near; p[2 - axis] = a[o] as f64 * c + off;
                    let hs = heights(&s, p[0], p[2]);
                    // floors that this wall borders: nearest within one half-rise of base at this column with level==edge level
                    for &y in &hs {
                        if y >= level - 1e-9 { t.samples += 1; if crest > y + 1e-6 { t.pierced += 1; t.worst = t.worst.max(crest - y); hit = true; if std::env::var("CSV").is_ok() { println!("CSV {tag} {edge:?} | wh {wh} th {th} k {k:.2} off {off:.3} over {:.4} level {level:.4} y {y:.4} aboves {:?}", crest - y, map.floors().iter().filter(|(_, q)| q.x.abs_diff(a[0] as i32) <= 1 && q.z.abs_diff(a[1] as i32) <= 1 && q.level != edge.level()).map(|(&i, q)| (i.0, q.x, q.z, d.height(q.level) - base)).collect::<Vec<_>>()); }
                            if *show > 0 { *show -= 1; println!("  PIERCE {tag} edge {edge:?} k {k} off {off:.3} crest {crest:.4} y {y:.4} level {level:.4}"); } } }
                    }
                }
                // own surfaces from same-level tiles
                for (&id, cell) in map.floors().iter() { if cell.level != edge.level() { continue; }
                    for (sgn, side) in [(-1., 0), (1., 1)] { let _ = side;
                        let mut q = [0.; 3]; q[axis] = near; q[2 - axis] = a[o] as f64 * c + sgn * 1e-6;
                        let ins = q[0] >= cell.x as f64 * c && q[0] <= (cell.x + 1) as f64 * c && q[2] >= cell.z as f64 * c && q[2] <= (cell.z + 1) as f64 * c;
                        if !ins { continue; }
                        let mut y = base;
                        for r in map.ramps().values().filter(|r| [r.from, r.to].contains(&id)) { let pl = Plane::ramp(r); let v = q[pl.axis]; if v >= r.bounds.min[pl.axis] - 1e-9 && v <= r.bounds.max[pl.axis] + 1e-9 { y = pl.height_at(v); } }
                        want = want.max(y - base);
                        let lintel = door && { let m = f64::from(d.door_width_mm) / 1000. / c * 0.5; (k - 0.5).abs() < m + 1e-9 };
                        if !lintel && foot > y + 1e-6 { t.footgap += 1; if *show > 0 { *show -= 1; println!("  FOOT {tag} {edge:?} k {k} foot {foot} y {y}"); } }
                    } }
                // would the full slope have hit something?
                let rel = ((k - 0.5).abs() * 2.).min(1.);
                let _ = rel;
              }
              // Full-slope hypothesis
              if want > 1e-9 {
                for &k in &ks { let along = (a[i] as f64 + k) * c; let near = (if half == 0 { along - 1e-7 } else { along + 1e-7 }).clamp(a[i] as f64 * c + 1e-7, (a[i] + 1) as f64 * c - 1e-7);
                    let full = level + want * ((k - 0.5).abs() * 2.);
                    for off in [-th, -1e-7, 1e-7, th] { let mut p = [0.; 3]; p[axis] = near; p[2 - axis] = a[o] as f64 * c + off;
                        for y in heights(&s, p[0], p[2]) { if y > base + want * ((k - 0.5).abs() * 2.) + 1e-6 && full > y + 1e-9 { wouldhit = true; } } } }
                if raise > 1e-9 { t.raised += 1; if (raise - want).abs() > 1e-6 { t.short += 1; } } else { t.held += 1; if !wouldhit && !door && fl.is_empty() { t.needless += 1; if *show > 0 { *show -= 1; println!("  NEEDLESS {tag} {edge:?} half {half} want {want}"); } } }
              }
              let _ = hit;
            }
        }
    }

    #[test]
    fn r1b_random() {
        for (seed, legacy, vary) in [(11u64, false, false), (12, false, true), (13, true, false)] {
            let mut r = R(seed * 0x9e3779b97f4a7c15); let mut t = T::default(); let mut show = 6; let mut maps = 0;
            for m in 0..4000 {
                let auto = r.n(2) == 0;
                let mut e = vec![Edit::SetExteriorWalls(auto)];
                if vary { let wh = 500 + 250 * r.n(14) as u32; let dh = wh * (5 + r.n(5) as u32) / 10; e.push(Edit::SetDimensions(Dimensions { wall_height_mm: wh, door_height_mm: dh.max(1), wall_thickness_mm: [50, 200, 600, 1200, 2000][r.n(5) as usize], ..Dimensions::default() })); }
                let mut cells: Vec<(u64, Cell)> = vec![]; let mut id = 0;
                for storey in 0..(2 + r.n(2) as i32) { let lift = 100 + 5 * r.n(20) as i32; let dirx = r.n(2) == 0; let mode = r.n(3); let g = 5 * r.n(15) as i32;
                    for x in 0..3 { for z in 0..3 { if r.n(6) == 0 { continue; }
                        let along = if dirx { x } else { z };
                        let h = match mode { 0 => 5 * r.n(14) as i32, 1 => along * g, _ => (2 - along) * g };
                        let c = at(x, z, storey * lift + h);
                        if cells.iter().any(|(_, d)| *d == c) { continue; }
                        id += 1; cells.push((id, c)); e.push(Edit::Paint(NodeId(id), c)); if r.n(8) != 0 { e.push(Edit::SetSmoothUphill(NodeId(id), true)); } } } }
                if legacy { let x = 3 + r.n(4) as i32; let y = 100 + 10 * r.n(20) as i32; 
                    e.push(Edit::Paint(NodeId(901), at(x, -1, y))); e.push(Edit::Paint(NodeId(902), at(x, 3, y + 120)));
                    e.push(Edit::AddTransition(Transition { id: TransitionId(1), from: NodeId(901), to: NodeId(902), kind: TransitionKind::Stair })); e.push(Edit::SetStairRun(TransitionId(1), true)); }
                let mut used = vec![]; let mut b = 0;
                for &(id, c) in &cells { for s in Side::ALL { if r.n(2) == 0 { let ed = c.edge(s); if used.contains(&ed) { continue; } used.push(ed); b += 1; e.push(bnd(id, s, b, match r.n(8) { 0 => BoundaryKind::Door, 1 => BoundaryKind::Opening, _ => BoundaryKind::Wall })); } } }
                let map = match Dungeon::default().edited(&e) { Ok(d) => d.compile(), Err(err) => { if m < 3 { println!("refused {err:?}"); } continue } };
                maps += 1;
                for (&id, _) in map.floors().iter() { let mut ax = [false; 3]; for q in map.ramps().values().filter(|q| [q.from, q.to].contains(&id)) { ax[Plane::ramp(q).axis] = true; } if ax[0] && ax[2] { t.both_axes += 1; } }
                check(&map, &mut t, &mut show, &format!("seed {seed} map {m}"));
            }
            println!("R1B seed {seed} legacy {legacy} vary {vary} maps {maps}: {t:?}");
        }
    }

    fn near_flight(with: bool) -> CompiledMap {
        let mut e = vec![Edit::SetExteriorWalls(false),
            Edit::Paint(NodeId(1), at(0, 0, 0)), Edit::Paint(NodeId(2), at(0, -1, 70)), Edit::SetSmoothUphill(NodeId(1), true),
            bnd(1, Side::East, 1, BoundaryKind::Wall), bnd(2, Side::East, 2, BoundaryKind::Wall),
            Edit::Paint(NodeId(3), at(0, 0, 160)), Edit::Paint(NodeId(4), at(1, 0, 90)), Edit::Paint(NodeId(6), at(-1, 0, 160)), Edit::Paint(NodeId(7), at(2, 0, 90)), Edit::SetSmoothUphill(NodeId(4), true)];
        if with { e.extend([Edit::Paint(NodeId(8), at(3, 0, 90)), Edit::Paint(NodeId(9), at(3, -4, 210)),
            Edit::AddTransition(Transition { id: TransitionId(1), from: NodeId(8), to: NodeId(9), kind: TransitionKind::Stair }), Edit::SetStairRun(TransitionId(1), true)]); }
        Dungeon::default().edited(&e).unwrap().compile()
    }
    #[test]
    fn r1b_flight() {
        for with in [false, true] {
            let map = near_flight(with); let fl = flights(&map); let mut t = T::default(); let mut show = 4;
            println!("R1B flight {with}: ramps {} flights {} slopes {:?}", map.ramps().len(), fl.len(), grade_walls::slopes(&map, &fl, [0.; 3], f64::INFINITY));
            check(&map, &mut t, &mut show, "flight"); println!("R1B {t:?}");
            println!("{:?}", map.links().keys().map(|l| (*l, map.traversal(*l).cloned())).collect::<Vec<_>>());
            for (n, eye, yaw, pitch) in [("up", [5., 3.9, 1.], -1.5708, 0.), ("down", [-1., 5.65, 1.], 1.5708, -0.35)] { save(&format!("flight-{with}-{n}"), &render_look(&map, eye, yaw, pitch, [640, 400], [640, 400])); }
        }
    }
    fn save(name: &str, im: &ColorImage) {
        let mut o = format!("P6 {} {} 255\n", im.size[0], im.size[1]).into_bytes(); for p in &im.pixels { o.extend([p.r(), p.g(), p.b()]); }
        std::fs::write(format!("/root/.cache/bdrpg/review-i291-r1b/{}{name}.ppm", std::env::var("TAG").unwrap_or_default()), o).unwrap();
    }
}
