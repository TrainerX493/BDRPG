//! Reviewer probe: heap bytes and time to clone a compiled dense map (Walk::start's copy).
#[path = "../fixtures/dense.rs"]
mod dense;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;
struct Count;
static LIVE: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { LIVE.fetch_add(l.size(), Relaxed); unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { LIVE.fetch_sub(l.size(), Relaxed); unsafe { System.dealloc(p, l) } }
}
#[global_allocator]
static A: Count = Count;
fn main() {
    for size in [32, 64, 128] {
        let map = dense::map(size);
        let before = LIVE.load(Relaxed);
        let compiled = map.compile();
        let one = LIVE.load(Relaxed) - before;
        let t = Instant::now();
        let copy = compiled.clone();
        let dt = t.elapsed();
        let two = LIVE.load(Relaxed) - before;
        println!("{size}x{size}: compiled {:.2} MiB, clone adds {:.2} MiB in {:.2} ms", one as f64 / 1048576., (two - one) as f64 / 1048576., dt.as_secs_f64() * 1e3);
        drop(copy);
    }
}
