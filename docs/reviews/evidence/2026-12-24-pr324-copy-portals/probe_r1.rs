#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::{Anchor, LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation, Side};
use editor_model::{
    CellRect, Clipboard, Dependents, Filter, LeftOut, Levels, Orientation, PasteError, Problem,
    RemoveError, Selection, Session, SideState,
};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "editor-model-clipboard-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn paint(cells: &[Cell]) -> Vec<Edit> {
    (1..)
        .zip(cells)
        .map(|(id, &cell)| Edit::Paint(NodeId(id), cell))
        .collect()
}

fn dungeon(cells: &[Cell], more: &[Edit]) -> Dungeon {
    let mut edits = paint(cells);
    edits.extend_from_slice(more);
    Dungeon::default().edited(&edits).unwrap()
}

/// A saved one-map project with floors at the given cells, IDs from 1.
fn session(dir: &TestDir, cells: &[Cell], more: &[Edit]) -> Session {
    let mut project = Project::default();
    project
        .add_map("Test".into(), dungeon(cells, more))
        .unwrap();
    project.save(&dir.0).unwrap();
    Session::open(&dir.0, None).unwrap()
}

fn tenths(t: i32) -> Elevation {
    Elevation::from_tenths(t).unwrap()
}

fn cell(x: i32, z: i32, t: i32) -> Cell {
    Cell {
        x,
        z,
        level: tenths(t),
    }
}

fn side(id: u64, kind: BoundaryKind) -> Boundary {
    Boundary {
        id: BoundaryId(id),
        kind,
    }
}

fn everything(min: (i32, i32), max: (i32, i32)) -> Selection {
    Selection {
        area: CellRect::spanning(min, max),
        levels: Levels::Range(tenths(-120), tenths(120)),
        filter: Filter::default(),
    }
}
struct Rng(u64);
impl Rng { fn n(&mut self, m: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 % m }
 fn i(&mut self, a: i32, b: i32) -> i32 { a + self.n((b - a + 1) as u64) as i32 } }
type P = (i32, i32, i32);
fn p(c: Cell) -> P { (c.x, c.z, c.level.tenths()) }
fn portal(id: u64, a: u64, b: u64) -> Edit { Edit::AddTransition(Transition { id: TransitionId(id), from: NodeId(a), to: NodeId(b), kind: TransitionKind::Portal }) }
fn ends(m: &Dungeon) -> Vec<(P, P)> { let mut v: Vec<_> = m.transitions().values().map(|t| (p(m.floors()[&t.from]), p(m.floors()[&t.to]))).collect(); v.sort(); v }
fn random_map(r: &mut Rng, off: i32) -> (Dungeon, BTreeSet<P>) {
    let mut cells = BTreeSet::new();
    for _ in 0..r.i(1, 45) { cells.insert((r.i(-3, 3) + off, r.i(-3, 3), r.i(-2, 2) * 7)); }
    let list: Vec<_> = cells.iter().map(|&(x, z, t)| cell(x, z, t)).collect();
    let n = list.len() as u64; let mut e = vec![]; let mut id = 0;
    for _ in 0..r.n(16) { id += 1 + r.n(3); e.push(portal(id, 1 + r.n(n), 1 + r.n(n))); }
    (dungeon(&list, &e), cells)
}
#[test]
fn probe_random_against_naive_reference() {
    let mut r = Rng(0x9e3779b97f4a7c15); let (mut carried, mut refused, mut ok, mut out, mut selfp, mut dup, mut bad, mut none, mut again_n) = (0, 0, 0, 0, 0, 0, 0, 0, 0);
    for round in 0..6000 {
        let (src, _) = random_map(&mut r, 0);
        let doff = if r.n(2) == 0 { 0 } else { 40 };
        let (dst, _) = random_map(&mut r, doff);
        let (a, b) = ((r.i(-3, 0), r.i(-3, 0)), (r.i(0, 3), r.i(0, 3)));
        let act = r.i(-2, 2) * 7;
        let sel = Selection { area: CellRect::spanning(a, b), levels: if r.n(4) == 0 { Levels::Active } else { Levels::Range(tenths(r.i(-14, 0)), tenths(r.i(0, 14))) }, filter: Filter::default() };
        let inside = |c: &P| { let (l, h) = match sel.levels { Levels::Active => (act, act), Levels::Range(x, y) => (x.tenths().min(y.tenths()), x.tenths().max(y.tenths())) };
            c.0 >= a.0.min(b.0) && c.0 <= a.0.max(b.0) && c.1 >= a.1.min(b.1) && c.1 <= a.1.max(b.1) && c.2 >= l && c.2 <= h };
        let taken: Vec<P> = src.floors().values().map(|&c| p(c)).filter(|c| inside(c)).collect();
        let Some(mut copy) = Clipboard::copy(&src, &sel, tenths(act)) else { assert!(taken.is_empty()); none += 1; continue };
        let inner: Vec<_> = ends(&src).into_iter().filter(|(f, t)| inside(f) && inside(t)).collect();
        let cross = ends(&src).into_iter().filter(|(f, t)| inside(f) != inside(t)).count();
        assert_eq!(copy.portal_count(), inner.len()); assert_eq!(copy.left_out().portals, cross);
        carried += inner.len(); out += cross; selfp += inner.iter().filter(|(f, t)| f == t).count(); dup += inner.windows(2).filter(|w| w[0] == w[1]).count();
        // naive transform on absolute cells, re-normalised at the end
        let mut f: Vec<fn(P) -> P> = vec![];
        let start = copy.clone();
        for _ in 0..r.n(6) { if r.n(2) == 0 { copy = copy.rotated_clockwise(); f.push(|(x, z, t)| (-z, x, t)); } else { copy = copy.mirrored(); f.push(|(x, z, t)| (-x, z, t)); } }
        let mut four = copy.clone(); for _ in 0..4 { four = four.rotated_clockwise(); } assert_eq!(four, copy);
        assert_eq!(start.mirrored().mirrored(), start);
        let tr = |c: P| f.iter().fold(c, |c, g| g(c));
        let t: Vec<P> = taken.iter().map(|&c| tr(c)).collect();
        let m = (t.iter().map(|c| c.0).min().unwrap(), t.iter().map(|c| c.1).min().unwrap(), t.iter().map(|c| c.2).min().unwrap());
        let origin = (i64::from(r.i(-6, 6)), i64::from(r.i(-6, 6))); let level = r.i(-3, 3) * 7;
        let land = |c: P| { let c = tr(c); (c.0 - m.0 + origin.0 as i32, c.1 - m.1 + origin.1 as i32, c.2 - m.2 + level) };
        let place = copy.place(&dst, origin, tenths(level));
        let clash = taken.iter().any(|&c| { let c = land(c); dst.at(cell(c.0, c.1, c.2)).is_some() });
        if clash { refused += 1; assert!(place.problems.iter().any(|x| matches!(x, Problem::Occupied(_)))); assert!(!place.valid()); assert!(!place.edits().iter().any(|e| matches!(e, Edit::AddTransition(_)))); continue; }
        if !place.valid() { bad += 1; assert!(place.problems.iter().all(|x| matches!(x, Problem::NotEditable(_))), "{round} {:?}", place.problems); continue; }
        ok += 1;
        let res = dst.edited(place.edits()).unwrap();
        for (k, v) in dst.transitions() { assert_eq!(&res.transitions()[k], v); }
        let maxid = dst.transitions().keys().max().map_or(0, |k| k.0);
        let new: Vec<_> = res.transitions().values().filter(|t| !dst.transitions().contains_key(&t.id)).collect();
        assert!(new.iter().all(|t| t.id.0 > maxid && !dst.floors().contains_key(&t.from) && !dst.floors().contains_key(&t.to)));
        let mut got: Vec<_> = new.iter().map(|t| (p(res.floors()[&t.from]), p(res.floors()[&t.to]))).collect(); got.sort();
        let mut want: Vec<_> = inner.iter().map(|&(f, t)| (land(f), land(t))).collect(); want.sort();
        assert_eq!(got, want);
        // copy of the pasted copy equals the copy (source frame only, when nothing else is in it)
        let area = CellRect::spanning((origin.0 as i32, origin.1 as i32), ((origin.0 + copy.width() - 1) as i32, (origin.1 + copy.depth() - 1) as i32));
        let again = Clipboard::copy(&res, &Selection { area, levels: Levels::Range(tenths(-120), tenths(120)), filter: Filter::default() }, tenths(0)).unwrap();
        if again.floors().len() == copy.floors().len() { again_n += 1; assert_eq!(again.floors(), copy.floors()); assert_eq!(again.portal_count(), copy.portal_count()); assert_eq!(again.left_out().portals, 0);
            let far = again.place(&Dungeon::default(), (0, 0), tenths(0)); let far0 = copy.place(&Dungeon::default(), (0, 0), tenths(0)); assert_eq!(far.edits(), far0.edits()); }
    }
    println!("ok {ok} refused {refused} carried {carried} crossing {out} self {selfp} dup {dup} noteditable {bad} empty {none} again {again_n}");
    assert!(ok > 500 && refused > 100 && selfp > 20 && dup > 20);
}
#[test]
fn probe_sides_only_and_no_floors() {
    let wall = Edit::SetBoundary(NodeId(1), Side::East, side(1, BoundaryKind::Wall));
    let src = dungeon(&[cell(0, 0, 0), cell(1, 0, 0)], &[wall, portal(1, 1, 2)]);
    let sel = Selection { filter: Filter { floors: false, boundaries: true }, ..everything((0, 0), (1, 0)) };
    let c = Clipboard::copy(&src, &sel, tenths(0)).unwrap();
    assert_eq!((c.portal_count(), c.left_out().portals, c.floors().len(), c.boundaries().len()), (0, 0, 0, 1));
    let sel = Selection { filter: Filter { floors: true, boundaries: false }, ..everything((0, 0), (1, 0)) };
    let c = Clipboard::copy(&src, &sel, tenths(0)).unwrap();
    assert_eq!((c.portal_count(), c.boundaries().len()), (1, 0));
}
#[test]
fn probe_ids_near_max_and_problem_side() {
    let src = dungeon(&[cell(0, 0, 0), cell(1, 0, 0)], &[portal(1, 1, 2), portal(2, 2, 1)]);
    let c = Clipboard::copy(&src, &everything((0, 0), (1, 0)), tenths(0)).unwrap();
    for (top, fits) in [(u64::MAX - 2, true), (u64::MAX - 1, false), (u64::MAX, false)] {
        let d = dungeon(&[cell(9, 0, 0)], &[portal(top, 1, 1)]);
        let pl = c.place(&d, (0, 0), tenths(0));
        assert_eq!(pl.valid(), fits); if fits { assert_eq!(d.edited(pl.edits()).unwrap().transitions().len(), 3); }
    }
    // node ids run out: portals must not be linked to anything
    let d = Dungeon::default().edited(&[Edit::Paint(NodeId(u64::MAX - 1), cell(9, 0, 0))]).unwrap();
    let pl = c.place(&d, (0, 0), tenths(0)); assert_eq!(pl.problems, [Problem::IdExhausted]);
    // coordinate edge
    let pl = c.place(&src, (i64::from(i32::MAX), 5), tenths(0)); assert_eq!(pl.problems, [Problem::OutOfRange]);
}
#[test]
fn probe_session_history_save_reopen_random() {
    let mut r = Rng(77);
    for _ in 0..60 {
        let dir = TestDir::new(); let path = dir.0.join("p");
        let (a, _) = random_map(&mut r, 0); let (b, _) = random_map(&mut r, 40);
        let mut pr = Project::default(); let ia = pr.add_map("A".into(), a.clone()).unwrap(); let ib = pr.add_map("B".into(), b.clone()).unwrap();
        pr.create_new(&path).unwrap(); let mut s = Session::open(&path, Some(ia)).unwrap();
        assert!(s.copy(&everything((-3, -3), (3, 3)))); assert_eq!(s.clipboard().unwrap().portal_count(), a.transitions().len());
        assert!(s.open_map(ib)); s.elevation = tenths(0);
        assert_eq!(s.paste((0, 0)), Ok(true)); let one = s.map().dungeon().clone(); let e1 = ends(&one);
        assert_eq!(one.transitions().len(), a.transitions().len() + b.transitions().len());
        assert!(matches!(s.paste((0, 0)), Err(PasteError::Blocked(Problem::Occupied(_))))); assert_eq!(s.map().dungeon(), &one);
        assert_eq!(s.paste((0, 100)), Ok(true)); assert!(s.undo()); assert_eq!(ends(s.map().dungeon()), e1);
        assert!(s.undo()); assert_eq!(s.map().dungeon().transitions(), b.transitions()); assert_eq!(s.map().dungeon().floors(), b.floors());
        assert!(!s.can_undo()); assert!(s.redo()); assert_eq!(ends(s.map().dungeon()), e1);
        s.save().unwrap(); let t = Session::open(&path, Some(ib)).unwrap(); assert_eq!(t.map().dungeon().transitions(), s.map().dungeon().transitions()); assert_eq!(t.map().dungeon().floors(), s.map().dungeon().floors());
        assert_eq!(t.project().maps()[&ia].dungeon().transitions(), a.transitions());
    }
}
