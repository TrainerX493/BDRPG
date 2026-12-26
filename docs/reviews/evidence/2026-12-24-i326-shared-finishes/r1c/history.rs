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
fn main() {
    for dense in [false, true] {
        for (x, n, across) in [
            (64, 64, false),
            (63, 96, false),
            (64, 96, false),
            (63, 128, false),
            (64, 128, false),
            (64, 128, true),
        ] {
            let init = (1..=128 * 128)
                .map(|i| Edit::PaintFinish(NodeId(i), Finish::Step))
                .collect::<Vec<_>>();
            let mut maps = (0..8)
                .map(|_| History::new(initial_map(128, dense).edited(&init).unwrap()))
                .collect::<Vec<_>>();
            let base = live();
            for h in &mut maps {
                for t in 0..50 {
                    let f = if t % 2 == 0 {
                        Finish::Ramp
                    } else {
                        Finish::Step
                    };
                    let batch = ((128 - n) / 2..(128 + n) / 2)
                        .map(|z| {
                            Edit::PaintFinish(
                                if across {
                                    grid_node(128, z, x)
                                } else {
                                    grid_node(128, x, z)
                                },
                                f,
                            )
                        })
                        .collect::<Vec<_>>();
                    h.commit(&batch).unwrap();
                }
                for _ in 0..50 {
                    assert!(h.undo());
                }
                assert!(!h.undo());
                for _ in 0..50 {
                    assert!(h.redo());
                }
                assert!(!h.redo() && h.map().finishes().all(|(_, _, f)| f == Finish::Step));
            }
            let retained = live() - base;
            let status = std::fs::read_to_string("/proc/self/status").unwrap();
            println!("8 maps x 50 x {n}, position={x} dense_walls={dense} horizontal={across}: retained={:.3} MiB ({retained} bytes), process {}",retained as f64/1048576.,status.lines().find(|s|s.starts_with("VmRSS:")).unwrap());
            drop(maps);
        }
    }
}
