# Undo history benchmark

The native editor retains at most 50 committed map snapshots. Use one fresh process per sample to measure the cost of filling the history and continuing to edit after eviction starts.

```sh
cargo build --release --locked --offline --example history_cost
for size in 32 128; do
    for run in 1 2 3 4 5 6 7; do
        ./target/release/examples/history_cost "$size"
    done
done
```

Each fixture starts with a filled square and north walls on every eighth row. The command list is prepared before sampling. Twenty rounds use five undo transactions each to paint eight floors beside the square, draw eight walls, change two of those walls into doors, erase two floors and move the start. The first 50 transactions fill history. The second 50 also evict the oldest revisions. The program reports the total time for each group and nearest-rank p95 for individual transactions during eviction. It times all 50 undos and redos as groups. Outside the timed sections, it checks the retained layouts and verifies that a new edit after undo discards the previous branch.

The two memory columns give Linux process resident-set growth relative to the same initialized fixture immediately before the first edit. Each is a point-in-time difference from `VmRSS` in `/proc/self/status`. The values include allocator retention and other resident process memory. They do not quantify peak or exact snapshot allocations. Platforms without these measurements print `unavailable`. Measurements cover authoring and history calls only. Window input, compilation, rendering, disk access and inactive map documents have separate costs.
