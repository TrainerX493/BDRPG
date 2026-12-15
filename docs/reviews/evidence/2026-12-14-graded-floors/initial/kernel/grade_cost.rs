//! Synthetic allocator/time sample for compiled floor grades. Not part of shipping code.
use bdrpg::dungeon::{Dungeon, Edit, History, NodeId};
use bdrpg::spatial::{Cell, Elevation};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Counted;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            let live = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
            PEAK.fetch_max(live, Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counted = Counted;

fn synthetic(side: usize, smoothed: bool) -> (Dungeon, Vec<NodeId>) {
    let mut edits = Vec::new();
    let mut low = Vec::new();
    for z in 0..side {
        let lower = z % 4 == 0 || z % 4 == 3;
        for x in 0..side {
            let id = NodeId(1 + (z * side + x) as u64);
            edits.push(Edit::Paint(
                id,
                Cell {
                    x: x as i32,
                    z: z as i32,
                    level: Elevation::from_tenths(if lower { 0 } else { 6 }).unwrap(),
                },
            ));
            if lower {
                low.push(id);
                if smoothed {
                    edits.push(Edit::SetSmoothUphill(id, true));
                }
            }
        }
    }
    (Dungeon::default().edited(&edits).unwrap(), low)
}

fn map_heap(map: &Dungeon) -> i64 {
    let before = LIVE.load(Relaxed);
    let separate = Dungeon::from_records(&map.records()).unwrap();
    black_box(&separate);
    (LIVE.load(Relaxed) - before) as i64
}

fn main() {
    let [side, mode] = std::env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let side: usize = side.parse().unwrap();
    assert!([8, 128].contains(&side));
    assert!(["stepped", "smooth"].contains(&mode.as_str()));
    let smoothed = mode == "smooth";
    let (map, low) = synthetic(side, smoothed);
    let ordinary = low.len();
    let base = LIVE.load(Relaxed);
    let mut samples = [0.0_f64; 7];
    let mut compiled_peak = 0;
    let mut compiled_live = 0;
    for dt in &mut samples {
        PEAK.store(base, Relaxed);
        let start = Instant::now();
        let compiled = black_box(map.compile());
        *dt = start.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(compiled.ramps().len(), if smoothed { ordinary } else { 0 });
        assert_eq!(
            compiled.step_risers().len(),
            if smoothed { 0 } else { ordinary }
        );
        compiled_peak = compiled_peak.max(PEAK.load(Relaxed) - base);
        compiled_live = compiled_live.max(LIVE.load(Relaxed) - base);
    }
    samples.sort_unstable_by(f64::total_cmp);
    let mut history = History::new(map);
    let history_base = LIVE.load(Relaxed) as i64;
    let current_base = map_heap(history.map());
    for i in 0..50 {
        let id = low[i % low.len()];
        let enabled = history.map().smooth_uphill(id);
        history
            .commit(&[Edit::SetSmoothUphill(id, !enabled)])
            .unwrap();
    }
    let live_after = LIVE.load(Relaxed) as i64;
    let history_delta = live_after - history_base - (map_heap(history.map()) - current_base);
    let rss = std::fs::read_to_string("/proc/self/status").unwrap();
    let peak_rss = rss.lines().find(|l| l.starts_with("VmHWM:")).unwrap();
    println!(
        "{side}x{side} {mode} ({ordinary} step/ramp sites) \
              median_compile_ms={:.2} peak_compile_heap_delta_KiB={:.1} \
              retained_compiled_heap_delta_KiB={:.1} undo_only_after_50_edits_KiB={:.1} {}",
        samples[3],
        compiled_peak as f64 / 1024.0,
        compiled_live as f64 / 1024.0,
        history_delta as f64 / 1024.0,
        peak_rss.split_whitespace().collect::<Vec<_>>().join(" ")
    );
}
