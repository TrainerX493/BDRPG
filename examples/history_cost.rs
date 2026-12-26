//! Measure native history cost for one map size per process.
//! cargo run --release --example history_cost -- 64
use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, History, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::{Anchor, AnchorId, LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::alloc::{GlobalAlloc, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const ROUNDS: usize = 10;
const WIDTH: usize = 8;
// Per round: WIDTH level-0 floors plus one upper floor; WIDTH walls plus one allocated opening.
const STRIDE: usize = WIDTH + 1;
const CYCLES: usize = 10;
const BRANCH_UNDOS: usize = 4;

/// Counts requested heap bytes, excluding allocator headers and fragmentation.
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

/// Snapshots share storage with the map, so measure a copy rebuilt from its records.
fn heap_bytes(map: &Dungeon) -> usize {
    let records = map.records();
    let before = live();
    let copy = Dungeon::from_records(&records).expect("valid records");
    let size = live() - before;
    drop(copy);
    size
}

/// The heap the history holds beyond its current map, counted from `outside`, the live
/// bytes before the history existed.
fn log_bytes(history: &History, outside: usize) -> i64 {
    let total = live() as i64;
    total - heap_bytes(history.map()) as i64 - outside as i64
}

/// The log after 50 transactions that switch the walls among `sides` between doors and
/// walls. They lie inside the map, so every edit lands in a bucket the map already fills.
fn stroke_log_bytes(size: usize, dense: bool, sides: &[(usize, usize, Side)]) -> i64 {
    let outside = live();
    let mut history = History::new(initial_map(size, dense));
    let walls: Vec<_> = sides
        .iter()
        .filter_map(|&(x, z, side)| {
            let edge = Cell::new(x as i32, z as i32, 0).edge(side);
            let id = history.map().boundaries().get(&edge)?.id;
            Some((grid_node(size, x, z), side, id))
        })
        .collect();
    let base = log_bytes(&history, outside);
    for step in 0..50 {
        let kind = if step % 2 == 0 {
            BoundaryKind::Door
        } else {
            BoundaryKind::Wall
        };
        let edits: Vec<Edit> = walls
            .iter()
            .map(|&(node, side, id)| Edit::SetBoundary(node, side, Boundary { id, kind }))
            .collect();
        history.commit(&edits).expect("valid in-map stroke");
    }
    log_bytes(&history, outside) - base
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

/// Ten transactions per round on row `2 * round` east of the square, then one branch
/// transaction per cycle on row -2. All IDs come from the initial map's allocators.
fn strokes(size: usize, map: &Dungeon) -> Vec<Vec<Edit>> {
    let node0 = map.next_node_id().unwrap().0 as usize;
    let boundary0 = map.next_boundary_id().unwrap().0 as usize;
    let transition0 = map.next_transition_id().unwrap().0;
    let surface0 = map.layout().next_surface_id().unwrap().0;
    let anchor0 = map.layout().next_anchor_id().unwrap().0;
    let node = |round: usize, column: usize| NodeId((node0 + round * STRIDE + column) as u64);
    let cell = |round: usize, column: usize, level: i16| {
        Cell::new((size + column) as i32, (round * 2) as i32, level)
    };
    let boundary = |round: usize, column: usize, kind| Boundary {
        id: BoundaryId((boundary0 + round * STRIDE + column) as u64),
        kind,
    };
    let mut strokes = Vec::with_capacity(ROUNDS * 10 + CYCLES);
    for round in 0..ROUNDS {
        let floor = |column| node(round, column);
        let wall = |column, kind| {
            Edit::SetBoundary(floor(column), Side::North, boundary(round, column, kind))
        };
        let portal = TransitionId(transition0 + round as u64);
        let surface = SurfaceId(surface0 + round as u64);
        let units = i64::from(map.layout().subdivisions());
        let row = (round * 2 + 1) as i64;
        strokes.extend([
            (0..WIDTH)
                .map(|column| Edit::Paint(floor(column), cell(round, column, 0)))
                .collect(),
            (0..WIDTH)
                .map(|column| wall(column, BoundaryKind::Wall))
                .collect(),
            vec![wall(2, BoundaryKind::Door), wall(5, BoundaryKind::Door)],
            // Reuses the wall's ID, then allocates the next boundary ID for a bare edge.
            vec![
                Edit::Open(floor(3), Side::North),
                Edit::Open(floor(4), Side::South),
            ],
            vec![Edit::Layout(LayoutEdit::AddSurface(
                surface,
                Surface {
                    min: [size as i64 * units, row * units],
                    max: [(size + WIDTH) as i64 * units, (row + 1) * units],
                    level: Elevation::from_level(0),
                },
            ))],
            vec![
                Edit::Layout(LayoutEdit::AddAnchor(
                    AnchorId(anchor0 + 2 * round as u64),
                    Anchor {
                        owner: SurfaceRef::Custom(surface),
                        offset: [units / 2, units / 2],
                    },
                )),
                Edit::Layout(LayoutEdit::AddAnchor(
                    AnchorId(anchor0 + 2 * round as u64 + 1),
                    Anchor {
                        owner: SurfaceRef::Floor(floor(1)),
                        offset: [0, 0],
                    },
                )),
            ],
            vec![
                Edit::Paint(floor(WIDTH), cell(round, 0, 1)),
                Edit::AddTransition(Transition {
                    id: portal,
                    from: floor(0),
                    to: floor(WIDTH),
                    kind: TransitionKind::Portal,
                }),
            ],
            vec![Edit::SetSmoothUphill(floor(0), true)],
            vec![Edit::Erase(floor(6)), Edit::Erase(floor(7))],
            vec![Edit::SetStart(Some(floor(0)))],
        ]);
    }
    for cycle in 0..CYCLES {
        let fresh = node(ROUNDS, cycle);
        strokes.push(vec![
            Edit::Paint(fresh, Cell::new((size + cycle) as i32, -2, 0)),
            Edit::SetBoundary(
                fresh,
                Side::North,
                boundary(ROUNDS, cycle, BoundaryKind::Wall),
            ),
        ]);
    }
    strokes
}

/// Stroke indices from the initial map, ignoring the 50-entry cap.
struct Oracle {
    done: Vec<usize>,
    undone: Vec<usize>,
}

impl Oracle {
    fn commit(&mut self, stroke: usize) {
        self.done.push(stroke);
        self.undone.clear();
    }
    fn undo(&mut self) {
        self.undone.push(self.done.pop().unwrap());
    }
    fn redo(&mut self) {
        self.done.push(self.undone.pop().unwrap());
    }
    /// Compare geometry only: undo and redo carry allocation high-water marks forward.
    fn check(&self, map: &Dungeon, initial: &Dungeon, strokes: &[Vec<Edit>]) {
        let expected = self.done.iter().fold(initial.clone(), |map, &i| {
            map.edited(&strokes[i]).expect("replayable stroke")
        });
        assert_eq!(map.floors(), expected.floors());
        assert_eq!(map.boundaries(), expected.boundaries());
        assert_eq!(map.transitions(), expected.transitions());
        assert!(map.smooth_uphill_tiles().eq(expected.smooth_uphill_tiles()));
        assert_eq!(map.start(), expected.start());
        let (actual, expected) = (map.layout().records(), expected.layout().records());
        assert_eq!(actual.surfaces, expected.surfaces);
        assert_eq!(actual.anchors, expected.anchors);
    }
}

fn measure_commits(
    history: &mut History,
    oracle: &mut Oracle,
    strokes: &[Vec<Edit>],
    range: std::ops::Range<usize>,
) -> (Duration, Duration) {
    let mut times = Vec::with_capacity(range.len());
    for i in range {
        let start = Instant::now();
        history.commit(&strokes[i]).expect("valid editing stroke");
        times.push(start.elapsed());
        oracle.commit(i);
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (size, dense) = match args.as_slice() {
        [size] => (size, false),
        [size, mode] if mode == "dense" => (size, true),
        _ => (&String::new(), false),
    };
    let size = size
        .parse()
        .ok()
        .filter(|&size: &usize| size > 0)
        .ok_or("usage: history_cost SIZE [dense] (one size per process, e.g. 32, 64 or 128)")?;

    let initial = initial_map(size, dense);
    let batches = strokes(size, &initial);
    let main = ROUNDS * 10;
    let center = main / 2;
    let mut oracle = Oracle {
        done: Vec::with_capacity(batches.len()),
        undone: Vec::with_capacity(batches.len()),
    };
    let outside = live();
    // Built separately so the history shares no storage with `initial`.
    let mut history = History::new(initial_map(size, dense));
    let snapshot_start = heap_bytes(history.map());
    let base = log_bytes(&history, outside);
    let initial_rss = rss_kib();

    let (fill, _) = measure_commits(&mut history, &mut oracle, &batches, 0..center);
    let fill_rss = rss_kib();
    let fill_log = log_bytes(&history, outside) - base;
    let (evict, p95) = measure_commits(&mut history, &mut oracle, &batches, center..main);
    let evict_rss = rss_kib();
    let evict_log = log_bytes(&history, outside) - base;
    let snapshot_end = heap_bytes(history.map());
    oracle.check(history.map(), &initial, &batches);

    let start = Instant::now();
    for _ in 0..center {
        assert!(history.undo());
    }
    let undo = start.elapsed();
    assert!(!history.undo(), "oldest revisions should be evicted");
    (0..center).for_each(|_| oracle.undo());
    oracle.check(history.map(), &initial, &batches);
    let start = Instant::now();
    for _ in 0..center {
        assert!(history.redo());
    }
    let redo = start.elapsed();
    assert!(!history.redo());
    (0..center).for_each(|_| oracle.redo());
    oracle.check(history.map(), &initial, &batches);

    // Each cycle undoes four, redoes one, then abandons the other three with a new edit.
    let start = Instant::now();
    for cycle in 0..CYCLES {
        for _ in 0..BRANCH_UNDOS {
            assert!(history.undo());
        }
        assert!(history.redo());
        history.commit(&batches[main + cycle]).expect("branch");
        assert!(!history.redo(), "new edit should discard redo");
    }
    let branch = start.elapsed();
    let branch_log = log_bytes(&history, outside) - base;
    for cycle in 0..CYCLES {
        (0..BRANCH_UNDOS).for_each(|_| oracle.undo());
        oracle.redo();
        oracle.commit(main + cycle);
    }
    oracle.check(history.map(), &initial, &batches);
    drop(history);

    // The same 100 transactions without history: each replaced map is dropped.
    let mut map = initial.clone();
    let start = Instant::now();
    for stroke in &batches[..main] {
        map = map.edited(stroke).expect("valid editing stroke");
    }
    let plain = start.elapsed();
    // North walls of row 32 at 128², which every fixture has, and the band line at row 64.
    let (row, middle) = (size / 4 / 8 * 8, size / 4..size * 3 / 4);
    let north = |x, z| (x, z, Side::North);
    let in_row: Vec<_> = middle.clone().map(|x| north(x, row)).collect();
    let in_column: Vec<_> = middle.map(|z| north(size / 2, z)).collect();
    let full_row: Vec<_> = (0..size).map(|x| north(x, row)).collect();
    let band_line: Vec<_> = (0..size)
        .flat_map(|x| [(x, size / 2 - 1, Side::West), north(x, size / 2)])
        .collect();
    let stroke_logs = [&in_row, &in_column, &full_row, &band_line]
        .map(|sides| stroke_log_bytes(size, dense, sides) / 1024);

    let kib = |bytes: usize| bytes / 1024;
    let log_kib = |bytes: i64| bytes / 1024;
    println!(
        "size={size} walls={} fill50_us={} evict50_us={} evict_p95_us={} undo50_ns={} redo50_ns={} branch10_us={} plain100_us={} map_start_kib={} map_end_kib={} log_fill_kib={} log_evict_kib={} log_branch_kib={} log_row_kib={} log_column_kib={} log_full_row_kib={} log_band_line_kib={} fill_rss_delta_kib={} evict_rss_delta_kib={}",
        if dense { "dense" } else { "every8" },
        fill.as_micros(),
        evict.as_micros(),
        p95.as_micros(),
        undo.as_nanos(),
        redo.as_nanos(),
        branch.as_micros(),
        plain.as_micros(),
        kib(snapshot_start),
        kib(snapshot_end),
        log_kib(fill_log),
        log_kib(evict_log),
        log_kib(branch_log),
        stroke_logs[0],
        stroke_logs[1],
        stroke_logs[2],
        stroke_logs[3],
        rss_growth(initial_rss, fill_rss),
        rss_growth(initial_rss, evict_rss),
    );
    Ok(())
}

#[test]
fn painted_row_erases_fit_the_eight_map_history_budget() {
    use bdrpg::dungeon::Finish;

    for column_major in [true, false] {
        let mut records = initial_map(128, true).records();
        if column_major {
            for (_, cell) in &mut records.floors {
                std::mem::swap(&mut cell.x, &mut cell.z);
            }
            for boundary in &mut records.boundaries {
                boundary.side = match boundary.side {
                    Side::North => Side::West,
                    Side::West => Side::North,
                    Side::South => Side::East,
                    Side::East => Side::South,
                };
            }
        }
        let paint: Vec<_> = records
            .floors
            .iter()
            .map(|&(id, _)| Edit::PaintFinish(id, Finish::Step))
            .collect();
        for reopen in [false, true] {
            let mut histories = Vec::new();
            for _ in 0..8 {
                let painted = Dungeon::from_records(&records)
                    .unwrap()
                    .edited(&paint)
                    .unwrap();
                let original = painted.records();
                assert_eq!(original.finishes.len(), 2 * 128 * 127);
                let mut history = History::new(if reopen {
                    Dungeon::from_records(&original).unwrap()
                } else {
                    painted
                });
                for z in (10..110).step_by(2) {
                    let row: Vec<_> = (0..128)
                        .map(|x| Edit::Erase(history.map().at(Cell::new(x, z, 0)).unwrap()))
                        .collect();
                    history.commit(&row).unwrap();
                }
                let erased = history.map().clone();
                assert_eq!(erased.floors().len(), 128 * 78);
                for _ in 0..50 {
                    assert!(history.undo());
                }
                assert!(!history.undo());
                assert_eq!(history.map().records(), original);
                for _ in 0..50 {
                    assert!(history.redo());
                }
                assert!(!history.redo());
                assert_eq!(history.map(), &erased);
                histories.push(history);
            }
            // Pin current buckets. Counting their original indexes too gives an upper bound.
            let current: Vec<_> = histories.iter().map(|h| h.map().clone()).collect();
            let before = live();
            drop(histories);
            let retained = before - live();
            drop(current);
            assert!(
                retained <= 256 * 1024 * 1024,
                "{retained} bytes, column_major={column_major}, reopen={reopen}"
            );
        }
    }
}
