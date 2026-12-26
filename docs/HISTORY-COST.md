# Undo history benchmark

Each native map document keeps an undo log of up to 50 revisions. The map stores its floors, occupancy, boundaries and painted finishes in [`Chunked`](../src/chunked.rs) maps, so a revision shares every bucket its transaction left alone. [`examples/history_cost.rs`](../examples/history_cost.rs) measures what the log costs in time and memory for one map per process.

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
7. Paint an upper-level floor and add a portal to it.
8. Set Smooth uphill on a floor.
9. Erase two floors.
10. Move the start.

Before #286, step 7 added a stair instead of a portal, and step 8 marked it as a stair run. The results below were measured with those.

The first 50 transactions fill the log (`fill50_us`). The next 50 also evict the oldest revision (`evict50_us`, with nearest-rank p95 per transaction). The program then times 50 undos and 50 redos as groups, and checks that the 51st undo fails. The branching phase runs ten cycles: undo four, redo one, then commit a new transaction, which abandons the other three redo revisions, and check that redo now fails (`branch10_us`). Finally the same 100 transactions run with no history (`plain100_us`): each clones the map into a candidate, applies the edits and drops the replaced map. This baseline runs after the history is dropped.

Those rounds edit east of the square, in buckets the map does not fill yet. After the timed phases, four more histories, each on a fresh copy of the fixture, commit 50 transactions inside the map. Each transaction switches a set of existing walls between door and wall:

- `log_row_kib`: the north walls of the middle half of row 32 (64 sides at 128²);
- `log_column_kib`: the north walls of the middle half of column 64 (64 sides dense, 8 sparse);
- `log_full_row_kib`: every north wall of row 32 (128 sides);
- `log_band_line_kib`: the west walls of row 63 and the north walls of row 64 across the whole map (256 sides dense, 128 sparse). Only the dense map straddles a band boundary; the sparse fixture has no west walls, so there it is a second full row.

Outside the timed sections, a replay oracle checks the map after each phase. It applies the transactions that should be in effect to the fixture and compares floors, boundaries, transitions, Smooth uphill, start, surfaces and anchors.

## Method

The example installs a counting global allocator that tracks live requested heap bytes, without allocator headers or fragmentation. Revisions share storage with the current map, so a clone no longer measures anything. `map_*_kib` is the allocation of a copy rebuilt from the map's records, which shares nothing. `log_*_kib` is the live heap minus the bytes alive before the history existed, minus that rebuilt copy, less the same quantity before the first edit: what the history holds beyond its current map. These values do not vary between runs. On whole-map snapshots this method gives the same log sizes as the earlier clone-based one. The counting adds one relaxed atomic operation per allocation, which is below the run-to-run noise.

`*_rss_delta_kib` is the growth of `VmRSS` from `/proc/self/status` since just before the first edit. It includes allocator retention and other process memory, and prints `unavailable` off Linux. The load column is the one-minute average from `/proc/loadavg`, so it lags short runs. Measurements cover the kernel's editing and history calls only; window input, compilation, rendering and disk access are separate.

## Map tabs and aggregate history · 2026-12-14

The [owner’s budget](https://github.com/TrainerX493/BDRPG/issues/28#issuecomment-7654200903) is **256 MiB of retained undo history across edited maps**. On 2026-12-14 UTC the owner clarified that this replaces the process RSS criterion in [#49](https://github.com/TrainerX493/BDRPG/issues/49). Count active maps, inactive maps and maps whose tabs were closed. Keep up to 50 revisions per map.

Report native process RSS separately. It also includes current and saved maps, the active compiled map, graphics and memory held by the allocator. After eight clean tours of eight maps, master used 383.6 MiB and the candidate used 396.0 MiB. The 12.4 MiB difference matters even though it is outside the undo budget. The last three candidate returns held at 396.0 MiB, and live Rust allocations stayed between 106.09 and 106.40 MiB through all 64 switches. This does not establish a leak or prove there are none. See the [replay, samples and limitations](reviews/evidence/2026-12-14-i49-tabs/) and [pinned comparisons](https://github.com/TrainerX493/BDRPG/tree/f7c0d2b504da945d4e33574163292039b7b40ff5/branch-p2-i49-switch-map-tabs).

At #49, the eight-map test exposed a problem with the original 16-row bands: 50 wide strokes across two bands per map retained 349.7 MiB. Boundaries now share four rows per column, cell occupancy keeps 16, and floor and boundary IDs group 32 consecutive values instead of 128. Key order, persisted IDs and the 50-step undo limit are unchanged.

The following runs measure retained history after 50 edits and a full undo and redo on each of eight dense 128² maps. They exclude the current maps and fixed project overhead:

| Workload | Original H1 | Map tabs |
|---|---:|---:|
| Opening, 64 north sides per row | 108.3 MiB | 94.7 MiB |
| Full-width line across two bands | 349.7 MiB | 143.9 MiB |
| Perimeter | 364.8 MiB | 159.3 MiB |
| U / L | 234.0 / 215.2 MiB | 163.1 / 166.2 MiB |
| Erase a column of 96, row-major IDs | 243.8 MiB | 125.2 MiB |
| Erase alternate rows, column-major IDs | 539.7 MiB | 234.7 MiB |

A row-major map puts the IDs of a vertical stroke far apart. Smaller ID groups keep an erase from copying 128 records just to drop one. The tradeoff is a larger bucket index on every revision. Dense saved-map indices grow from 72,096 to 204,384 bytes per map. The sparse fixture's current heap grows from 2,256 to 2,971 KiB. A dense 64-wall column log grows from 4,184 to 10,525 KiB.

Three alternating release comparisons on the development host used `history_cost 128`, `history_cost 128 dense` and `compile_cost 128`. Median dense fill time for 50 transactions rose from 1.22 to 3.40 ms. Median p95 eviction rose from 81 to 187 µs. Compile medians were 38.76 and 38.68 ms. These kernel timings do not measure editor frame time.

A finish bucket groups eight consecutive values of the smaller floor ID because several pairs can share one endpoint. Cloning a map packs its index in key order and shares the buckets. [Erasing alternate rows after painting every connection](reviews/evidence/2026-12-24-i326-shared-finishes/README.md#undo-history) retained 233.88 MiB across eight maps and 234.68 MiB after reopening. The test covers both ID orders and keeps all 50 revisions.

This is not an enforced maximum. One broad zigzag workload still retained 43.1 MiB **per map**. Six such histories could exceed the budget. Never drop undo steps to hide a cost. Recheck when new tools touch more of a map.

## Original H1 results · 2026-12-11

Release build on the development host, an Intel Core i7-1185G7 (8 threads, `powersave` governor), 2026-12-11. Before is master at `56c1a40`, with whole-map snapshots, measured with the current `history_cost` built against that commit's kernel, because the example there lacked the in-map workloads; after is H1 (#43) with 16-row bands. Five runs alternated before and after for the sparse fixture, the dense fixture and `compile_cost 128`, at load 2.0–2.3. Each cell gives the median and the range. Heap sizes were identical in every run.

| Measure at 128² | Sparse, before | Sparse, after | Dense, before | Dense, after |
|---|---|---|---|---|
| Fill, 50 transactions | 25.9 ms (22.6–28.3) | 1.07 ms (0.94–1.12) | 94.7 ms (92.0–98.4) | 1.13 ms (1.12–1.49) |
| Evict, 50 transactions | 25.9 ms (21.7–29.4) | 2.05 ms (1.94–2.21) | 80.2 ms (75.7–84.8) | 2.48 ms (2.27–2.93) |
| Eviction p95 | 692 µs (535–973) | 57 µs (45–72) | 2,523 µs (2,203–2,944) | 91 µs (77–102) |
| 50 undos / 50 redos | 5.4 / 3.1 µs | 4.5 / 2.2 µs | 5.4 / 3.0 µs | 5.0 / 3.4 µs |
| 10 branch cycles | 8.2 ms (7.0–11.1) | 0.90 ms (0.86–1.24) | 28.0 ms (23.5–30.7) | 1.02 ms (0.96–1.24) |
| Same 100 transactions, no history | 32.4 ms (28.8–56.4) | 3.78 ms (3.64–3.79) | 170.3 ms (151.8–410.7) | 4.20 ms (4.00–5.91) |
| Map heap, before / after edits | 1,497 / 1,511 KiB | 2,256 / 2,276 KiB | 5,272 / 5,287 KiB | 5,476 / 5,496 KiB |
| Log after fill / evict / branching (outside the map) | 75,157 / 75,535 / 45,325 KiB | 3,293 / 3,389 / 2,061 KiB | 268,327 / 268,674 / 161,185 KiB | 3,692 / 3,787 / 2,300 KiB |
| Log, 64-wall row inside | 74,874 KiB | 5,242 KiB | 268,034 KiB | 13,840 KiB |
| Log, 64-wall column inside | 74,874 KiB | 3,273 KiB | 268,034 KiB | 4,184 KiB |
| Log, full-width row | 74,874 KiB | 7,342 KiB | 268,034 KiB | 24,140 KiB |
| Log, full width across a band line | 74,874 KiB | 7,342 KiB | 268,034 KiB | 44,740 KiB |
| RSS growth after fill / evict | 74,160 / 77,600 KiB | 68 / 3,412 KiB | 263,636 / 274,828 KiB | 68 / 4,076 KiB |

`compile_cost 128`, the median of each process's 11 compiles, gave 41.4 ms (40.8–48.4) before and 41.1 ms (39.2–42.5) after.

In the editor, `bdrpg-editor --bench paint|walls` first replays 50 of its strokes on a second copy of the map and prints the heap that copy gained: the log plus the map buckets the last strokes copied. On the dense 128² project that is 4.1 MiB for 57-cell floor strokes and 2.6 MiB for 56-side wall strokes.

### Band height

Cells and edges order by x first, so a bucket can only hold part of one column, and a stroke along a row touches one bucket per column. A shorter band copies fewer entries per touched bucket, but every revision copies a longer bucket index. Three runs per height at load 3.0–3.2 gave these retained logs on the dense map, all deterministic:

| Rows per band | Map heap, sparse / dense | Outside | 64-wall row | 64-wall column | Full-width row | Across a band line | Fill, 50 transactions |
|---|---|---|---|---|---|---|---|
| 8 | 2,698 / 6,015 KiB | 6,732 KiB | 12,825 KiB | 7,268 KiB | 19,175 KiB | 31,875 KiB | 2.09 ms |
| **16** | 2,256 / 5,476 KiB | 3,787 KiB | 13,840 KiB | 4,184 KiB | 24,140 KiB | 44,740 KiB | 1.22 ms |
| 32 | 1,711 / 5,200 KiB | 2,575 KiB | 22,497 KiB | 2,952 KiB | 42,672 KiB | 83,022 KiB | 0.80 ms |
| 64 | 1,493 / 5,322 KiB | 1,779 KiB | 44,025 KiB | 2,853 KiB | 86,525 KiB | 171,525 KiB | 0.54 ms |

Sixteen rows give the smallest sum for in-map row and column strokes on the dense map. Eight rows save 1 MiB on the row stroke and lower the full-width and band-line cases (19.2 and 31.1 MiB against 23.6 and 43.7 MiB), but cost 3 MiB more on the column stroke and the outside workload, and more map heap. `compile_cost 128` was flat across heights (39.5–41.5 ms).

### Reading the original results

- **Memory.** A revision keeps the buckets its transaction touched plus its own bucket index, and never more than one copy of the map. On a filled 128² map, 50 strokes of 64 walls inside the map keep 3.2–5.1 MiB with sparse walls and 4.1–13.5 MiB with dense walls, and full-width strokes keep 7.2 and 23.6 MiB, against 73.1 and 261.8 MiB with whole snapshots. Logs share nothing across maps, so four sparse maps edited with 64-wall rows keep 20.5 MiB, down from 295 MiB.
- **Cost of the buckets.** The sparse map takes 51 % more heap than before (2,256 against 1,497 KiB) and the dense one 4 % more, because each short bucket carries its own tree and `Arc` header.
- **Time.** A transaction no longer copies the whole map or compares it with its predecessor, so it takes about 21–23 µs instead of 0.5–1.9 ms. Undo and redo still swap maps in about 0.1 µs. Compiling dominates every edit, and its cost did not change.
- **Worst case.** A transaction that touches every bucket copies the whole map, as every revision did before. The worst stroke measured, full width across a band line on the dense map, keeps 43.7 MiB per 50 revisions. Nothing caps this, because undo is never shortened, so about six dense maps edited only with such strokes would pass the budget.

The owner set a 256 MiB budget for history on 2026-12-07 and on 2026-12-11 chose shared storage over fewer undo steps.
