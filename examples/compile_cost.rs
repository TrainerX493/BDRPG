//! Time `compile`, one map per process:
//! - `SIZE`: a filled square map with exterior walls, 11 compiles.
//! - `coincident N`: N 1024-riser flights between the same two cells, 3 compiles.
//! - `stacked N`: N 1024-riser flights one above another over the same squares, 3 compiles.
//!
//! cargo run --release --example compile_cost -- 128
use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{LinkId, Traversal};
use bdrpg::spatial::Cell;
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let count = |arg: Option<&String>| -> u64 {
        arg.and_then(|arg| arg.parse().ok())
            .expect("usage: compile_cost SIZE | coincident N | stacked N")
    };
    let (name, map, runs) = match args.first().map(String::as_str) {
        Some(mode @ ("coincident" | "stacked")) => {
            let n = count(args.get(1));
            (format!("{mode} {n}"), flights(n, mode == "stacked"), 3)
        }
        _ => {
            let size = count(args.first()) as i32;
            (format!("{size}x{size}"), grid(size), 11)
        }
    };
    let mut times: Vec<Duration> = (0..runs)
        .map(|_| {
            let started = Instant::now();
            std::hint::black_box(map.compile());
            started.elapsed()
        })
        .collect();
    times.sort();
    let compiled = map.compile();
    let stairs = map
        .transitions()
        .keys()
        .filter(|&&id| compiled.traversal(LinkId::Transition(id)) == Some(&Traversal::Stair))
        .count();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    println!(
        "{name}: median {:.2} ms, min {:.2} ms, max {:.2} ms over {runs} compiles; {stairs} clear flights",
        ms(times[runs / 2]),
        ms(times[0]),
        ms(times[runs - 1]),
    );
}

fn grid(size: i32) -> Dungeon {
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
    Dungeon::default().edited(&edits).expect("valid map")
}

/// Coincident flights all climb one 1024 mm level in 1 mm risers (I9 F1).
/// Stacked flights each climb one 2048 mm level in 2 mm risers, two levels apart,
/// so no flight's body meets the floors or treads above it.
fn flights(n: u64, stacked: bool) -> Dungeon {
    let (elevation_mm, step_mm) = if stacked { (2048, 2) } else { (1024, 1) };
    let mut edits = vec![Edit::SetDimensions(Dimensions {
        elevation_mm,
        step_mm,
        tread_min_mm: 1,
        ..Dimensions::default()
    })];
    for k in 0..n {
        let level = if stacked { 2 * k as i16 } else { 0 };
        let (from, to) = (NodeId(2 * k + 1), NodeId(2 * k + 2));
        if stacked || k == 0 {
            edits.push(Edit::Paint(from, Cell::new(0, 0, level)));
            edits.push(Edit::Paint(to, Cell::new(2, 0, level + 1)));
        }
        let (from, to) = if stacked {
            (from, to)
        } else {
            (NodeId(1), NodeId(2))
        };
        let id = TransitionId(k + 1);
        edits.push(Edit::AddTransition(Transition {
            id,
            from,
            to,
            kind: TransitionKind::Stair,
        }));
        edits.push(Edit::SetStairRun(id, true));
    }
    edits.push(Edit::SetStart(Some(NodeId(1))));
    Dungeon::default().edited(&edits).expect("valid map")
}
