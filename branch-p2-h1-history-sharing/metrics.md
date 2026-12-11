### Undo history shares unchanged map data

Measured on Intel i7-1185G7, Linux, release build, load 4.2–5.0.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Undo log kept, sparse 128² | 73.8 MiB | 1.35 MiB | -98.2% | better | 15 / 15 | 73.8–73.8 → 1.35–1.35 |
| Undo log kept, dense 128² | 262 MiB | 1.74 MiB | -99.3% | better | 15 / 15 | 262–262 → 1.74–1.74 |
| 50 commits filling the log, dense 128² | 132 ms | 0.80 ms | -99.4% | better | 15 / 15 | 128–195 → 0.77–1.03 |
| Compile filled 128² map | 58.4 ms | 57.6 ms | -1.3% | within noise | 15 / 15 | 45.0–64.7 → 56.1–62.7 |

How each number was measured:

- Undo log kept, sparse 128²: `cargo run --release --example history_cost -- 128 [dense], master 287d6d1 vs branch interleaved, 15 runs`
- Undo log kept, dense 128²: `cargo run --release --example history_cost -- 128 [dense], master 287d6d1 vs branch interleaved, 15 runs (dense)`
- 50 commits filling the log, dense 128²: `cargo run --release --example history_cost -- 128 [dense], master 287d6d1 vs branch interleaved, 15 runs (dense)`
- Compile filled 128² map: `cargo run --release --example compile_cost -- 128 (per-process median of 11)`
