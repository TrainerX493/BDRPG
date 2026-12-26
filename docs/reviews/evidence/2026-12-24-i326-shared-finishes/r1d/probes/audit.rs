use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Finish, History, NodeId};
use bdrpg::spatial::{Cell, Side};
use std::alloc::{GlobalAlloc, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            LIVE.fetch_add(layout.size(), Ordering::Relaxed);
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, size: usize) -> *mut u8 {
        let moved = unsafe { System.realloc(ptr, layout, size) };
        if !moved.is_null() {
            LIVE.fetch_add(size, Ordering::Relaxed);
            LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        }
        moved
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn live() -> usize {
    LIVE.load(Ordering::Relaxed)
}
fn grid_node(size: usize, x: usize, z: usize) -> NodeId {
    NodeId((1 + x + z * size) as u64)
}

/// A filled square with a north wall on every eighth row, or with `dense` north and west
/// walls on every cell.
fn initial_map(size: usize, dense: bool) -> Dungeon {
    let mut edits = Vec::new();
    for z in 0..size {
        for x in 0..size {
            edits.push(Edit::Paint(
                grid_node(size, x, z),
                Cell::new(x as i32, z as i32, 0),
            ));
        }
    }
    let (rows, sides): (usize, &[Side]) = if dense {
        (1, &[Side::North, Side::West])
    } else {
        (8, &[Side::North])
    };
    let mut id = 0;
    for z in (0..size).step_by(rows) {
        for x in 0..size {
            for &side in sides {
                id += 1;
                edits.push(Edit::SetBoundary(
                    grid_node(size, x, z),
                    side,
                    Boundary {
                        id: BoundaryId(id),
                        kind: BoundaryKind::Wall,
                    },
                ));
            }
        }
    }
    edits.push(Edit::SetStart(Some(grid_node(size, 0, 0))));
    Dungeon::default()
        .edited(&edits)
        .expect("valid initial map")
}
use bdrpg::chunked::{Bucketed, Chunked};
use std::collections::BTreeMap;
use std::ops::Bound::*;
fn bucket_check() {
    let mut c = Chunked::default();
    let mut b = BTreeMap::new();
    for start in [0, 1 << 63, u64::MAX - 512] {
        for j in 0..256 {
            let x = start + (j * 137) % 256;
            for offset in [1, 2, 17, 255] {
                let k = (NodeId(x), NodeId(x + offset));
                assert_eq!(c.insert(k, j), b.insert(k, j));
                assert_eq!(k.bucket(), (x >> 3) as i64);
            }
        }
    }
    let saved = c.clone();
    let keys: Vec<_> = b.keys().copied().collect();
    for i in 0..keys.len() - 1 {
        let (lo, hi) = (keys[i], keys[(i + 1 + i % 37).min(keys.len() - 1)]);
        for a in [Included(lo), Excluded(lo)] {
            for z in [Included(hi), Excluded(hi)] {
                assert!(b.range((a, z)).eq(c.range((a, z))));
            }
        }
    }
    for &k in keys.iter().step_by(2) {
        assert_eq!(c.remove(&k), b.remove(&k));
    }
    assert!(c.iter().eq(b.iter()) && c.iter().rev().eq(b.iter().rev()));
    assert_eq!(saved.len(), 3072);
    assert_eq!(saved.clone(), saved);
    println!("3072 pair keys, 12284 ranges and immutable snapshot OK");
}
fn fresh(column: bool, round: bool) -> Dungeon {
    let mut r = initial_map(128, true).records();
    if column {
        for (_, c) in &mut r.floors {
            std::mem::swap(&mut c.x, &mut c.z);
        }
        for b in &mut r.boundaries {
            b.side = match b.side {
                Side::West => Side::North,
                Side::North => Side::West,
                Side::South => Side::East,
                Side::East => Side::South,
            };
        }
    }
    let p: Vec<_> = r
        .floors
        .iter()
        .map(|&(id, _)| Edit::PaintFinish(id, Finish::Step))
        .collect();
    let d = Dungeon::from_records(&r).unwrap().edited(&p).unwrap();
    assert_eq!(d.finishes().count(), 32512);
    if round {
        Dungeon::from_records(&d.records()).unwrap()
    } else {
        d
    }
}
fn edits(d: &Dungeon, t: i32, col: Option<i32>) -> Vec<Edit> {
    (0..128)
        .map(|i| match col {
            None => Edit::Erase(d.at(Cell::new(i, 10 + t * 2, 0)).unwrap()),
            Some(x) => Edit::PaintFinish(
                d.at(Cell::new(x, i, 0)).unwrap(),
                if t % 2 == 0 {
                    Finish::Ramp
                } else {
                    Finish::Step
                },
            ),
        })
        .collect()
}
fn check(column: bool, round: bool, col: Option<i32>) {
    let mut plain = Vec::with_capacity(8);
    let mut hs = Vec::with_capacity(8);
    let begin = live();
    for _ in 0..8 {
        let mut m = fresh(column, round);
        for t in 0..50 {
            m = m.edited(&edits(&m, t, col)).unwrap();
        }
        plain.push(m);
    }
    let bytes = live() - begin;
    for _ in 0..8 {
        let mut h = History::new(fresh(column, round));
        let orig = h.map().records();
        for t in 0..50 {
            h.commit(&edits(h.map(), t, col)).unwrap();
        }
        let check_rev = |d: &Dungeon, n: usize| {
            if col.is_none() {
                assert_eq!(d.floors().len(), 16384 - 128 * n);
                assert_eq!(d.finishes().count(), 32512 - (127 + 256) * n);
            } else {
                assert_eq!(d.finishes().count(), 32512);
                assert_eq!(
                    d.finishes().filter(|t| t.2 == Finish::Ramp).count(),
                    (n % 2) * 383
                );
            }
        };
        check_rev(h.map(), 50);
        for t in (0..50).rev() {
            assert!(h.undo());
            check_rev(h.map(), t);
        }
        assert!(!h.undo());
        assert_eq!(h.map().records(), orig);
        for t in 1..=50 {
            assert!(h.redo());
            check_rev(h.map(), t);
        }
        assert!(!h.redo());
        assert_eq!(h.map().records(), plain[hs.len()].records());
        hs.push(h);
    }
    let delta = live() - begin - 2 * bytes;
    let pins: Vec<_> = hs.iter().map(|h| h.map().clone()).collect();
    let packed = live() - begin - 2 * bytes - delta;
    let held = live();
    drop(hs);
    let upper = held - live();
    println!("column={column} reopen={round} stroke={col:?} maps8 bytes={bytes} retained={delta} ({:.4} MiB) pinned_bound={upper} packed_indexes={} packed_subtracted={}",delta as f64/1048576.,packed-8*std::mem::size_of::<Dungeon>(),upper-packed+8*std::mem::size_of::<Dungeon>());
    drop(pins);
    drop(plain);
}
fn main() {
    bucket_check();
    for column in [true, false] {
        for round in [false, true] {
            check(column, round, None);
        }
    }
    for x in [62, 63, 64, 70, 71, 72] {
        check(false, false, Some(x));
    }
}
