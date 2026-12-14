### Clearance at crossing stairs

Measured on Intel Core i7-1185G7, x86-64 Linux, Rust 1.100.1, debug tests.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| False blocks at exactly 1800 mm | 12.0 of 80 | 0.00 of 80 | -100.0% | better | 1 / 1 | 12.0–12.0 → 0.00–0.00 |

How each number was measured:

- False blocks at exactly 1800 mm: `cargo test --quiet -p bdrpg --test crossing_verdicts --locked --offline -- --nocapture`
