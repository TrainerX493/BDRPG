//! Timed CPU scene rendering, not native window or input timing.
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::spatial::{Cell, Side};
use std::hint::black_box;
use std::time::Instant;

mod scene;

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let depth = match mode.as_str() {
        "close" => 2.525,
        "distant" => 16.,
        _ => panic!("expected close or distant"),
    };
    let mut edits = Vec::new();
    for (i, x) in (-16..=16).enumerate() {
        let id = (i + 1) as u64;
        edits.push(Edit::Paint(NodeId(id), Cell::new(x, 0, -2)));
        edits.push(Edit::SetBoundary(NodeId(id), Side::North, Boundary {
            id: BoundaryId(id),
            kind: BoundaryKind::Wall,
        }));
    }
    let map = Dungeon::default().edited(&edits).unwrap().compile();
    let sample = |i: usize| {
        // Use the same subpixel phase shifts in both versions.
        let eye = [1., 1.65 + i as f64 / 800., depth + 0.1];
        black_box(scene::render(black_box(&map), eye, 0., [768, 432]))
    };
    for i in 0..6 { assert!(sample(i)[(384, 216)].r() > 28); }
    let raw: Vec<_> = (0..21).map(|i| {
        let start = Instant::now();
        black_box(sample(i));
        start.elapsed().as_micros()
    }).collect();
    let mut sorted = raw.clone();
    sorted.sort_unstable();
    println!("{mode} depth_m={depth} raw_us={raw:?} median_us={} range_us={}..{}",
             sorted[sorted.len()/2], sorted[0], sorted[sorted.len()-1]);
}
