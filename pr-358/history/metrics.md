### Retained undo history across eight maps

Measured on Intel Core i7-1185G7, Linux, Rust 1.100.1 release, e6a65a16 and 9d83b351.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Erase alternate rows | 317 MiB | 234 MiB | -26.1% | better | 3 / 3 | 317–317 → 234–234 |
| Erase after reopening | 317 MiB | 235 MiB | -25.9% | better | 3 / 3 | 317–317 → 235–235 |
| Repaint column 63 | 293 MiB | 133 MiB | -54.5% | better | 3 / 3 | 293–293 → 133–133 |

How each number was measured:

- Erase alternate rows: `PAINTED=1 target/release/budget`
- Erase after reopening: `PAINTED=1 target/release/reopened`
- Repaint column 63: `target/release/history`
