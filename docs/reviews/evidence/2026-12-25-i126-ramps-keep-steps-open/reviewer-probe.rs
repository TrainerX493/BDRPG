//! Independent oracle for walks beside ramps, and old kernel against new.
use new::navigation::{LinkId, Obstruction, Traversal, Travel};
use new::spatial::{Cell, Elevation, Side};
use new::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use new::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use new::metrics::Dimensions;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
struct Spec {
    dims: [u32; 10], // cell wall_h wall_t elev door_w door_h step eye body_h body_w
    sub: u16,
    exterior: bool,
    floors: Vec<(u64, i32, i32, i32, bool)>,
    bounds: Vec<(u64, u64, usize, u8)>, // id floor side kind
    customs: Vec<(u64, [i64; 2], [i64; 2], i32)>,
}

macro_rules! build {
    ($k:ident, $s:expr, $smooth:expr) => {{
        use $k::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
        use $k::layout::{LayoutEdit, Surface, SurfaceId};
        use $k::metrics::Dimensions;
        use $k::spatial::{Cell, Elevation, Side};
        let s: &Spec = $s;
        let d = s.dims;
        let mut e = vec![
            Edit::SetDimensions(Dimensions { cell_mm: d[0], wall_height_mm: d[1], wall_thickness_mm: d[2], elevation_mm: d[3],
                door_width_mm: d[4], door_height_mm: d[5], step_mm: d[6], eye_mm: d[7], body_height_mm: d[8], body_width_mm: d[9] }),
            Edit::SetExteriorWalls(s.exterior),
        ];
        if s.sub != 4 { e.push(Edit::Layout(LayoutEdit::SetSubdivisions(s.sub))); }
        for &(id, x, z, t, sm) in &s.floors {
            e.push(Edit::Paint(NodeId(id), Cell { x, z, level: Elevation::from_tenths(t).unwrap() }));
            if sm && $smooth { e.push(Edit::SetSmoothUphill(NodeId(id), true)); }
        }
        for &(id, f, side, k) in &s.bounds {
            let kind = [BoundaryKind::Wall, BoundaryKind::Door, BoundaryKind::Opening][k as usize];
            e.push(Edit::SetBoundary(NodeId(f), Side::ALL[side], Boundary { id: BoundaryId(id), kind }));
        }
        for &(id, min, max, t) in &s.customs {
            e.push(Edit::Layout(LayoutEdit::AddSurface(SurfaceId(id), Surface { min, max, level: Elevation::from_tenths(t).unwrap() })));
        }
        Dungeon::default().edited(&e)
    }};
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
    fn pick<T: Copy>(&mut self, a: &[T]) -> T { a[self.below(a.len())] }
    fn chance(&mut self, n: usize) -> bool { self.below(n) == 0 }
}

// ---------- oracle, exact, from authored records ----------
type R = (i128, i128); // num/den, den>0
fn cmp(a: R, b: R) -> std::cmp::Ordering {
    if let (Some(x), Some(y)) = (a.0.checked_mul(b.1), b.0.checked_mul(a.1)) { return x.cmp(&y) }
    // whole parts, then the rest upside down
    let (p, q) = (a.0.div_euclid(a.1), b.0.div_euclid(b.1));
    if p != q { return p.cmp(&q) }
    let (r, s) = (a.0.rem_euclid(a.1), b.0.rem_euclid(b.1));
    if r == 0 || s == 0 { return r.cmp(&s) }
    cmp((b.1, s), (a.1, r))
}
fn lt(a: R, b: R) -> bool { cmp(a, b).is_lt() }
fn eq(a: R, b: R) -> bool { cmp(a, b).is_eq() }

/// A box, slab or slanted patch. x/z in units U; y values in units mm10*Q. For a slanted
/// patch, y goes linearly from y0 at lo[axis] to y1 at hi[axis].
#[derive(Clone, Debug)]
struct Solid { who: Obstruction, rank: u8, lo: [i128; 2], hi: [i128; 2], bottom: i128, top: i128, slant: Option<(usize, i128, i128)> }

struct World { solids: Vec<Solid>, halves: BTreeMap<u64, [Solid; 2]>, w: i128, h: i128, cell: i128 }

fn world(s: &Spec, map: &new::navigation::CompiledMap, d: &Dungeon) -> World {
    let u = 2 * i128::from(s.sub); // units per mm
    let cell = i128::from(s.dims[0]) * u;
    let q = 2 * cell; // height scale
    let y = |t: i32| i128::from(t) * i128::from(s.dims[3]) * q;
    let mut solids = vec![];
    let th = i128::from(s.dims[2]) * u / 2;
    let wh = i128::from(s.dims[1]) * 10 * q;
    let mut wall = |who, rank, e: new::spatial::Edge, kind: u8| {
        let [[x0, z0], [x1, z1]] = e.endpoints();
        let axis = if x0 != x1 { 0 } else { 1 };
        let a = [i128::from(x0) * cell, i128::from(z0) * cell];
        let b = [i128::from(x1) * cell, i128::from(z1) * cell];
        let base = y(e.level().tenths());
        let mut add = |from: i128, to: i128, low: i128| {
            let mut lo = a; let mut hi = b;
            lo[axis] = a[axis] + from; hi[axis] = a[axis] + to;
            lo[1 - axis] -= th; hi[1 - axis] += th;
            solids.push(Solid { who, rank, lo, hi, bottom: base + low, top: base + wh, slant: None });
        };
        if kind == 0 { add(0, cell, 0) } else if kind == 1 {
            let jamb = (cell - i128::from(s.dims[4]) * u) / 2;
            add(0, jamb, 0); add(cell - jamb, cell, 0);
            add(jamb, cell - jamb, i128::from(s.dims[5]) * 10 * q);
        }
    };
    for (&e, b) in d.boundaries().iter() {
        let k = match b.kind { BoundaryKind::Wall => 0, BoundaryKind::Door => 1, BoundaryKind::Opening => 2 };
        wall(Obstruction::AuthoredBoundary(e, b.id), 0, e, k);
    }
    for &e in map.generated_walls().keys() { wall(Obstruction::GeneratedWall(e), 1, e, 0); }
    // tile -> (axis, rise toward low side, rise toward high side)
    let mut rises: BTreeMap<u64, (usize, [i128; 2])> = BTreeMap::new();
    for r in map.ramps().values() {
        let (axis, sign) = match r.ascent { Side::North => (1, 0), Side::East => (0, 1), Side::South => (1, 1), Side::West => (0, 0) };
        let dy = y(d.floors()[&r.to].level.tenths()) - y(d.floors()[&r.from].level.tenths());
        assert!(dy > 0);
        for (t, side, v) in [(r.from, sign, dy), (r.to, 1 - sign, -dy)] {
            let e = rises.entry(t.0).or_insert((axis, [0; 2]));
            assert_eq!(e.0, axis);
            assert_eq!(e.1[side], 0);
            e.1[side] = v;
        }
    }
    let mut halves = BTreeMap::new();
    for (&id, c) in d.floors().iter() {
        let lo = [i128::from(c.x) * cell, i128::from(c.z) * cell];
        let hi = [lo[0] + cell, lo[1] + cell];
        let base = y(c.level.tenths());
        let who = Obstruction::Surface(SurfaceRef::Floor(id));
        let (axis, r) = rises.get(&id.0).copied().unwrap_or((0, [0; 2]));
        let mk = |i: usize| {
            let (mut l, mut h) = (lo, hi);
            if i == 0 { h[axis] = lo[axis] + cell / 2 } else { l[axis] = lo[axis] + cell / 2 }
            let end = base + r[i] / 2;
            let (a, b) = if i == 0 { (end, base) } else { (base, end) };
            Solid { who, rank: if r[i] != 0 { 4 } else { 2 }, lo: l, hi: h, bottom: a.min(b), top: a.max(b), slant: (a != b).then_some((axis, a, b)) }
        };
        let pair = [mk(0), mk(1)];
        if rises.contains_key(&id.0) { solids.extend(pair.iter().cloned()); }
        else { solids.push(Solid { who, rank: 2, lo, hi, bottom: base, top: base, slant: None }); }
        halves.insert(id.0, pair);
    }
    for &(id, min, max, t) in &s.customs {
        let k = cell / i128::from(s.sub);
        assert_eq!(cell % i128::from(s.sub), 0);
        solids.push(Solid { who: Obstruction::Surface(SurfaceRef::Custom(SurfaceId(id))), rank: 3,
            lo: min.map(|v| i128::from(v) * k), hi: max.map(|v| i128::from(v) * k), bottom: y(t), top: y(t), slant: None });
    }
    World { solids, halves, w: i128::from(s.dims[9]) * u / 2, h: i128::from(s.dims[8]) * 10 * q, cell }
}

impl Solid {
    /// Lowest and highest y in the closed overlap with the box footprint (axis values), given it is nonempty.
    fn range(&self, at: [i128; 2], w: i128) -> (i128, i128) {
        let Some((axis, a, b)) = self.slant else { return (self.bottom, self.top) };
        let len = self.hi[axis] - self.lo[axis];
        let y = |p: i128| { let n = (b - a) * (p - self.lo[axis]); assert_eq!(n % len, 0); a + n / len };
        let l = (at[axis] - w).clamp(self.lo[axis], self.hi[axis]);
        let h = (at[axis] + w).clamp(self.lo[axis], self.hi[axis]);
        let (p, r) = (y(l), y(h));
        (p.min(r), p.max(r))
    }
    fn over(&self, at: [i128; 2], w: i128, axis: usize) -> bool { self.lo[axis] < at[axis] + w && at[axis] - w < self.hi[axis] }
}

/// Every solid touched on the way, with the first place on the way: (event, fraction).
fn oracle(w: &World, d: &Dungeon, from: NodeId, to: NodeId) -> (Vec<((usize, R), usize)>, i128) {
    let (a, b) = (d.floors()[&from], d.floors()[&to]);
    let center = |c: Cell| [i128::from(c.x) * w.cell + w.cell / 2, i128::from(c.z) * w.cell + w.cell / 2];
    let (p, q) = (center(a), center(b));
    let axis = usize::from(p[0] == q[0]);
    let sign = (q[axis] - p[axis]).signum();
    let at = |s: i128| { let mut v = p; v[axis] += sign * s; v };
    // places where anything changes
    let mut knots = BTreeSet::from([0, w.cell]);
    let supports: Vec<&Solid> = [from, to].iter().flat_map(|t| w.halves[&t.0].iter()).collect();
    let cross = 1 - axis;
    let near: Vec<(usize, &Solid)> = w.solids.iter().enumerate().filter(|(_, s)| s.over(p, w.w, cross)).collect();
    for s in supports.iter().copied().chain(near.iter().map(|x| x.1)) {
        for e in [s.lo[axis], s.hi[axis]] { for o in [-w.w, w.w] {
            let k = (e + o - p[axis]) * sign;
            if 0 < k && k < w.cell { knots.insert(k); }
        } }
    }
    let knots: Vec<_> = knots.into_iter().collect();
    let mut hits: Vec<((usize, R), usize)> = vec![];
    let mut prev: Option<i128> = None;
    let mut biggest = 0;
    let mut event = 0;
    for k in knots.windows(2) {
        let (l, r) = (k[0], k[1]);
        // supports under the body for all of the open piece; heights at both ends
        let feet: Vec<[i128; 2]> = supports.iter().filter(|s| s.over(at(l), w.w, axis) || s.over(at(r), w.w, axis))
            .filter(|s| { let m = |e: i128| (e - p[axis]) * sign; let (x, y) = (m(s.lo[axis]).min(m(s.hi[axis])), m(s.lo[axis]).max(m(s.hi[axis]))); x - w.w <= l && r <= y + w.w })
            .map(|s| [s.range(at(l), w.w).1, s.range(at(r), w.w).1]).collect();
        assert!(!feet.is_empty());
        let start = feet.iter().map(|f| f[0]).max().unwrap();
        if let Some(before) = prev { if before != start { let old = before;
            biggest = biggest.max((old - start).abs());
            let (lo, hi) = (old.min(start), old.max(start));
            for &(i, s) in &near {
                if !s.over(at(l), w.w, axis) { continue }
                let (b, t) = s.range(at(l), w.w);
                if lo < t && hi + w.h > b {
                    // first height of contact on the way, as a distance from old
                    let c = if start > old { (b - w.h - old).max(0) } else { (old - t).max(0) };
                    hits.push(((event, (c, hi - lo)), i));
                }
            }
            event += 1;
        } }
        for &(i, s) in &near {
            let m = |e: i128| (e - p[axis]) * sign;
            let (x, y) = (m(s.lo[axis]).min(m(s.hi[axis])), m(s.lo[axis]).max(m(s.hi[axis])));
            if !(x - w.w <= l && r <= y + w.w) { continue }
            let (b0, t0) = s.range(at(l), w.w);
            let (b1, t1) = s.range(at(r), w.w);
            let mut best: Option<R> = None;
            for f in &feet {
                // all other feet below top, this one's head above bottom
                let mut lo: R = (0, 1); let mut hi: R = (1, 1); let mut ok = true;
                let mut clip = |v0: i128, v1: i128| match (v0 > 0, v1 > 0) {
                    (false, false) => ok = false,
                    (false, true) => { let c = (-v0, v1 - v0); if lt(lo, c) { lo = c } }
                    (true, false) => { let c = (v0, v0 - v1); if lt(c, hi) { hi = c } }
                    _ => {}
                };
                clip(f[0] + w.h - b0, f[1] + w.h - b1);
                for g in &feet { clip(t0 - g[0], t1 - g[1]); }
                if ok && lt(lo, hi) && best.is_none_or(|b| lt(lo, b)) { best = Some(lo) }
            }
            if let Some(c) = best { hits.push(((event, c), i)); }
        }
        event += 1;
        prev = Some(feet.iter().map(|f| f[1]).max().unwrap());
    }
    (hits, biggest)
}

fn stand(w: &World, d: &Dungeon, id: NodeId) -> bool {
    let c = d.floors()[&id];
    let p = [i128::from(c.x) * w.cell + w.cell / 2, i128::from(c.z) * w.cell + w.cell / 2];
    let y = w.halves[&id.0].iter().map(|s| s.range(p, w.w).1).max().unwrap();
    w.solids.iter().any(|s| s.over(p, w.w, 0) && s.over(p, w.w, 1) && { let (b, t) = s.range(p, w.w); y < t && y + w.h > b })
}

const DEF: [u32; 10] = [2000, 3000, 200, 250, 1200, 2200, 250, 1650, 1800, 500];

fn dims(r: &mut Rng, mode: usize) -> [u32; 10] {
    let mut d = DEF;
    if mode == 0 { return d }
    if mode == 1 {
        d[0] = r.pick(&[2000, 1999, 1501, 3000]);
        d[1] = r.pick(&[3000, 2300, 5000]);
        d[2] = r.pick(&[200, 1, 501, 900]);
        d[3] = r.pick(&[250, 251, 100, 400, 333]);
        d[4] = r.pick(&[1200, 700, 1400]);
        d[5] = r.pick(&[2200, 1900, 2299]);
        d[6] = r.pick(&[250, 1, 2000]);
        d[8] = r.pick(&[1800, 900, 2100, 1]); d[7] = 1;
        d[9] = r.pick(&[500, 1, 499, 1200]);
        d[9] = d[9].min(d[0] - 1);
        return d;
    }
    // extremes
    d[0] = r.pick(&[1, 2, 3, 99_999, 100_000, 2000]).max(2);
    d[1] = r.pick(&[2, 100_000, 3000]);
    d[2] = r.pick(&[1, d[0]]);
    d[3] = r.pick(&[1, 100_000, 99_999, 250]);
    d[4] = 1 + r.below(d[0] as usize - 1) as u32;
    d[5] = 1 + r.below(d[1] as usize - 1) as u32;
    d[6] = r.pick(&[1, 100_000]);
    d[7] = 1; d[8] = r.pick(&[1, 100_000, 1800]);
    d[9] = r.pick(&[1, d[0] - 1, (d[0] / 2).max(1)]);
    d
}

fn spec(r: &mut Rng, mode: usize) -> Spec {
    let dims = dims(r, mode);
    let sub = if mode == 2 { r.pick(&[2, 4, 16, 1024]) } else { r.pick(&[4, 4, 2]) };
    let (ox, oz, ol) = if mode == 2 {
        (r.pick(&[0, i32::MIN, i32::MAX - 3, -2]), r.pick(&[0, i32::MIN, i32::MAX - 2]), r.pick(&[0, -327_680, 327_670 - 260]))
    } else { (r.pick(&[0, -2]), 0, 0) };
    let palette: &[i32] = match r.below(3) { 0 => &[0, 10, 20, 50, 60, 70, 80, 90], 1 => &[0, 10, 50, 100, 77, 6, 12, 30], _ => &[0, 40, 80, 120, 110, 150, 200] };
    let mut floors = vec![]; let mut seen = BTreeSet::new(); let mut id = 0;
    let stacks = r.below(3);
    for z in 0..3 { for x in 0..4 {
        if r.chance(7) { continue }
        let n = if r.chance(3) { 1 + r.below(stacks + 1) } else { 1 };
        for _ in 0..n {
            let far = mode == 2 && std::env::var("REACH").is_ok() && r.chance(4);
            let t = if far { r.pick(&[-327_680, 327_670, 0, 100_000, 99_999]) } else { ol + r.pick(palette) } + if r.chance(8) { r.below(5) as i32 } else { 0 }; let t = t.min(327_670);
            if seen.insert((x, z, t)) { id += 1; floors.push((id, ox + x, oz + z, t, r.below(2) == 0)); }
        }
    } }
    if stacks == 2 { for _ in 0..r.below(3) { // a roof
        let (x, z) = (r.below(4) as i32, r.below(3) as i32);
        let t = ol + 60 + r.below(100) as i32;
        if seen.insert((x, z, t)) { id += 1; floors.push((id, ox + x, oz + z, t, false)); }
    } }
    let mut bounds = vec![]; let mut edges = BTreeSet::new(); let rate = r.pick(&[4, 8, 30]);
    for &(f, x, z, t, _) in &floors { for side in 0..4 { if r.chance(rate) {
        let e = Cell { x, z, level: Elevation::from_tenths(t).unwrap() }.edge(Side::ALL[side]);
        if edges.insert(e) { bounds.push((bounds.len() as u64 + 1, f, side, r.pick(&[0, 1, 1, 1, 2]))); }
    } } }
    let mut customs = vec![];
    if r.chance(3) { for i in 0..1 + r.below(3) {
        let n = i64::from(sub);
        let (x, z) = ((i64::from(ox)) * n + r.below(4 * n as usize - 1) as i64, i64::from(oz) * n + r.below(3 * n as usize - 1) as i64);
        let end = |o: i32, k: i64| ((i64::from(o) + k) * n).min((i64::from(i32::MAX) + 1) * n);
        let mx = (x + 1 + r.below(2 * n as usize) as i64).min(end(ox, 4));
        let mz = (z + 1 + r.below(2 * n as usize) as i64).min(end(oz, 3));
        customs.push((i as u64 + 1, [x, z], [mx, mz], ol + r.below(200) as i32));
    } }
    Spec { dims, sub, exterior: r.chance(2), floors, bounds, customs }
}

#[derive(Default, Debug)]
struct Tally { maps: usize, bad_edit: usize, ways: usize, beside: usize, open: usize, blocked: usize, opened: usize, newly_blocked: usize, mismatch: usize, name: usize, name_plain: usize, plain_mismatch: usize,
    closed_by_ramp: BTreeMap<String, usize>, stand_bad: usize, asym: usize, old_other: usize, routes_differ: usize, high: usize, opened_plain_shut: usize, opened_down: usize }

fn named() {
    let f = |a: &[(u64, i32, i32, i32, bool)]| Spec { dims: DEF, sub: 4, exterior: false, floors: a.to_vec(), bounds: vec![], customs: vec![] };
    let show = |name: &str, s: &Spec, f: u64, g: u64| {
        let m = build!(new, s, true).unwrap().compile(); let o = build!(old, s, true).unwrap().compile();
        for (a, b) in [(f, g), (g, f)] {
            let id = LinkId::Neighbor(NodeId(a), NodeId(b)); let oid = old::navigation::LinkId::Neighbor(old::dungeon::NodeId(a), old::dungeon::NodeId(b));
            println!("{name} {a}->{b}: old {:?} new {:?} ramps {:?} {:?}", o.traversal(oid), m.traversal(id), m.ramps().keys().collect::<Vec<_>>(), m.walk_route(id).map(|r| r.points().to_vec()));
        }
    };
    show("plain", &f(&[(1, 0, 0, 0, false), (2, 1, 0, 10, false), (3, 2, 0, 50, false)]), 2, 3);
    show("owner", &f(&[(1, 0, 0, 0, true), (2, 1, 0, 10, false), (3, 2, 0, 50, false)]), 2, 3);
    show("side", &f(&[(1, 1, 1, 0, false), (2, 1, 0, 10, true), (3, 2, 0, 20, false)]), 1, 2);
    show("side70", &f(&[(1, 1, 1, 0, false), (2, 1, 0, 70, true), (3, 2, 0, 140, false)]), 1, 2);
    let mut slab = f(&[(1, 0, 0, 0, true), (2, 1, 0, 10, false), (3, 2, 0, 50, false)]);
    slab.dims[8] = 900; slab.dims[7] = 800; slab.customs.push((1, [7, 0], [8, 4], 48));
    show("slab", &slab, 2, 3);
    for top in [50, 57, 58, 59, 60, 70, 80] { for (who, floor, side) in [("lower", 1, Side::North), ("upper", 2, Side::South)] {
        let side = Side::ALL.iter().position(|&s| s == side).unwrap();
        let mut s = f(&[(1, 1, 1, 0, false), (2, 1, 0, 10, true), (3, 2, 0, top, false)]);
        s.bounds.push((1, floor, side, 1));
        show(&format!("door on {who}, ramp to {top}"), &s, 1, 2);
    } }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("named") { return named() }
    let a: Vec<String> = std::env::args().collect();
    let (mode, n, seed): (usize, usize, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let mut r = Rng(seed);
    let mut t = Tally::default();
    let mut shown = 0; let mut smallest: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut biggest = 0.0f64;
    for round in 0..n {
        let s = spec(&mut r, mode);
        let Ok(d) = build!(new, &s, true) else { t.bad_edit += 1; continue };
        let reach: Option<u32> = std::env::var("REACH").ok().map(|v| v.parse().unwrap());
        let plain = build!(new, &s, false).unwrap(); let plain = reach.map_or_else(|| plain.compile(), |r| plain.compile_with_ordinary_step_mm(r));
        let prev = build!(old, &s, true).unwrap(); let prev = reach.map_or_else(|| prev.compile(), |r| prev.compile_with_ordinary_step_mm(r));
        let map = reach.map_or_else(|| d.compile(), |r| d.compile_with_ordinary_step_mm(r));
        t.maps += 1;
        let w = world(&s, &map, &d);
        assert_eq!(format!("{:?}", map.links()), format!("{:?}", prev.links()));
        assert_eq!(format!("{:?}", map.ramps()), format!("{:?}", prev.ramps()));
        assert_eq!(format!("{:?}", map.obstructed_floors()), format!("{:?}", prev.obstructed_floors()));
        assert_eq!(format!("{:?}", map.step_risers()), format!("{:?}", prev.step_risers()));
        for &id in d.floors().keys() { if stand(&w, &d, id) != map.obstructed_floors().contains_key(&id) { t.stand_bad += 1; if shown < 6 { shown += 1; println!("STAND {round} {id:?} {:?} {s:?}", map.obstructed_floors().get(&id)); } } }
        let on: BTreeSet<_> = map.ramps().values().flat_map(|r| [r.from, r.to]).collect();
        for (&id, link) in map.links() {
            if matches!(link.travel, Travel::Transition(_)) { continue }
            t.ways += 1;
            let beside = on.contains(&link.from) || on.contains(&link.to);
            t.beside += usize::from(beside);
            let LinkId::Neighbor(f, g) = id else { unreachable!() };
            let oid = old::navigation::LinkId::Neighbor(old::dungeon::NodeId(f.0), old::dungeon::NodeId(g.0));
            if format!("{:?}", map.walk_route(id)) != format!("{:?}", prev.walk_route(oid)) { t.routes_differ += 1 }
            let v = map.traversal(id).unwrap();
            let ov = format!("{:?}", prev.traversal(oid).unwrap());
            let back = map.traversal(LinkId::Neighbor(g, f));
            if back.is_some_and(|b| (b == &Traversal::Walk) != (v == &Traversal::Walk)) || back.is_none() { t.asym += 1 }
            let (hits, lift) = oracle(&w, &d, f, g);
            let scale = (2 * w.cell) as f64 * 10_000.0;
            if beside && v == &Traversal::Walk { let l = lift as f64 / scale; if l > biggest { biggest = l } if l > 0.25 { t.high += 1 } }
            let clear = hits.is_empty();
            if clear != (v == &Traversal::Walk) {
                if beside { t.mismatch += 1 } else { t.plain_mismatch += 1 }
                if shown < 6 { shown += 1; println!("VERDICT {round} {id:?} beside={beside} kernel={v:?} oracle={:?}\n{s:?}", hits.iter().map(|h| (h.0, w.solids[h.1].who)).collect::<Vec<_>>()); }
            }
            match v {
                Traversal::Walk => { t.open += 1; if ov != "Walk" { t.opened += 1; if plain.traversal(id) != Some(&Traversal::Walk) { t.opened_plain_shut += 1; if t.opened_plain_shut < 3 { println!("OPENED, SHUT WITHOUT THE RAMP {id:?} old {ov} plain {:?} {s:?}", plain.traversal(id)); } } if !beside { t.old_other += 1 } } }
                Traversal::Blocked(cause) => {
                    t.blocked += 1;
                    if ov == "Walk" { t.newly_blocked += 1 }
                    if !beside && ov != format!("{v:?}") { t.old_other += 1 }
                    if !clear {
                        let min = hits.iter().map(|h| h.0).reduce(|a, b| if b.0 < a.0 || (b.0 == a.0 && lt(b.1, a.1)) { b } else { a }).unwrap();
                        let tied: Vec<_> = hits.iter().filter(|h| h.0.0 == min.0 && eq(h.0.1, min.1)).map(|h| &w.solids[h.1]).collect();
                        let rank = tied.iter().map(|s| s.rank).min().unwrap();
                        if !tied.iter().any(|s| s.who == *cause && s.rank == rank) && !(rank >= 2 && tied.iter().any(|s| s.who == *cause && !beside)) {
                            if beside { t.name += 1 } else { t.name_plain += 1 }
                            if beside && shown < 6 { shown += 1; println!("NAME {round} {id:?} kernel={cause:?} oracle={:?}\n{s:?}", tied); }
                        }
                    }
                    if plain.traversal(id) == Some(&Traversal::Walk) {
                        let k = match cause { Obstruction::AuthoredBoundary(..) => "authored", Obstruction::GeneratedWall(_) => "generated", Obstruction::Surface(SurfaceRef::Floor(x)) => if *x == f || *x == g { "own floor" } else { "other floor" }, _ => "custom" }.to_string();
                        *t.closed_by_ramp.entry(k.clone()).or_default() += 1;
                        let size = s.floors.len() * 3 + s.bounds.len() + s.customs.len();
                        let e = smallest.entry(k).or_insert((usize::MAX, String::new()));
                        if size < e.0 { *e = (size, format!("{id:?} {cause:?} {s:?}")) }
                    }
                }
                _ => unreachable!(),
            }
        }
    }
    println!("mode {mode} seed {seed} biggest lift on an open way beside a ramp {biggest:.4} m\n{t:#?}");
    if a.len() > 4 { for (k, v) in smallest { println!("{k}: {}", v.1) } }
}
#[allow(unused)] fn unused(_: (Edit, LayoutEdit, Surface, Dimensions, Boundary, BoundaryId)) {}
