//! Time `compile` 11 times on a filled SIZE x SIZE map with exterior walls:
//! cargo run --release --example compile_cost -- 128
#[path = "../fixtures/dense.rs"]
mod dense;

use std::time::{Duration, Instant};

fn main() {
    let size: i32 = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse().ok())
        .expect("usage: compile_cost SIZE");
    let map = dense::map(size);
    let runs = 11;
    let mut times: Vec<Duration> = (0..runs)
        .map(|_| {
            let started = Instant::now();
            std::hint::black_box(map.compile());
            started.elapsed()
        })
        .collect();
    times.sort();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    println!(
        "{size}x{size}: median {:.2} ms, min {:.2} ms, max {:.2} ms over {runs} compiles",
        ms(times[runs / 2]),
        ms(times[0]),
        ms(times[runs - 1]),
    );
}
