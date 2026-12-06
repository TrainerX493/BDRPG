//! Measure native history cost for one map size per process.
//! cargo run --release --example history_cost -- 32
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, History, NodeId};
use bdrpg::spatial::{Cell, Side};
use std::time::{Duration, Instant};

const ROUNDS: usize = 20;
const WIDTH: usize = 8;

fn grid_node(size: usize, x: usize, z: usize) -> NodeId {
    NodeId((1 + x + z * size) as u64)
}

fn initial_map(size: usize) -> Dungeon {
    let mut edits = Vec::with_capacity(size * size + size * size / 8 + 1);
    for z in 0..size {
        for x in 0..size {
            edits.push(Edit::Paint(
                grid_node(size, x, z),
                Cell::new(x as i32, z as i32, 0),
            ));
        }
    }
    for z in (0..size).step_by(8) {
        for x in 0..size {
            edits.push(Edit::SetBoundary(
                grid_node(size, x, z),
                Side::North,
                Boundary {
                    id: BoundaryId((1 + z / 8 * size + x) as u64),
                    kind: BoundaryKind::Wall,
                },
            ));
        }
    }
    edits.push(Edit::SetStart(Some(grid_node(size, 0, 0))));
    Dungeon::default()
        .edited(&edits)
        .expect("valid initial map")
}

fn extension_node(size: usize, round: usize, column: usize) -> NodeId {
    NodeId((1 + size * size + round * WIDTH + column) as u64)
}

fn extension_cell(size: usize, round: usize, column: usize) -> Cell {
    Cell::new((size + column) as i32, (round * 2) as i32, 0)
}

fn extension_boundary(size: usize, round: usize, column: usize, kind: BoundaryKind) -> Boundary {
    Boundary {
        id: BoundaryId((1 + size * size / 8 + round * WIDTH + column) as u64),
        kind,
    }
}

fn strokes(size: usize) -> Vec<Vec<Edit>> {
    let mut strokes = Vec::new();
    for round in 0..ROUNDS {
        let floor = |column| extension_node(size, round, column);
        let boundary = |column, kind| {
            Edit::SetBoundary(
                floor(column),
                Side::North,
                extension_boundary(size, round, column, kind),
            )
        };
        strokes.push(
            (0..WIDTH)
                .map(|column| Edit::Paint(floor(column), extension_cell(size, round, column)))
                .collect(),
        );
        strokes.push(
            (0..WIDTH)
                .map(|column| boundary(column, BoundaryKind::Wall))
                .collect(),
        );
        strokes.push(vec![
            boundary(2, BoundaryKind::Door),
            boundary(5, BoundaryKind::Door),
        ]);
        strokes.push(vec![Edit::Erase(floor(6)), Edit::Erase(floor(7))]);
        strokes.push(vec![Edit::SetStart(Some(floor(0)))]);
    }
    strokes
}

fn check_layout(map: &Dungeon, size: usize, rounds: usize) {
    assert_eq!(map.floors().len(), size * size + 6 * rounds);
    assert_eq!(map.boundaries().len(), size * size / 8 + 6 * rounds);
    assert_eq!(map.start(), Some(extension_node(size, rounds - 1, 0)));
    for z in 0..size {
        for x in 0..size {
            let cell = Cell::new(x as i32, z as i32, 0);
            assert_eq!(map.at(cell), Some(grid_node(size, x, z)));
            if z % 8 == 0 {
                let wall = map.boundaries()[&cell.edge(Side::North)];
                assert_eq!(wall.kind, BoundaryKind::Wall);
                assert_eq!(wall.id, BoundaryId((1 + z / 8 * size + x) as u64));
            }
        }
    }
    for round in 0..rounds {
        for column in 0..6 {
            let cell = extension_cell(size, round, column);
            let kind = if column == 2 || column == 5 {
                BoundaryKind::Door
            } else {
                BoundaryKind::Wall
            };
            assert_eq!(map.at(cell), Some(extension_node(size, round, column)));
            assert_eq!(
                map.boundaries().get(&cell.edge(Side::North)),
                Some(&extension_boundary(size, round, column, kind))
            );
        }
    }
}

fn measure_commits(history: &mut History, strokes: &[Vec<Edit>]) -> (Duration, Duration) {
    let mut times = Vec::with_capacity(strokes.len());
    for stroke in strokes {
        let start = Instant::now();
        history.commit(stroke).expect("valid editing stroke");
        times.push(start.elapsed());
    }
    let total = times.iter().sum();
    times.sort_unstable();
    (total, times[(times.len() * 95).div_ceil(100) - 1])
}

fn rss_kib() -> Option<i64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))?;
    line.split_whitespace().next()?.parse().ok()
}

fn rss_growth(before: Option<i64>, after: Option<i64>) -> String {
    before
        .zip(after)
        .map_or_else(|| "unavailable".to_owned(), |(a, b)| (b - a).to_string())
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let size = match args.as_slice() {
        [value] if value == "32" => 32,
        [value] if value == "128" => 128,
        _ => return Err("usage: history_cost <32|128> (one size per process)".into()),
    };

    let mut history = History::new(initial_map(size));
    let batches = strokes(size);
    let center = batches.len() / 2;
    let initial_rss = rss_kib();
    let (fill, _) = measure_commits(&mut history, &batches[..center]);
    let full_rss = rss_kib();
    let (evict, p95) = measure_commits(&mut history, &batches[center..]);
    let evict_rss = rss_kib();

    check_layout(history.map(), size, ROUNDS);
    let start = Instant::now();
    for _ in 0..center {
        assert!(history.undo());
    }
    let undo = start.elapsed();
    assert!(!history.undo(), "oldest revisions should be evicted");
    check_layout(history.map(), size, ROUNDS / 2);
    let start = Instant::now();
    for _ in 0..center {
        assert!(history.redo());
    }
    let redo = start.elapsed();
    assert!(!history.redo());
    check_layout(history.map(), size, ROUNDS);

    // Drop the last round and branch from a new edit.
    for _ in 0..5 {
        assert!(history.undo());
    }
    check_layout(history.map(), size, ROUNDS - 1);
    let fresh = extension_node(size, ROUNDS, 0);
    let at = extension_cell(size, ROUNDS, 0);
    history.commit(&[Edit::Paint(fresh, at)]).expect("branch");
    assert_eq!(history.map().at(at), Some(fresh));
    assert!(!history.redo(), "new edit should discard redo");

    println!(
        "size={size} fill50_us={} evict50_us={} evict_p95_us={} undo50_ns={} redo50_ns={} fill_rss_delta_kib={} evict_rss_delta_kib={}",
        fill.as_micros(),
        evict.as_micros(),
        p95.as_micros(),
        undo.as_nanos(),
        redo.as_nanos(),
        rss_growth(initial_rss, full_rss),
        rss_growth(initial_rss, evict_rss),
    );
    Ok(())
}
