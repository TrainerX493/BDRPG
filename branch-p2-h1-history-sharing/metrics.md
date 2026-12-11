### Undo history shares unchanged map data

Measured on Intel i7-1185G7, Linux, release build, load 2.0–2.3.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Undo log kept, 64-wall row strokes inside a dense 128² map | 262 MiB | 13.5 MiB | -94.8% | better | 5 / 5 | 262–262 → 13.5–13.5 |
| Undo log kept, 64-wall row strokes inside a sparse 128² map | 73.1 MiB | 5.12 MiB | -93.0% | better | 5 / 5 | 73.1–73.1 → 5.12–5.12 |
| Undo log kept, full-width strokes across a band line, dense 128² | 262 MiB | 43.7 MiB | -83.3% | better | 5 / 5 | 262–262 → 43.7–43.7 |
| 50 commits filling the log, dense 128² | 94.7 ms | 1.13 ms | -98.8% | better | 5 / 5 | 92.0–98.4 → 1.12–1.49 |
| Map heap, sparse 128² | 1,497 KiB | 2,256 KiB | +50.7% | worse | 5 / 5 | 1,497–1,497 → 2,256–2,256 |

How each number was measured:

- Undo log kept, 64-wall row strokes inside a dense 128² map: `cargo run --release --example history_cost -- 128 [dense] (master 56c1a40 vs branch bc96aca, 5 interleaved runs)`
- Undo log kept, 64-wall row strokes inside a sparse 128² map: `cargo run --release --example history_cost -- 128 [dense] (master 56c1a40 vs branch bc96aca, 5 interleaved runs)`
- Undo log kept, full-width strokes across a band line, dense 128²: `cargo run --release --example history_cost -- 128 [dense] (master 56c1a40 vs branch bc96aca, 5 interleaved runs)`
- 50 commits filling the log, dense 128²: `cargo run --release --example history_cost -- 128 [dense] (master 56c1a40 vs branch bc96aca, 5 interleaved runs)`
- Map heap, sparse 128²: `cargo run --release --example history_cost -- 128 [dense] (master 56c1a40 vs branch bc96aca, 5 interleaved runs)`
