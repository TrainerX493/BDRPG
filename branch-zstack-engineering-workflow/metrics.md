### Undo history cost unchanged (docs-only change)

Measured on Intel Core i7-1185G7, Linux, Rust 1.100.1 release build; base master 4ec1c29 in a detached worktree; head the uncommitted zstack/engineering-workflow working tree on 4ec1c29 (no Rust or Cargo file differs); sides run one after the other.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Fill 50 transactions (32x32) | 1,665 us | 1,667 us | +0.1% | within noise | 5 / 5 | 1,643–2,114 → 1,574–1,736 |
| Evict 50 transactions (32x32) | 1,496 us | 1,485 us | -0.7% | within noise | 5 / 5 | 1,414–2,813 → 1,456–1,509 |
| RSS growth after eviction (32x32) | 5,808 KiB | 5,808 KiB | +0.0% | within noise | 5 / 5 | 5,808–5,828 → 5,808–5,816 |

How each number was measured:

- Fill 50 transactions (32x32): `cargo build --release --locked --offline --example history_cost; then 6 x ./target/release/examples/history_cost 32 per side, first run discarded`
- Evict 50 transactions (32x32): `cargo build --release --locked --offline --example history_cost; then 6 x ./target/release/examples/history_cost 32 per side, first run discarded`
- RSS growth after eviction (32x32): `cargo build --release --locked --offline --example history_cost; then 6 x ./target/release/examples/history_cost 32 per side, first run discarded`

Republish test 2026-12-06: this line exists only in the second publish.
