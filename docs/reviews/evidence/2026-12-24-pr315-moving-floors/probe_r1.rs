//! R1 review probe for PR #315: Floor Paint against a naive reference written from issue #124.
#![cfg(not(target_family = "wasm"))]
use bdrpg::dungeon::{BoundaryKind, Dungeon, Edit, EditError, NodeId};
use bdrpg::project::{MapEditError, Project};
use bdrpg::spatial::{Cell, Elevation, Side};
use editor_model::{floor_paint_target, BrushShape, BrushSize, FloorPaintTarget, Session, Tool};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize { ((self.next() >> 16) % n as u64) as usize }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T { of[self.below(of.len())] }
}

type C = (i32, i32, i32); // x, z, ticks
// A side: the lower cell in x or z, whether it is that cell's east (true) or south side, and ticks.
type S = (i32, i32, bool, i32);

#[derive(Clone, Debug, PartialEq)]
struct Naive {
    floors: BTreeMap<u64, C>,
    sides: BTreeMap<S, (u64, BoundaryKind)>,
    smooth: BTreeSet<u64>,
}

fn holders(s: S) -> [(i32, i32); 2] {
    let (x, z, east, _) = s;
    [(x, z), if east { (x + 1, z) } else { (x, z + 1) }]
}

/// Read the map without using Dungeon's own queries, from its saved records' floors and edges.
fn read(map: &Dungeon) -> Naive {
    let floors: BTreeMap<_, _> = map.floors().iter().map(|(id, c)| (id.0, (c.x, c.z, c.level.tenths()))).collect();
    let sides = map.boundaries().iter().map(|(edge, b)| {
        let [[ax, az], [bx, bz]] = edge.endpoints();
        let vertical = ax == bx;
        assert!(vertical != (az == bz));
        let key = if vertical { (ax as i32 - 1, az.min(bz) as i32, true, edge.level().tenths()) }
            else { (ax.min(bx) as i32, az as i32 - 1, false, edge.level().tenths()) };
        (key, (b.id.0, b.kind))
    }).collect();
    Naive { floors, sides, smooth: map.smooth_uphill_tiles().map(|n| n.0).collect() }
}

#[derive(Debug, PartialEq)]
enum Want { Same, Ambiguous(BTreeSet<(i32, i32)>), Side(BTreeSet<S>), Map(Naive, u64) }

fn reference(old: &Naive, cells: &BTreeSet<(i32, i32)>, h: i32, smooth: bool, next: u64) -> Want {
    let (mut moved, mut fresh, mut bad) = (BTreeSet::new(), Vec::new(), BTreeSet::new());
    for &(x, z) in cells {
        let column: Vec<_> = old.floors.iter().filter(|(_, c)| c.0 == x && c.1 == z).collect();
        if column.iter().any(|(_, c)| c.2 == h) { continue; }
        let near: Vec<_> = column.iter().filter(|(_, c)| (c.2 - h).abs() <= 70 && c.2.abs() <= 120).collect();
        match near.len() { 0 => fresh.push((x, z)), 1 => { moved.insert(*near[0].0); } _ => { bad.insert((x, z)); } }
    }
    if !bad.is_empty() { return Want::Ambiguous(bad); }
    if moved.is_empty() && fresh.is_empty() { return Want::Same; }
    let mut new = old.clone();
    new.sides.clear();
    let (mut clash, mut going) = (BTreeSet::new(), Vec::new());
    for (&s, &b) in &old.sides {
        let support: Vec<_> = old.floors.iter().filter(|(_, c)| c.2 == s.3 && holders(s).contains(&(c.0, c.1))).collect();
        assert!(!support.is_empty());
        if support.iter().all(|(id, _)| moved.contains(id)) { going.push(((s.0, s.1, s.2, h), b)); } else { new.sides.insert(s, b); }
    }
    for (s, b) in going { if new.sides.insert(s, b).is_some() { clash.insert(s); } }
    if !clash.is_empty() { return Want::Side(clash); }
    for id in moved { new.floors.get_mut(&id).unwrap().2 = h; }
    let count = fresh.len() as u64;
    for (i, (x, z)) in fresh.into_iter().enumerate() {
        let id = next + i as u64;
        new.floors.insert(id, (x, z, h));
        if smooth { new.smooth.insert(id); }
    }
    Want::Map(new, next + count)
}

/// Fresh IDs depend on the drag's order, so compare them by place.
fn by_place(n: &Naive, next: u64) -> (BTreeMap<u64, C>, BTreeSet<C>, BTreeSet<C>, BTreeMap<S, (u64, BoundaryKind)>) {
    (n.floors.iter().filter(|(&i, _)| i < next).map(|(&i, &c)| (i, c)).collect(),
     n.floors.iter().filter(|(&i, _)| i >= next).map(|(_, &c)| c).collect(),
     n.smooth.iter().map(|i| n.floors[i]).collect(), n.sides.clone())
}

fn open(dir: &std::path::Path, map: Dungeon) -> Session {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let mut p = Project::default();
    p.add_map("Test".into(), map).unwrap();
    p.save(dir).unwrap();
    Session::open(dir, None).unwrap()
}
fn el(t: i32) -> Elevation { Elevation::from_tenths(t).unwrap() }

#[test]
fn random_strokes_match_the_reference() {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let dir = std::env::temp_dir().join(format!("r1-315-{}", std::process::id()));
    let ticks = [-130, -120, -80, -51, -50, -10, 0, 10, 20, 30, 60, 70, 90, 100, 119, 120, 121, 130];
    let rounds: u64 = std::env::var("R1_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    for seed in 1..=rounds {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        // Few heights per map make shared sides, conflicts and ambiguity all common.
        let heights: Vec<i32> = (0..2 + r.below(4)).map(|_| r.pick(&ticks)).collect();
        let mut edits = vec![Edit::SetExteriorWalls(r.below(2) == 0)];
        let (mut n, mut used) = (0, BTreeSet::new());
        for z in 0..4 { for x in 0..4 { for _ in 0..r.below(3) {
            let t = r.pick(&heights);
            if used.insert((x, z, t)) { n += 1; edits.push(Edit::Paint(NodeId(n), Cell { x, z, level: el(t) })); }
        } } }
        if n > 0 { edits.push(Edit::SetStart(Some(NodeId(1 + r.below(n as usize) as u64)))); }
        // Walls, doors and gaps on random sides, one per edge, so carried and clashing sides are common.
        let mut map = Dungeon::default().edited(&edits).unwrap();
        for id in 1..=n { for side in Side::ALL { if r.below(3) == 0 {
            let id = NodeId(id);
            if map.boundaries().contains_key(&map.floors()[&id].edge(side)) { continue; }
            let kind = r.pick(&[BoundaryKind::Wall, BoundaryKind::Door]);
            let b = bdrpg::dungeon::Boundary { id: map.next_boundary_id().unwrap(), kind };
            map = map.edited(&[Edit::SetBoundary(id, side, b)]).unwrap();
            if r.below(3) == 0 { map = map.edited(&[Edit::Open(id, side)]).unwrap(); }
        } } }
        let mut s = open(&dir, map);
        for _ in 0..20 {
            let point = |r: &mut Rng| (r.below(5) as f32 - 0.5, r.below(5) as f32 - 0.5);
            s.elevation = el(if r.below(4) == 0 { r.pick(&ticks) } else { r.pick(&heights) });
            if r.below(5) < 2 {
                s.tool = r.pick(&[Tool::Wall, Tool::Door, Tool::Opening, Tool::Clear, Tool::Erase]);
                if s.tool == Tool::Erase && r.below(3) > 0 { s.tool = Tool::Wall; }
                s.brush_shape = BrushShape::Freehand; s.brush_size = BrushSize::One;
                let p = point(&mut r);
                s.begin_stroke(if r.below(2) == 0 { (p.0 + 0.45, p.1) } else { (p.0, p.1 + 0.45) });
                let _ = s.finish_stroke();
                continue;
            }
            s.tool = Tool::Floor;
            s.brush_shape = r.pick(&[BrushShape::Freehand, BrushShape::Line, BrushShape::Rectangle]);
            s.brush_size = r.pick(&[BrushSize::One, BrushSize::Two, BrushSize::Three]);
            let smooth = r.below(2) == 0;
            s.set_smooth_paint_default(smooth);
            // Points joined by axis-aligned legs, in either direction; only the last end counts outside Freehand.
            let from = point(&mut r);
            let mut path = vec![from];
            for _ in 0..r.below(4) {
                let to = point(&mut r);
                let last = if s.brush_shape == BrushShape::Freehand { *path.last().unwrap() } else { from };
                path.push(if s.brush_shape == BrushShape::Rectangle { to } else if r.below(2) == 0 { (to.0, last.1) } else { (last.0, to.1) });
            }
            let cell = |p: (f32, f32)| (p.0.floor() as i32, p.1.floor() as i32);
            let mut cells = BTreeSet::new();
            let end = *path.last().unwrap();
            let legs: Vec<_> = match s.brush_shape {
                BrushShape::Freehand if path.len() > 1 => path.windows(2).map(|w| (w[0], w[1])).collect(),
                _ => vec![(from, end)],
            };
            let grow = match (s.brush_shape, s.brush_size) {
                (BrushShape::Rectangle, _) | (_, BrushSize::One) => 0..=0, (_, BrushSize::Two) => 0..=1, _ => -1..=1,
            };
            for (a, b) in legs {
                let (a, b) = (cell(a), cell(b));
                for x in a.0.min(b.0)..=a.0.max(b.0) { for z in a.1.min(b.1)..=a.1.max(b.1) {
                    for dx in grow.clone() { for dz in grow.clone() { cells.insert((x + dx, z + dz)); } }
                } }
            }
            let before = s.map().dungeon().clone();
            let (old, h) = (read(&before), s.elevation.tenths());
            let next = before.next_node_id().unwrap().0;
            let want = if h.abs() > 120 { Want::Same } else { reference(&old, &cells, h, smooth, next) };
            for &(x, z) in &cells {
                let got = floor_paint_target(&before, Cell { x, z, level: s.elevation });
                let one = reference(&old, &BTreeSet::from([(x, z)]), h, false, next);
                match got {
                    None => assert!(h.abs() > 120),
                    Some(FloorPaintTarget::Exact) => assert_eq!(one, Want::Same),
                    Some(FloorPaintTarget::Ambiguous) => assert!(matches!(one, Want::Ambiguous(_))),
                    Some(FloorPaintTarget::New) => assert!(matches!(one, Want::Map(_, n) if n == next + 1)),
                    Some(FloorPaintTarget::Replace(id)) => {
                        assert!(old.floors[&id.0].2 != h && old.floors[&id.0].0 == x);
                        assert!(matches!(one, Want::Side(_)) || matches!(one, Want::Map(_, n) if n == next));
                    }
                }
            }
            let click = path.len() == 1 && s.brush_shape != BrushShape::Rectangle;
            let would = s.would_change(from);
            let (revision, undo, redo, unsaved) = (s.revision(), s.can_undo(), s.can_redo(), s.unsaved());
            s.begin_stroke(from);
            for &p in &path[1..] { s.extend_stroke(p); }
            let got = s.finish_stroke();
            let ctx = format!("seed {seed} cells {cells:?} h {h} old {old:?}");
            if click { assert_eq!(would, got == Ok(true), "{ctx}"); }
            let kind = match (&got, want) {
                (Ok(false), Want::Same) => "nothing",
                (Err(MapEditError::Edit(EditError::AmbiguousFloorReplacement(c))), Want::Ambiguous(bad)) => { assert!(bad.contains(&(c.x, c.z)), "{ctx}"); "ambiguous" }
                (Err(MapEditError::Edit(EditError::EdgeOccupied(e))), Want::Side(bad)) => {
                    let ends: Vec<_> = bad.iter().map(|&(x, z, east, t)| Cell { x, z, level: el(t) }.edge(if east { Side::East } else { Side::South })).collect();
                    assert!(ends.contains(e), "{ctx}"); "side"
                }
                (Ok(true), Want::Map(new, after)) => {
                    let map = s.map().dungeon();
                    assert_eq!(by_place(&read(map), next), by_place(&new, next), "{ctx}");
                    assert_eq!(map.next_node_id().unwrap().0, after, "{ctx}");
                    assert_eq!((map.start(), map.start_facing(), map.next_boundary_id()), (before.start(), before.start_facing(), before.next_boundary_id()));
                    assert_eq!(s.revision(), revision + 1);
                    if new.sides != old.sides { "map, sides moved" } else if old.floors.iter().any(|(i, c)| new.floors[i] != *c) { "map, floors moved" } else { "map, new only" }
                }
                (got, want) => panic!("{got:?} but {want:?}: {ctx}"),
            };
            *seen.entry(kind).or_default() += 1;
            let map = s.map().dungeon().clone();
            // Equality with a map rebuilt from the records covers the private indexes too.
            assert_eq!(Dungeon::from_records(&map.records()).unwrap(), map, "{ctx}");
            assert_eq!(s.compiled().generated_walls(), map.compile().generated_walls(), "{ctx}");
            if got == Ok(true) {
                assert!(s.undo());
                assert_eq!(read(s.map().dungeon()), old, "{ctx}");
                assert_eq!(s.compiled().generated_walls(), before.compile().generated_walls());
                assert!(s.redo());
                assert_eq!(s.map().dungeon(), &map, "{ctx}");
            } else {
                assert_eq!(map, before, "{ctx}");
                assert_eq!((s.revision(), s.can_undo(), s.can_redo(), s.unsaved()), (revision, undo, redo, unsaved));
            }
            if r.below(8) == 0 {
                s.save().unwrap();
                let again = Session::open(&dir, None).unwrap();
                assert_eq!(again.map().dungeon(), s.map().dungeon(), "{ctx}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    println!("{seen:?}");
    assert!(seen.len() == 6, "{seen:?}");
}

#[test]
fn dense_map_timing() {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    for z in 0..128 { for x in 0..128 {
        let id = (z * 128 + x + 1) as u64;
        edits.push(Edit::Paint(NodeId(id), Cell { x, z, level: el(20) }));
        edits.push(Edit::SetBoundary(NodeId(id), Side::East, bdrpg::dungeon::Boundary { id: bdrpg::dungeon::BoundaryId(id), kind: BoundaryKind::Wall }));
    } }
    let dir = std::env::temp_dir().join(format!("r1-315-dense-{}", std::process::id()));
    let mut s = open(&dir, Dungeon::default().edited(&edits).unwrap());
    s.elevation = el(30);
    let at = (64.5, 64.5);
    let time = |label: &str, n: u32, f: &mut dyn FnMut()| { let t = Instant::now(); for _ in 0..n { f(); } println!("{label}: {:?}", t.elapsed() / n); };
    time("classify", 1000, &mut || { std::hint::black_box(floor_paint_target(s.map().dungeon(), Cell { x: 64, z: 64, level: el(30) })); });
    time("would_change size 1", 100, &mut || { assert!(s.would_change(at)); });
    s.brush_shape = BrushShape::Rectangle;
    for h in [30, 100] {
        s.elevation = el(h);
        s.begin_stroke((0.5, 0.5)); s.extend_stroke((127.5, 127.5));
        time("move 16384 floors and 16384 walls", 1, &mut || { assert_eq!(s.finish_stroke(), Ok(true)); });
    }
    assert_eq!(s.map().dungeon().boundaries().len(), 128 * 128);
    time("erase 16384", 1, &mut || { s.tool = Tool::Erase; s.begin_stroke((0.5, 0.5)); s.extend_stroke((127.5, 127.5)); assert_eq!(s.finish_stroke(), Ok(true)); });
    time("paint 16384 new", 1, &mut || { s.tool = Tool::Floor; s.begin_stroke((0.5, 0.5)); s.extend_stroke((127.5, 127.5)); assert_eq!(s.finish_stroke(), Ok(true)); });
    let _ = std::fs::remove_dir_all(&dir);
}
