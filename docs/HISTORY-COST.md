# Undo history benchmark

Each native map document keeps its own undo log of at most 50 whole-map snapshots. [`examples/history_cost.rs`](../examples/history_cost.rs) measures what that log costs in time and memory for one map size per process.

```sh
cargo build --release --locked --offline --example history_cost
for run in $(seq 15); do
    for size in 32 64 128; do
        echo "load=$(cut -d' ' -f1 /proc/loadavg) $(./target/release/examples/history_cost "$size")"
    done
done
./target/release/examples/history_cost 128 dense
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

The first 50 transactions fill the log (`fill50_us`). The next 50 also evict the oldest snapshot (`evict50_us`, with nearest-rank p95 per transaction). The program then times 50 undos and 50 redos as groups, and checks that the 51st undo fails. The branching phase runs ten cycles: undo four, redo one, then commit a new transaction, which abandons the other three redo snapshots, and check that redo now fails (`branch10_us`). Finally the same 100 transactions run with no history (`plain100_us`): each clones the map into a candidate, applies the edits and drops the replaced map. This baseline runs after the history is dropped.

Outside the timed sections, a replay oracle checks the map after each phase. It applies the transactions that should be in effect to the fixture and compares floors, boundaries, transitions, stair runs, start, surfaces and anchors.

## Method

Snapshot size is measured. The example installs a counting global allocator that tracks live requested heap bytes, without allocator headers or fragmentation. `map_*_kib` is the allocation made by cloning the current map, which has the same tree shape as the original. `log_*_kib` is live heap minus the current map, minus the same quantity before the first edit: the bytes the undo log retains. These values do not vary between runs. The counting adds one relaxed atomic operation per allocation; six interleaved pairs with and without it at 128² differed by less than the run-to-run noise.

`*_rss_delta_kib` is the growth of `VmRSS` from `/proc/self/status` since just before the first edit. It includes allocator retention and other process memory, and prints `unavailable` off Linux. The load column is the one-minute average from `/proc/loadavg`, so it lags short runs. Measurements cover the kernel's editing and history calls only; window input, compilation, rendering and disk access are separate.

## Results

Release build on the development host, an Intel Core i7-1185G7 (8 threads, `powersave` governor), 2026-12-07. Fifteen interleaved processes per size at load 0.5–0.9. Each cell gives the median and the range.

| Measure | 32² | 64² | 128² |
|---|---|---|---|
| Fill, 50 transactions | 1.64 ms (1.49–3.16) | 6.52 ms (5.86–14.00) | 27.5 ms (23.1–47.4) |
| Evict, 50 transactions | 1.41 ms (1.26–2.40) | 5.45 ms (5.06–15.19) | 27.9 ms (22.8–44.7) |
| Eviction p95 | 39 µs (32–76) | 142 µs (129–796) | 915 µs (580–1,674) |
| 50 undos | 3.3 µs (2.9–5.0) | 4.9 µs (3.8–12.2) | 5.6 µs (5.0–10.9) |
| 50 redos | 2.2 µs (1.6–3.3) | 2.3 µs (1.8–9.2) | 3.0 µs (2.5–6.0) |
| 10 branch cycles | 0.59 ms (0.39–1.27) | 2.50 ms (1.91–4.57) | 9.05 ms (7.28–14.80) |
| Same 100 transactions, no history | 2.11 ms (1.95–4.72) | 7.13 ms (6.48–13.17) | 35.3 ms (29.0–53.6) |
| Mean per transaction, with / without history | 30 / 21 µs | 120 / 71 µs | 554 / 353 µs |
| Map heap, before / after | 92 / 107 KiB | 371 / 386 KiB | 1,497 / 1,511 KiB |
| Log after fill / evict / branching | 4,910 / 5,260 / 3,152 KiB | 18,874 / 19,210 / 11,521 KiB | 75,157 / 75,535 / 45,325 KiB |
| RSS growth after fill / evict | 5,024 / 5,500 KiB | 19,112 / 19,896 KiB | 75,844 / 77,856 KiB |

Heap sizes were identical in every run, and RSS varied by at most 64 KiB. A second batch of fifteen at load 4.0–4.3 the same morning gave timing medians within 30 % of these, the largest gap being eviction p95 at 128² (665 µs). Single runs reached three times the median in both batches, so compare medians.

Stored walls set the bytes per cell. A filled 128² map takes 1,497 KiB (94 B per cell) with the default fixture and 5,360 KiB (335 B per cell) with `dense`, so a full log of 50 snapshots retains 73.8 MiB or 262.4 MiB, measured after eviction. Clones keep the source's tree shape, so the same map built in a different order differs by a few percent.

## Recommendation

On 2026-12-07 the owner kept whole snapshots under a 256 MiB history budget, which may change as the product develops. History costs memory, not edit time.

- **Time.** At 128², a transaction takes about 0.55 ms with history and 0.35 ms without. Every transaction pays the 0.35 ms baseline, history or not. The likely main cause of history's extra 0.2 ms, not yet tested, is the whole-map comparison `candidate != *current` in `UndoLog::commit`, which the baseline skips. Each P2 edit then recompiles, and compiling a filled 128² map takes 36–44 ms of the 50-ms budget. Undo and redo swap maps in about 0.1 µs.
- **Memory.** A full log holds 50 copies of the map: 4.6 KiB per filled cell with the default fixture and 16.4 KiB with `dense`. Every open map document keeps its own log.

Switch when projected history exceeds the budget: each map open for editing contributes its measured heap size times 50, and the sum passes 256 MiB. That allows about 3.5 filled 128² maps with the default fixture, and slightly less than one with `dense`. Time is not the trigger. Scaling linearly, a whole transaction with history reaches 5 ms, 10 % of the 50-ms budget, only near 400² with the default fixture and near 210² with `dense`, where compiling is already far over it.

The alternative is structural sharing: store the map's collections in persistent ordered maps, such as `OrdMap` from `imbl` (the maintained fork of `im`), so consecutive snapshots share unchanged nodes. Undo stays a swap, transactions stay all-or-nothing, and the candidate clone becomes cheap as well. Command-inverse diffs would also shrink memory, but every edit would need an exact inverse, including the cascades of erasing a floor.
