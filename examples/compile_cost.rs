//! Time `compile` on a filled square map with exterior walls, one size per process.
//! cargo run --release --example compile_cost -- 128
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::spatial::Cell;
use std::time::{Duration, Instant};

const RUNS: usize = 11;

fn main() {
    let size: i32 = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse().ok())
        .expect("usage: compile_cost SIZE");
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    for z in 0..size {
        for x in 0..size {
            edits.push(Edit::Paint(
                NodeId((1 + x + z * size) as u64),
                Cell::new(x, z, 0),
            ));
        }
    }
    edits.push(Edit::SetStart(Some(NodeId(1))));
    let map = Dungeon::default().edited(&edits).expect("valid map");
    let mut times: Vec<Duration> = (0..RUNS)
        .map(|_| {
            let started = Instant::now();
            std::hint::black_box(map.compile());
            started.elapsed()
        })
        .collect();
    times.sort();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    println!(
        "{size}x{size}: median {:.2} ms, min {:.2} ms, max {:.2} ms over {RUNS} compiles",
        ms(times[RUNS / 2]),
        ms(times[0]),
        ms(times[RUNS - 1]),
    );
}
