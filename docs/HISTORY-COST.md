# Undo history benchmark

Each native map document keeps an undo log of up to 50 revisions. The map stores its floors, occupancy and boundaries in [`Chunked`](../src/chunked.rs) maps, so a revision shares every bucket its transaction left alone. [`examples/history_cost.rs`](../examples/history_cost.rs) measures what the log costs in time and memory for one map per process.

```sh
cargo build --release --locked --offline --example history_cost
for run in $(seq 15); do
    for args in "128" "128 dense"; do
        echo "load=$(cut -d' ' -f1 /proc/loadavg) $(./target/release/examples/history_cost $args)"
    done
done
```

## Workload

The fixture is a filled square with north walls on every eighth row. With `dense`, it has north and west walls on every cell instead. All commands are prepared before timing, with IDs taken from the fixture's allocators. Ten rounds east of the square each commit ten transactions on a new row:

1. Paint eight floors.
2. Draw a north wall on each.
3. Change two walls to doors.
4. Open one wall, keeping its ID, and open one bare edge, which allocates a boundary ID.
5. Add a custom layout surface.
6. Add two anchors, one on that surface and one on a floor.
7. Paint an upper-level floor and add a stair to it.
8. Mark the stair as a stair run.
9. Erase two floors.
10. Move the start.

The first 50 transactions fill the log (`fill50_us`). The next 50 also evict the oldest revision (`evict50_us`, with nearest-rank p95 per transaction). The program then times 50 undos and 50 redos as groups, and checks that the 51st undo fails. The branching phase runs ten cycles: undo four, redo one, then commit a new transaction, which abandons the other three redo revisions, and check that redo now fails (`branch10_us`). Finally the same 100 transactions run with no history (`plain100_us`): each clones the map into a candidate, applies the edits and drops the replaced map. This baseline runs after the history is dropped.

Those rounds edit east of the square, in buckets the map does not fill yet. After the timed phases, a separate history on a fresh copy of the fixture commits 50 transactions inside the map: each switches the north walls of the middle half of row 32 (64 sides at 128²) between door and wall (`log_inside_kib`).

Outside the timed sections, a replay oracle checks the map after each phase. It applies the transactions that should be in effect to the fixture and compares floors, boundaries, transitions, stair runs, start, surfaces and anchors.

## Method

The example installs a counting global allocator that tracks live requested heap bytes, without allocator headers or fragmentation. Revisions share storage with the current map, so a clone no longer measures anything. `map_*_kib` is the allocation of a copy rebuilt from the map's records, which shares nothing. `log_*_kib` is the live heap minus the bytes alive before the history existed, minus that rebuilt copy, less the same quantity before the first edit: what the history holds beyond its current map. These values do not vary between runs. On whole-map snapshots this method gives the same log sizes as the earlier clone-based one. The counting adds one relaxed atomic operation per allocation, which is below the run-to-run noise.

`*_rss_delta_kib` is the growth of `VmRSS` from `/proc/self/status` since just before the first edit. It includes allocator retention and other process memory, and prints `unavailable` off Linux. The load column is the one-minute average from `/proc/loadavg`, so it lags short runs. Measurements cover the kernel's editing and history calls only; window input, compilation, rendering and disk access are separate.

## Results

Release build on the development host, an Intel Core i7-1185G7 (8 threads, `powersave` governor), 2026-12-11. Before is master at `287d6d1`, with whole-map snapshots; after is H1 (#43). Fifteen runs each ran the sparse fixture, the dense fixture and `compile_cost 128`, alternating before and after within every run, at load 4.2–5.0 while other agents built. Each cell gives the median and the range.

| Measure at 128² | Sparse, before | Sparse, after | Dense, before | Dense, after |
|---|---|---|---|---|
| Fill, 50 transactions | 36.9 ms (34.5–66.2) | 0.57 ms (0.55–0.81) | 131.9 ms (128.3–195.0) | 0.80 ms (0.77–1.03) |
| Evict, 50 transactions | 31.3 ms (27.2–49.4) | 1.17 ms (1.10–2.31) | 102.0 ms (98.3–150.4) | 1.57 ms (1.16–1.80) |
| Eviction p95 | 824 µs (685–1,465) | 39 µs (37–100) | 4,077 µs (3,019–5,526) | 54 µs (44–78) |
| 50 undos | 6.7 µs (5.9–7.8) | 6.2 µs (5.8–16.2) | 8.2 µs (7.2–13.3) | 8.7 µs (6.7–9.4) |
| 50 redos | 3.5 µs (3.0–4.5) | 3.0 µs (2.6–4.6) | 3.9 µs (3.3–6.4) | 4.8 µs (3.8–5.6) |
| 10 branch cycles | 9.6 ms (9.2–13.7) | 0.47 ms (0.45–1.35) | 34.0 ms (29.7–48.5) | 0.62 ms (0.52–1.32) |
| Same 100 transactions, no history | 47.2 ms (44.8–61.6) | 1.89 ms (1.81–2.96) | 234.1 ms (225.4–259.3) | 2.51 ms (1.76–2.97) |
| Map heap, before / after edits | 1,497 / 1,511 KiB | 1,493 / 1,508 KiB | 5,272 / 5,287 KiB | 5,322 / 5,337 KiB |
| Log after fill / evict / branching | 75,157 / 75,535 / 45,325 KiB | 1,277 / 1,380 / 851 KiB | 268,327 / 268,674 / 161,185 KiB | 1,676 / 1,779 / 1,090 KiB |
| Log after 50 in-map strokes | 74,874 KiB | 3,226 KiB | 268,034 KiB | 44,025 KiB |
| RSS growth after fill / evict | 74,156 / 77,600 KiB | 68 / 1,836 KiB | 263,636 / 274,824 KiB | 68 / 1,896 KiB |

Sparse is the default fixture, with north walls on every eighth row; dense is `history_cost 128 dense`. Heap sizes were identical in every run, and RSS varied by at most 64 KiB. The in-map row comes from a later batch of five interleaved runs per side at load 0.8–0.9, after master gained #54; its other heap figures matched this table exactly. `compile_cost 128`, the median of each process's 11 compiles, gave 58.4 ms (45.0–64.7) before and 57.7 ms (56.1–62.7) after.

In the editor, `bdrpg-editor --bench paint|walls` first replays 50 of its strokes on a second copy of the map and prints the heap that copy gained: the log plus the map buckets the last strokes copied. On the dense 128² project that is 7.5 MiB for 57-cell floor strokes and 1.6 MiB for 56-side wall strokes.

## Reading the results

- **Memory.** A revision keeps the buckets its transaction touched plus its own bucket index, so it never costs more than one copy of the map. The benchmark workload edits outside the map, so its full log of 1.3 MiB (sparse) or 1.7 MiB (dense) is a best case. Strokes inside the map copy the filled buckets they touch: 50 strokes of 64 walls keep 3.2 MiB on the sparse map and 43.0 MiB on the dense one, against 73.1 MiB and 261.8 MiB with whole snapshots. The editor's paint bench keeps 7.5 MiB. Logs share nothing across maps, so a project of four sparse 128² maps keeps 12.6 MiB for in-map strokes, down from 295 MiB. The map itself is within 1 % of its old size.
- **Time.** A transaction no longer copies the whole map or compares it with its predecessor, so it takes about 11–16 µs instead of 0.7–2.6 ms. Undo and redo still swap maps in about 0.1 µs. Compiling dominates every edit, and its cost did not change.
- **Worst case.** A transaction that touches every bucket copies the whole map, as every revision did before. Independent review I43 measured 167.5 MiB for 50 full-width wall strokes across the 64-row band line on the dense map, and 84.5 MiB for 50 full-width rows inside one band; whole snapshots keep 261.8 MiB either way. Nothing caps this, because undo is never shortened, so a few dense maps edited with whole-map strokes can still pass the budget. Narrower bands of 32 rows cut the full-width row case to 41.7 MiB per map, at 2.5 MiB for the dense benchmark workload.

The owner set a 256 MiB budget for history on 2026-12-07 and on 2026-12-11 chose shared storage over fewer undo steps.
