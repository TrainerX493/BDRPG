
#[cfg(test)]
mod r1probe {
    use super::*;
    use bdrpg::dungeon::{Boundary, BoundaryId, Dungeon, Edit, NodeId};
    use bdrpg::metrics::Dimensions;
    use bdrpg::spatial::{Cell, Elevation, Side};
    fn at(x: i32, z: i32, t: i32) -> Cell { Cell { x, z, level: Elevation::from_tenths(t).unwrap() } }
    struct R(u64);
    impl R { fn n(&mut self, k: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) % k }
             fn f(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.n(1 << 40) as f64 / (1u64 << 40) as f64 } }
    fn bnd(id: u64, s: Side, b: u64, kind: BoundaryKind) -> Edit { Edit::SetBoundary(NodeId(id), s, Boundary { id: BoundaryId(b), kind }) }

    /// Depth from projecting a sloped part against clipping by six half-spaces.
    #[test]
    fn oracle_depth() {
        let mut r = R(0x9e3779b97f4a7c15);
        let (mut worst, mut wrong, mut hits, mut total) = (0f64, 0usize, 0usize, 0usize);
        for case in 0..4000 {
            let axis = if r.n(2) == 0 { 0 } else { 2 };
            let mut min = [r.f(-3., 3.), 0., r.f(-3., 3.)];
            let mut max = min;
            max[axis] += r.f(0.3, 2.); max[2 - axis] += r.f(0.05, 0.4);
            let g = |r: &mut R| if r.n(3) == 0 { 0. } else { r.f(-0.9, 0.9) };
            let foot = Plane { axis, start: min[axis], height: r.f(-2., 1.), grade: g(&mut r) };
            let crest = Plane { axis, start: min[axis], height: foot.height + r.f(1., 3.5), grade: g(&mut r) };
            min[1] = foot.height_at(min[axis]).min(foot.height_at(max[axis]));
            max[1] = crest.height_at(min[axis]).max(crest.height_at(max[axis]));
            let block = Block { min, max };
            let eye = [r.f(-5., 5.), r.f(-4., 5.), r.f(-5., 5.)];
            let yaw = r.f(-3.14, 3.14);
            let pa = if case % 2 == 0 { 0. } else { r.f(-1.5, 1.5) };
            let size = [48, 36];
            let (sin, cos) = yaw.sin_cos();
            let focal = 24. / 40_f64.to_radians().tan();
            let pitch = Pitch::new(pa);
            let far = 48.;
            let rays: Vec<[f64; 2]> = (0..size[0]).map(|x| { let o = (x as f64 + 0.5 - 24.) / focal;
                if pitch.is_some() { [cos * o, sin * o] } else { [sin + cos * o, -cos + sin * o] } }).collect();
            let mut frame = Frame { depth: vec![far; size[0] * size[1]], image: ColorImage::filled(size, VOID), eye, sin, cos, focal, far, rays, pitch, elevation_increment: 0.25, texels_per_pixel: [1.; 2] };
            frame.project(block, Material::Wall(WALL), Some(Profile::Wall { foot, crest }));
            let (ps, pc) = pa.sin_cos();
            for row in 0..size[1] { for col in 0..size[0] {
                let s = (18. - row as f64 - 0.5) / focal;
                let o = (col as f64 + 0.5 - 24.) / focal;
                let f = pc - s * ps;
                let d = [sin * f + cos * o, ps + s * pc, -cos * f + sin * o];
                let (mut t0, mut t1) = (0f64, far);
                let mut clip = |a: f64, b: f64| { // a + b t >= 0
                    if b > 0. { t0 = t0.max(-a / b) } else if b < 0. { t1 = t1.min(-a / b) } else if a < 0. { t1 = -1. } };
                for i in [0, 2] { clip(eye[i] - min[i], d[i]); clip(max[i] - eye[i], -d[i]); }
                clip(eye[1] - foot.height_at(eye[axis]), d[1] - foot.grade * d[axis]);
                clip(crest.height_at(eye[axis]) - eye[1], crest.grade * d[axis] - d[1]);
                let want = if t1 - t0 > 0. && t0 > 0. { t0 } else { far };
                let inside = t1 > t0 && t0 == 0.;
                if inside { continue; }
                total += 1;
                let got = frame.depth[row * size[0] + col];
                if want < far { hits += 1; }
                if (got < far) != (want < far) { if (t1 - t0).abs() > 1e-6 { wrong += 1; if wrong < 5 { println!("case {case} pitch {pa} got {got} want {want} t {t0} {t1}"); } } }
                else if want < far { worst = worst.max((got - want).abs()); }
            } }
        }
        println!("oracle: {total} rays, {hits} hits, {wrong} wrong, worst depth error {worst:e}");
    }

    // True surface height range of floor id along its flank edge at a station.
    fn surf(map: &CompiledMap, id: NodeId, p: [f64; 2]) -> f64 {
        let mut y = map.dimensions().height(map.floors()[&id].level);
        for ramp in map.ramps().values() {
            if ![ramp.from, ramp.to].contains(&id) { continue; }
            let pl = Plane::ramp(ramp); let q = p[pl.axis / 2];
            if q >= ramp.bounds.min[pl.axis] - 1e-9 && q <= ramp.bounds.max[pl.axis] + 1e-9 { y = pl.height_at(q); }
        }
        y
    }

    #[test]
    fn random_maps() {
        let mut r = R(77);
        let (mut walls, mut pierce, mut below, mut foot_gap, mut short) = (0, 0, 0, 0, 0);
        let mut crossed = 0;
        for _ in 0..3000 {
            let auto = r.n(2) == 0;
            let mut e = vec![Edit::SetExteriorWalls(auto)];
            let mut id = 0;
            let mut cells: Vec<(u64, Cell)> = vec![];
            for storey in 0..(1 + r.n(2) as i32) { for x in 0..3 { for z in 0..3 {
                if r.n(5) == 0 { continue; }
                id += 1; let c = at(x, z, storey * (130 + 10 * r.n(6) as i32) + 10 * r.n(6) as i32);
                if cells.iter().any(|(_, d)| *d == c) { continue; }
                cells.push((id, c)); e.push(Edit::Paint(NodeId(id), c));
                if r.n(5) != 0 { e.push(Edit::SetSmoothUphill(NodeId(id), true)); }
            } } }
            let mut b = 0; let mut used = vec![];
            for &(id, c) in &cells { for s in Side::ALL { if r.n(3) == 0 { let ed = c.edge(s); if used.contains(&ed) { continue; } used.push(ed); b += 1;
                let k = match r.n(6) { 0 => BoundaryKind::Door, 1 => BoundaryKind::Opening, _ => BoundaryKind::Wall }; e.push(bnd(id, s, b, k)); } } }
            let Ok(d) = Dungeon::default().edited(&e) else { continue };
            let map = d.compile();
            let slopes = grade_walls::slopes(&map, &[], [0.; 3], f64::INFINITY);
            for &(id, c) in &cells { for side in Side::ALL {
                let edge = c.edge(side); if !slopes.contains_key(&edge) { continue; }
                let plan = map.boundaries().iter().find(|p| p.edge == edge);
                let door = plan.is_some_and(|p| p.boundary.kind == BoundaryKind::Door);
                let blocks: Vec<Block> = plan.map_or_else(|| vec![map.generated_walls()[&edge]], |p| p.blocks.clone());
                let mut parts = vec![];
                grade_walls::draw(&map, &slopes, edge, &blocks, |b, p| parts.push((b, p)));
                let [s, en] = edge.endpoints(); let axis = if s[0] == en[0] { 2 } else { 0 }; let i = axis / 2;
                let far = c.neighbor(side).map(|n| (n.x, n.z));
                walls += 1;
                for k in [0.01, 0.2, 0.45, 0.55, 0.8, 0.99] {
                    let along = (s[i] as f64 + k) * 2.; let mut p = [s[0] as f64 * 2., s[1] as f64 * 2.]; p[i] = along;
                    let Some((bb, prof)) = parts.iter().find(|(b, _)| b.min[axis] <= along && along <= b.max[axis]) else { continue };
                    let (foot, crest) = match prof { Some(Profile::Wall { foot, crest }) => (foot.height_at(along), crest.height_at(along)), _ => (bb.min[1], bb.max[1]) };
                    let base = map.dimensions().height(c.level);
                    let own = surf(&map, NodeId(id), p);
                    let mut lintel = door && (0.2..0.8).contains(&k); 
                    if door && k == 0.2 { lintel = false; }
                    if !lintel && foot > own + 1e-9 { foot_gap += 1; }
                    let mut flattened = false;
                    for &(o, oc) in &cells {
                        let same = (oc.x, oc.z) == (c.x, c.z); let beside = Some((oc.x, oc.z)) == far;
                        if !(same || beside) || oc.level <= c.level { continue; }
                        let y = surf(&map, NodeId(o), p);
                        if y >= base + 3. - 1e-9 && crest > y + 1e-6 { pierce += 1;
                            let pl = map.ramps().values().find(|q| [q.from, q.to].contains(&NodeId(o))).map(|q| Plane::ramp(q).axis);
                            if pl != Some(axis) { crossed += 1; } else { println!("same-axis pierce {c:?} {side:?} {oc:?} crest {crest} y {y}"); } }
                        if y < crest + 1.1 { flattened = true; }
                    }
                    if crest < own + 3. - 1e-9 { if !flattened { short += 1; println!("short {c:?} {side:?} {k} crest {crest} own {own} door {door}"); } }
                    // Foot below the lower of the surfaces it stands on.
                    let f = cells.iter().find(|(_, oc)| Some((oc.x, oc.z)) == far && oc.level == c.level).map(|(o, _)| surf(&map, NodeId(*o), p));
                    if foot < own.min(f.unwrap_or(own)).min(base) - 1e-9 { below += 1; }
                }
            } }
        }
        println!("walls {walls} pierce samples {pierce} (upper floor not on this axis {crossed}) foot gaps {foot_gap} below {below} short {short}");
    }

    fn save(name: &str, im: &ColorImage) {
        use std::io::Write;
        let mut f = std::fs::File::create(format!("/root/.cache/bdrpg/review-i291-r1/{name}.ppm")).unwrap();
        write!(f, "P6 {} {} 255\n", im.size[0], im.size[1]).unwrap();
        for p in &im.pixels { f.write_all(&[p.r(), p.g(), p.b()]).unwrap(); }
    }
    fn look(map: &CompiledMap, name: &str, eye: [f64; 3], t: [f64; 3], tilt: bool) {
        let (dx, dz) = (t[0] - eye[0], t[2] - eye[2]);
        let p = if tilt { (t[1] - eye[1]).atan2(dx.hypot(dz)) } else { 0. };
        save(name, &render_look(map, eye, dx.atan2(-dz), p, [640, 400], [640, 400]));
    }

    #[test]
    fn crossing_ramp_above() {
        // A climbs north. Above it a ramp descends to the east, over the same wall.
        for (below, above) in [([0, 50], [150, 90]), ([0, 70], [160, 90]), ([-120, -50], [40, -30])] {
        let map = Dungeon::default().edited(&[
            Edit::SetExteriorWalls(false),
            Edit::Paint(NodeId(1), at(0, 0, below[0])), Edit::Paint(NodeId(2), at(0, -1, below[1])),
            Edit::SetSmoothUphill(NodeId(1), true),
            bnd(1, Side::East, 1, BoundaryKind::Wall), bnd(2, Side::East, 2, BoundaryKind::Wall),
            Edit::Paint(NodeId(3), at(0, 0, above[0])), Edit::Paint(NodeId(4), at(1, 0, above[1])),
            Edit::SetSmoothUphill(NodeId(4), true),
        ]).unwrap().compile();
        let slopes = grade_walls::slopes(&map, &[], [0.; 3], f64::INFINITY);
        let base = map.dimensions().height(at(0, 0, below[0]).level);
        println!("{below:?} {above:?} ramps {} links {:?} slope {:?} base {base} upper at edge {}", map.ramps().len(),
            map.links().keys().map(|l| (*l, map.traversal(*l).cloned())).collect::<Vec<_>>(), slopes.get(&at(0, 0, below[0]).edge(Side::East)), surf(&map, NodeId(3), [2., 1.]));
        }
    }

    #[test]
    fn pictures() {
        let map = Dungeon::default().edited(&[
            Edit::SetExteriorWalls(false),
            Edit::Paint(NodeId(1), at(0, 0, 0)), Edit::Paint(NodeId(2), at(0, -1, 70)), Edit::Paint(NodeId(5), at(0, 1, 0)),
            Edit::SetSmoothUphill(NodeId(1), true),
            bnd(1, Side::East, 1, BoundaryKind::Wall), bnd(2, Side::East, 2, BoundaryKind::Wall),
            Edit::Paint(NodeId(3), at(0, 0, 160)), Edit::Paint(NodeId(4), at(1, 0, 90)), Edit::Paint(NodeId(6), at(-1, 0, 160)),
            Edit::SetSmoothUphill(NodeId(4), true),
        ]).unwrap().compile();
        look(&map, "cross-above", [-1., 5.65, 1.], [2., 3.2, 0.6], true);
        look(&map, "cross-above-level", [-1., 5.65, 1.], [2., 3.2, 0.6], false);
        // Auto Wall lane under a stepped upper storey at exactly one wall height.
        let mut e = vec![Edit::SetExteriorWalls(true)];
        for (i, t) in [0, 0, 50, 100, 100].into_iter().enumerate() { let i = i as u64;
            e.push(Edit::Paint(NodeId(i + 1), at(0, -(i as i32), t))); e.push(Edit::Paint(NodeId(i + 11), at(0, -(i as i32), t + 120)));
            e.push(Edit::SetSmoothUphill(NodeId(i + 1), true)); }
        let map = Dungeon::default().edited(&e).unwrap().compile();
        println!("ceiling ramps {}", map.ramps().len());
        look(&map, "ceiling", [1., 1.65, 1.5], [2., 3.4, -2.5], true);
        // Uneven lane beside flat rooms, seen from the ramp and the room.
        let mut e = vec![Edit::SetExteriorWalls(false)]; let mut b = 0;
        for (i, t) in [0, 0, 60, 120, 120, 90, 40].into_iter().enumerate() { let i = i as u64;
            let id = NodeId(i + 1); e.push(Edit::Paint(id, at(0, -(i as i32), t))); e.push(Edit::SetSmoothUphill(id, true));
            for s in [Side::West, Side::East] { b += 1; e.push(bnd(i + 1, s, b, if i == 2 && s == Side::East { BoundaryKind::Door } else { BoundaryKind::Wall })); } }
        for i in [1, 2, 3] { e.push(Edit::Paint(NodeId(20 + i), at(1, -2, 60).neighbor(Side::East).map(|c| Cell { x: i as i32, ..c }).unwrap())); }
        for i in 1..3 { e.push(Edit::Paint(NodeId(30 + i), at(-(i as i32), -3, 120))); }
        let map = Dungeon::default().edited(&e).unwrap().compile();
        println!("lane ramps {}", map.ramps().len());
        look(&map, "lane-up", [1., 1.65, 1.], [1., 2.6, -5.], true);
        look(&map, "lane-down", [1., 4.65, -7.], [1., 2.5, 0.], true);
        look(&map, "lane-outside-east", [9., 3., 2.], [1., 3., -6.], true);
        look(&map, "lane-outside-west", [-8., 2., 0.], [1., 3., -6.], true);
        look(&map, "lane-top", [6., 12., 3.], [1., 3., -6.], true);
        look(&map, "room-door", [5., 3.15, -5.], [1., 3.15, -5.], false);
    }

    #[test]
    fn dims_extremes() {
        // Low walls and wide doors stay ordered and never panic.
        for (h, door, width) in [(500, 400, 1900), (300, 200, 1000), (3000, 2990, 1990)] {
            let map = Dungeon::default().edited(&[Edit::SetExteriorWalls(false), Edit::SetDimensions(Dimensions { wall_height_mm: h, door_height_mm: door, door_width_mm: width, ..Dimensions::default() }),
                Edit::Paint(NodeId(1), at(0, 0, 0)), Edit::Paint(NodeId(2), at(0, -1, 70)), Edit::SetSmoothUphill(NodeId(1), true),
                bnd(2, Side::East, 1, BoundaryKind::Door), bnd(1, Side::East, 2, BoundaryKind::Wall)]);
            let Ok(map) = map else { println!("{h} refused"); continue }; let map = map.compile();
            let s = grade_walls::slopes(&map, &[], [0.; 3], f64::INFINITY);
            println!("{h} ramps {} {:?}", map.ramps().len(), s.values().collect::<Vec<_>>());
            for p in [0., 0.4] { std::hint::black_box(render_look(&map, [-3., 1.65, 1.], 1.5, p, [160, 100], [160, 100])); }
        }
    }
}
