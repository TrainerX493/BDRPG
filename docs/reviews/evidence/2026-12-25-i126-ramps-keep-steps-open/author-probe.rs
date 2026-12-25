use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Spec {
    /// cell, wall_h, wall_t, elev, door_w, door_h, step, eye, body_h, body_w
    pub dims: [u32; 10],
    pub exterior: bool,
    pub floors: Vec<(u64, [i32; 3], bool)>,
    pub bounds: Vec<(u64, usize, u8)>,
    pub roofs: Vec<([i64; 2], [i64; 2], i32)>,
}

#[derive(Clone, Debug)]
pub struct Solid {
    pub cause: String,
    pub tag: &'static str,
    pub min: [f64; 3],
    pub max: [f64; 3],
    /// For a floor: height at the low and the high end along an axis.
    pub sheet: Option<(usize, f64, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub cause: Option<String>,
    pub route: Vec<[f64; 3]>,
    pub ramp: bool,
    pub ramps: bool,
}

#[derive(Clone, Debug)]
pub struct Out {
    pub ways: BTreeMap<(u64, u64), Way>,
    pub ramps: BTreeMap<u64, u64>,
    pub occ: BTreeMap<u64, String>,
    pub stand: BTreeMap<u64, [f64; 3]>,
    pub solids: Vec<Solid>,
    pub body: [f64; 2],
}

macro_rules! kernel {
    ($name:ident, $k:ident) => {
        pub mod $name {
            use super::{Out, Solid, Spec, Way};
            use std::collections::{BTreeMap, BTreeSet};
            use $k::dungeon::*;
            use $k::layout::*;
            use $k::metrics::Dimensions;
            use $k::navigation::*;
            use $k::spatial::{Cell, Elevation, Side};

            pub fn compile(s: &Spec) -> Option<Out> {
                let level = |t| Elevation::from_tenths(t).unwrap();
                let d = s.dims;
                let dims = Dimensions {
                    cell_mm: d[0],
                    wall_height_mm: d[1],
                    wall_thickness_mm: d[2],
                    elevation_mm: d[3],
                    door_width_mm: d[4],
                    door_height_mm: d[5],
                    step_mm: d[6],
                    eye_mm: d[7],
                    body_height_mm: d[8],
                    body_width_mm: d[9],
                };
                let mut edits = vec![Edit::SetDimensions(dims), Edit::SetExteriorWalls(s.exterior)];
                for &(id, [x, z, t], smooth) in &s.floors {
                    edits.push(Edit::Paint(NodeId(id), Cell { x, z, level: level(t) }));
                    edits.push(Edit::SetSmoothUphill(NodeId(id), smooth));
                }
                for (i, &(id, side, kind)) in s.bounds.iter().enumerate() {
                    let kind = [BoundaryKind::Wall, BoundaryKind::Door, BoundaryKind::Opening][kind as usize];
                    edits.push(Edit::SetBoundary(
                        NodeId(id),
                        Side::ALL[side],
                        Boundary { id: BoundaryId(i as u64 + 1), kind },
                    ));
                }
                for (i, &(min, max, t)) in s.roofs.iter().enumerate() {
                    edits.push(Edit::Layout(LayoutEdit::AddSurface(
                        SurfaceId(i as u64 + 1),
                        Surface { min, max, level: level(t) },
                    )));
                }
                let map = Dungeon::default().edited(&edits).ok()?.compile();
                let ramps: BTreeMap<u64, u64> =
                    map.ramps().values().map(|r| (r.from.0, r.to.0)).collect();
                let touched: BTreeSet<u64> = ramps.iter().flat_map(|(a, b)| [*a, *b]).collect();
                let mut ways = BTreeMap::new();
                for (&id, link) in map.links() {
                    let route = map.walk_route(id).unwrap();
                    let (a, b) = (link.from.0, link.to.0);
                    ways.insert(
                        (a, b),
                        Way {
                            cause: match map.traversal(id).unwrap() {
                                Traversal::Walk => None,
                                Traversal::Blocked(c) => Some(format!("{c:?}")),
                                _ => unreachable!(),
                            },
                            route: route.points().to_vec(),
                            ramp: touched.contains(&a) || touched.contains(&b),
                            ramps: !ramps.is_empty(),
                        },
                    );
                }
                let mut solids = Vec::new();
                for p in map.boundaries() {
                    for (i, b) in p.blocks.iter().enumerate() {
                        solids.push(Solid {
                            cause: format!("{:?}", Obstruction::AuthoredBoundary(p.edge, p.boundary.id)),
                            tag: if p.blocks.len() == 1 { "painted wall" } else if i == 2 { "door lintel" } else { "door jamb" },
                            min: b.min,
                            max: b.max,
                            sheet: None,
                        });
                    }
                }
                for (e, b) in map.generated_walls() {
                    solids.push(Solid {
                        cause: format!("{:?}", Obstruction::GeneratedWall(*e)),
                        tag: "automatic wall",
                        min: b.min,
                        max: b.max,
                        sheet: None,
                    });
                }
                let c = f64::from(d[0]) / 1000.0;
                let h = |t: i32| f64::from(t) * f64::from(d[3]) / 10_000.0;
                let at: BTreeMap<u64, [i32; 3]> = s.floors.iter().map(|f| (f.0, f.1)).collect();
                for (&id, &[x, z, t]) in &at {
                    let cause = format!("{:?}", Obstruction::Surface(SurfaceRef::Floor(NodeId(id))));
                    let lo = [f64::from(x) * c, h(t), f64::from(z) * c];
                    let hi = [f64::from(x + 1) * c, h(t), f64::from(z + 1) * c];
                    // Heights at the two faces and the center, along the axis of its ramps.
                    let mut axis = None;
                    let mut face = [h(t); 2];
                    for (&a, &b) in &ramps {
                        let other = if a == id { b } else if b == id { a } else { continue };
                        let o = at[&other];
                        let ax = if o[0] != x { 0 } else { 2 };
                        assert!(axis.is_none_or(|v| v == ax));
                        axis = Some(ax);
                        let up = if ax == 0 { o[0] > x } else { o[1] > z };
                        face[usize::from(up)] = (h(t) + h(o[2])) / 2.0;
                    }
                    let Some(ax) = axis else {
                        solids.push(Solid { cause, tag: "flat floor", min: lo, max: hi, sheet: Some((0, h(t), h(t))) });
                        continue;
                    };
                    let mid = (lo[ax] + hi[ax]) / 2.0;
                    for (i, ends) in [(0, [face[0], h(t)]), (1, [h(t), face[1]])] {
                        let (mut a, mut b) = (lo, hi);
                        if i == 0 { b[ax] = mid } else { a[ax] = mid }
                        solids.push(Solid {
                            cause: cause.clone(),
                            tag: if ends[0] == ends[1] { "flat half of a ramp tile" } else { "ramp" },
                            min: a,
                            max: b,
                            sheet: Some((ax, ends[0], ends[1])),
                        });
                    }
                }
                for (i, &(a, b, t)) in s.roofs.iter().enumerate() {
                    let u = |n: i64| n as f64 * c / 4.0;
                    solids.push(Solid {
                        cause: format!("{:?}", Obstruction::Surface(SurfaceRef::Custom(SurfaceId(i as u64 + 1)))),
                        tag: "custom roof",
                        min: [u(a[0]), h(t), u(a[1])],
                        max: [u(b[0]), h(t), u(b[1])],
                        sheet: Some((0, h(t), h(t))),
                    });
                }
                Some(Out {
                    ways,
                    ramps,
                    occ: map.obstructed_floors().iter().map(|(k, v)| (k.0, format!("{v:?}"))).collect(),
                    stand: at.keys().map(|&k| (k, map.standing_center(NodeId(k)).unwrap())).collect(),
                    solids,
                    body: [f64::from(d[9]) / 1000.0, f64::from(d[8]) / 1000.0],
                })
            }
        }
    };
}
kernel!(old, bdrpg_old);
kernel!(new, bdrpg);

const EPS: f64 = 1e-9;

/// First time in 0..=1 at which the body, moving straight from a to b, overlaps the solid.
/// Written from the authored geometry; shares nothing with the kernel's sweep.
fn contact(s: &Solid, a: [f64; 3], b: [f64; 3], [w, h]: [f64; 2]) -> Option<f64> {
    let at = |t: f64| -> [f64; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) };
    let mut cuts = vec![0.0, 1.0];
    for i in [0, 2] {
        let v = b[i] - a[i];
        if v != 0.0 {
            for edge in [s.min[i], s.max[i]] {
                for side in [-w / 2.0, w / 2.0] {
                    let t = (edge - side - a[i]) / v;
                    if 0.0 < t && t < 1.0 {
                        cuts.push(t);
                    }
                }
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    // Every function here is positive exactly when the body and the solid overlap.
    let margins = |p: [f64; 3]| -> [f64; 6] {
        let (low, high) = match s.sheet {
            None => (s.min[1], s.max[1]),
            Some((ax, y0, y1)) => {
                let (l, r) = (s.min[ax], s.max[ax]);
                let y = |v: f64| y0 + (y1 - y0) * (v.clamp(l, r) - l) / (r - l);
                let (p0, p1) = (y(p[ax] - w / 2.0), y(p[ax] + w / 2.0));
                (p0.min(p1), p0.max(p1))
            }
        };
        [
            p[0] + w / 2.0 - s.min[0],
            s.max[0] - p[0] + w / 2.0,
            p[2] + w / 2.0 - s.min[2],
            s.max[2] - p[2] + w / 2.0,
            p[1] + h - low,
            high - p[1],
        ]
    };
    for c in cuts.windows(2) {
        let (f, g) = (margins(at(c[0])), margins(at(c[1])));
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        for i in 0..6 {
            let (x, y) = (f[i] - EPS, g[i] - EPS);
            match (x > 0.0, y > 0.0) {
                (true, true) => {}
                (false, false) => lo = 2.0,
                (false, true) => lo = lo.max(-x / (y - x)),
                (true, false) => hi = hi.min(x / (x - y)),
            }
        }
        if lo + 1e-12 < hi {
            return Some(c[0] + (c[1] - c[0]) * lo);
        }
    }
    None
}

/// EPS delays a contact by EPS / (closing speed). In meters along the route that is at most
/// 1e-9 / 0.002 (one tick of 10 mm over a 5 m cell), whatever the leg's length.
const NEAR: f64 = 2e-6;

/// The first contacts along a route: (meters along it, solid), earliest first.
fn contacts<'a>(out: &'a Out, route: &[[f64; 3]]) -> Vec<(f64, &'a Solid)> {
    let mut starts = vec![0.0];
    for p in route.windows(2) {
        let length = (0..3).map(|i| (p[1][i] - p[0][i]).powi(2)).sum::<f64>().sqrt();
        starts.push(starts[starts.len() - 1] + length);
    }
    let mut found: Vec<_> = out
        .solids
        .iter()
        .filter_map(|s| {
            route
                .windows(2)
                .enumerate()
                .find_map(|(i, p)| contact(s, p[0], p[1], out.body).map(|t| (starts[i] + t * (starts[i + 1] - starts[i]), s)))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

fn lift(route: &[[f64; 3]]) -> f64 {
    route
        .windows(2)
        .filter(|p| p[0][0] == p[1][0] && p[0][2] == p[1][2])
        .map(|p| (p[0][1] - p[1][1]).abs())
        .fold(0.0, f64::max)
}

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
    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

const DEFAULT: [u32; 10] = [2000, 3000, 200, 250, 1200, 2200, 250, 1650, 1800, 500];

fn edge(at: [i32; 3], side: usize) -> (bool, i32, i32, i32) {
    // Side::ALL is North, East, South, West; checked against the kernel by EdgeOccupied.
    let [x, z, t] = at;
    match side {
        0 => (true, x, z, t),
        1 => (false, x + 1, z, t),
        2 => (true, x, z + 1, t),
        _ => (false, x, z, t),
    }
}

fn generate(r: &mut Random, custom: bool, round: bool) -> Spec {
    let mut dims = DEFAULT;
    if custom {
        dims[0] = r.pick(&[2000, 1999, 1601, 1000, 3000, 5000]);
        dims[1] = r.pick(&[3000, 2500, 4000, 2300]);
        dims[2] = r.pick(&[200, 1, 101, 300]);
        dims[3] = r.pick(&[250, 251, 100, 400, 300]);
        dims[4] = r.pick(&[1200, 900, 600]).min(dims[0] - 2);
        dims[5] = r.pick(&[2200, 2000, 1850, 2299]);
        dims[6] = r.pick(&[250, 1, 60, 400, 1000, 1750, 100_000]);
        dims[8] = r.pick(&[1800, 1000, 1650, 2100]);
        dims[7] = dims[8].min(1650);
        dims[9] = r.pick(&[500, 500, 333, 1, 800, 1200, 1500]).min(dims[0] - dims[2]);
    }
    let size = 4;
    let mut floors = Vec::new();
    let mut id = 0;
    for z in 0..size {
        for x in 0..size {
            let n = r.pick(&[0, 1, 1, 1, 1, 1, 2, 2, 2, 3]);
            let mut t = r.pick(&[0, 0, 0, 1, 3, 6, 10, 10, 12, 20, 30, 40, 50, 60, 70, 71]);
            for _ in 0..n {
                id += 1;
                floors.push((id, [x, z, t], r.chance(55)));
                t += r.pick(&[10, 60, 70, 72, 73, 75, 77, 80, 84, 88, 90, 100, 110, 120, 130, 150]);
            }
        }
    }
    if round {
        // Whole tenths of the toolbar only, one floor per place.
        let mut seen = BTreeSet::new();
        floors.iter_mut().for_each(|f| f.1[2] = f.1[2] / 10 * 10);
        floors.retain(|f| seen.insert(f.1));
    }
    let mut edges = BTreeSet::new();
    let mut bounds = Vec::new();
    for &(id, at, _) in &floors {
        for side in 0..4 {
            if r.chance(14) && edges.insert(edge(at, side)) {
                bounds.push((id, side, r.pick(&[0, 0, 0, 1, 1, 1, 1, 2])));
            }
        }
    }
    let mut roofs = Vec::new();
    if r.chance(35) {
        for _ in 0..1 + r.below(2) {
            let min = [r.below(15) as i64, r.below(15) as i64];
            let max = [min[0] + 1 + r.below(4) as i64, min[1] + 1 + r.below(4) as i64];
            let t = r.pick(&[72, 73, 74, 76, 80, 85, 90, 100, 120]);
            roofs.push((min, max, if round { (t + 9) / 10 * 10 } else { t }));
        }
    }
    Spec { dims, exterior: r.chance(60), floors, bounds, roofs }
}

fn plain(s: &Spec) -> Spec {
    let mut p = s.clone();
    p.floors.iter_mut().for_each(|f| f.2 = false);
    p
}

/// Why a way that is open without ramps is blocked with them.
fn kind(new: &Out, flat: &Out, key: (u64, u64)) -> String {
    let way = &new.ways[&key];
    let cause = way.cause.as_ref().unwrap();
    let hits = contacts(new, &way.route);
    let hit = hits.iter().find(|h| &h.1.cause == cause).map(|h| h.1);
    let moved = way.route != flat.ways[&key].route;
    let tag = hit.map_or("NO CONTACT", |h| h.tag);
    let standing = [key.0, key.1].iter().any(|n| new.occ.contains_key(n));
    format!(
        "{} / {}{}",
        tag,
        if moved { "the way itself is on a ramp" } else { "the way touches no ramp" },
        if standing { " / no room to stand at an end" } else { "" }
    )
}

fn closed(s: &Spec) -> Vec<(String, (u64, u64))> {
    let (Some(n), Some(f)) = (new::compile(s), new::compile(&plain(s))) else {
        return vec![];
    };
    n.ways
        .iter()
        .filter(|(k, w)| w.cause.is_some() && f.ways[k].cause.is_none())
        .map(|(k, _)| (kind(&n, &f, *k), *k))
        .collect()
}

fn shrink(mut s: Spec, what: &str) -> Spec {
    let ok = |s: &Spec| closed(s).iter().any(|c| c.0 == what);
    loop {
        let mut tries: Vec<Spec> = Vec::new();
        for i in 0..s.floors.len() {
            let mut t = s.clone();
            let id = t.floors.remove(i).0;
            t.bounds.retain(|b| b.0 != id);
            tries.push(t);
        }
        for i in 0..s.bounds.len() {
            let mut t = s.clone();
            t.bounds.remove(i);
            tries.push(t);
        }
        for i in 0..s.roofs.len() {
            let mut t = s.clone();
            t.roofs.remove(i);
            tries.push(t);
        }
        for i in 0..s.floors.len() {
            if s.floors[i].2 {
                let mut t = s.clone();
                t.floors[i].2 = false;
                tries.push(t);
            }
        }
        if s.exterior {
            let mut t = s.clone();
            t.exterior = false;
            tries.push(t);
        }
        match tries.into_iter().find(|t| ok(t)) {
            Some(t) => s = t,
            None => return s,
        }
    }
}

fn main() {
    let count: usize = std::env::args().nth(1).map_or(3000, |a| a.parse().unwrap());
    for (label, custom, round, seed) in [
        ("default sizes", false, false, 20261225),
        ("custom sizes", true, false, 97162),
        ("default sizes, whole tenths only", false, true, 324),
    ] {
        let mut r = Random(seed);
        let mut n: BTreeMap<String, usize> = BTreeMap::new();
        let mut kinds: BTreeMap<String, (usize, Spec)> = BTreeMap::new();
        let mut renames: BTreeMap<String, usize> = BTreeMap::new();
        let mut highest = (0.0, None);
        let mut bump = |k: &str| *n.entry(k.into()).or_default() += 1;
        let mut done = 0;
        while done < count {
            let spec = generate(&mut r, custom, round);
            let (Some(o), Some(m)) = (old::compile(&spec), new::compile(&spec)) else {
                bump("maps refused by an edit (skipped)");
                continue;
            };
            done += 1;
            let f = new::compile(&plain(&spec)).unwrap();
            // The stored step size changes nothing at all.
            for step_mm in [1, 250, 100_000] {
                let mut other = spec.clone();
                other.dims[6] = step_mm;
                let other = new::compile(&other).unwrap();
                assert_eq!(other.ways, m.ways, "step_mm {step_mm} {spec:?}");
                assert_eq!((&other.ramps, &other.occ, &other.stand), (&m.ramps, &m.occ, &m.stand));
                bump("maps compared at another step_mm, all ways equal");
            }
            let step = f64::from(spec.dims[6]) / 1000.0;
            assert_eq!(o.ramps, m.ramps);
            assert_eq!(o.occ, m.occ);
            assert_eq!(o.stand, m.stand);
            assert!(o.ways.keys().eq(m.ways.keys()) && f.ways.keys().eq(m.ways.keys()));
            // Standing, by the separate oracle.
            for (id, p) in &m.stand {
                let hit = m.solids.iter().any(|s| contact(s, *p, *p, m.body).is_some());
                assert_eq!(hit, m.occ.contains_key(id), "standing {id} {spec:?}");
            }
            for (key, way) in &m.ways {
                let (was, flat) = (&o.ways[key], &f.ways[key]);
                assert_eq!(was.route, way.route);
                bump("ways");
                if way.ramp {
                    bump("ways on a ramp tile");
                }
                let hits = contacts(&m, &way.route);
                match &way.cause {
                    None => {
                        assert!(hits.is_empty(), "open but touched {key:?} {hits:?} {spec:?}");
                        let up = lift(&way.route);
                        if way.ramp && up > highest.0 {
                            highest = (up, Some((spec.clone(), *key)));
                        }
                    }
                    Some(cause) => {
                        let first = hits.first().unwrap_or_else(|| panic!("no contact {key:?} {spec:?}"));
                        assert!(
                            hits.iter().any(|h| &h.1.cause == cause && h.0 <= first.0 + NEAR),
                            "wrong first contact {key:?} {cause} {hits:?} {spec:?}"
                        );
                        bump("blocked now, each by a real first contact");
                        if way.ramp {
                            bump("  of those, on a ramp tile");
                        }
                    }
                }
                match (&was.cause, &way.cause) {
                    (None, None) => bump("open before and now"),
                    (None, Some(_)) => panic!("newly blocked {key:?} {spec:?}"),
                    (Some(c), None) => {
                        bump("opened by the change");
                        assert!(way.ramp && lift(&way.route) > step && c.contains("Floor"), "{spec:?}");
                    }
                    (Some(a), Some(b)) if a == b => bump("blocked before and now, same cause"),
                    (Some(a), Some(b)) => {
                        bump("blocked before and now, other cause named");
                        assert!(way.ramp && lift(&way.route) > step && a.contains("Floor"), "{spec:?}");
                        let t = hits.iter().find(|h| &h.1.cause == b).unwrap().1.tag;
                        *renames.entry(t.into()).or_default() += 1;
                    }
                }
                match (&flat.cause, &way.cause) {
                    (None, Some(_)) => {
                        bump("open without ramps, blocked with them");
                        let k = kind(&m, &f, *key);
                        let e = kinds.entry(k).or_insert_with(|| (0, spec.clone()));
                        e.0 += 1;
                    }
                    (Some(_), None) => bump("blocked without ramps, open with them"),
                    _ => {}
                }
                if flat.cause.is_none() && was.cause.is_some() {
                    bump("OLD RULE: open without ramps, blocked with them");
                }
            }
            if !m.ramps.is_empty() {
                bump("maps with a ramp");
            }
        }
        println!("== {label}: {done} maps");
        for (k, v) in &n {
            println!("{v:>8}  {k}");
        }
        println!("cause named now where the old rule named the higher floor: {renames:?}");
        let (up, spec) = &highest;
        println!("highest lift on a ramp tile that is open: {up} m, dims {:?}", spec.as_ref().unwrap().0.dims);
        if let Some((s, k)) = spec {
            let pick: Vec<_> = s.floors.iter().filter(|f| f.0 == k.0 || f.0 == k.1).collect();
            println!("  way {k:?} between {pick:?}");
        }
        for (k, (v, s)) in &kinds {
            let small = shrink(s.clone(), k);
            println!("{v:>8}  {k}\n          e.g. {small:?}\n          {:?}", closed(&small));
        }
    }
}
