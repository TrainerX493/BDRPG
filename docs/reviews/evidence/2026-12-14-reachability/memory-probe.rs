// Memory and time probe for the reachability report (PR #88, R1c-01). Copy it to
// tests/probe_memory.rs and run one map per process, so each peak RSS belongs to one map:
//   PROBE_MAP=line:4096 cargo test --release --test probe_memory -- --ignored --nocapture
// PROBE_MAP is line:N (a straight one-wide line, Start at one end), snake:N (a one-wide
// corridor folded into rows 128 long) or square:SIDE (a filled square).
#[allow(dead_code)]
#[path = "../examples/reachability.rs"]
mod reachability;

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::spatial::Cell;
use reachability::{analyze, render};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Instant;

fn high_water_kib() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|l| l.starts_with("VmHWM:")).unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}

fn paint(cells: impl IntoIterator<Item = (i32, i32)>) -> Dungeon {
    let mut edits: Vec<Edit> = cells
        .into_iter()
        .enumerate()
        .map(|(i, (x, z))| Edit::Paint(NodeId(i as u64 + 1), Cell::new(x, z, 0)))
        .collect();
    edits.push(Edit::SetStart(Some(NodeId(1))));
    Dungeon::default().edited(&edits).unwrap()
}

fn snake(n: i32) -> Vec<(i32, i32)> {
    let width = 128;
    let mut cells = Vec::new();
    for i in 0..n {
        let row = i / width;
        let col = if row % 2 == 0 { i % width } else { width - 1 - i % width };
        cells.push((col, row * 2));
        // A connector cell joins the end of this row to the next one.
        if i % width == width - 1 && i + 1 < n {
            cells.push((col, row * 2 + 1));
        }
    }
    cells
}

#[test]
#[ignore]
fn probe_memory() {
    let spec = std::env::var("PROBE_MAP").expect("PROBE_MAP");
    let (kind, size) = spec.split_once(':').unwrap();
    let size: i32 = size.parse().unwrap();
    let dungeon = match kind {
        "line" => paint((0..size).map(|x| (x, 0))),
        "snake" => paint(snake(size)),
        "square" => paint((0..size).flat_map(|x| (0..size).map(move |z| (x, z)))),
        _ => panic!("unknown map {kind}"),
    };
    let map = dungeon.compile();
    let before = high_water_kib();
    let t = Instant::now();
    let report = analyze(&map).unwrap();
    let seconds = t.elapsed().as_secs_f64();
    let after = high_water_kib();
    let mut hasher = DefaultHasher::new();
    render(&map, &report).hash(&mut hasher);
    println!(
        "PROBE {spec} spaces={} analyze_s={seconds:.3} hwm_before_kib={before} hwm_after_kib={after} analyze_peak_growth_kib={} reachable={} unreachable={} no_way_back={} render_hash={:016x}",
        map.floors().len(),
        after - before,
        report.reachable.len(),
        report.unreachable.len(),
        report.no_way_back.len(),
        hasher.finish()
    );
}
