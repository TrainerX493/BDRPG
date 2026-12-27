### Desktop test profile on 82046436

Measured on Omarchy Linux 7.3.10-6-omarchy, Intel i7-1185G7 (4 cores, 8 threads), 31 GiB RAM, Rust/Cargo 1.100.1, warm debug tests (3 rounds per side; preparation one observation per side).

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Full default + remote pair wall | 299 s | 208 s | -30.6% | better | 3 / 3 | 296–301 → 204–208 |
| Pair CPU time | 2,136 s | 1,489 s | -30.3% | better | 3 / 3 | 2,126–2,138 → 1,471–1,491 |
| Peak memory per pair | 214 MiB | 217 MiB | +1.1% | worse | 3 / 3 | 214–215 → 216–219 |
| Completion tail after last unrelated test | 16.5 s | 7.66 s | -53.5% | better | 3 / 3 | 16.2–17.7 → 7.28–9.91 |
| Prepare both test modes from empty target | 278 s | 313 s | +12.8% | worse | 1 / 1 | 278–278 → 313–313 |
| Prepare both test modes after an editor build | 125 s | 182 s | +45.9% | worse | 1 / 1 | 125–125 → 182–182 |

How each number was measured:

- Full default + remote pair wall: `cd desktop; cargo test --locked --offline --jobs 4; then --features remote (baseline); prototype adds the test profile in desktop/.cargo/config.toml`
- Pair CPU time: `same two commands, user+system CPU seconds from wait4 summed across both modes`
- Peak memory per pair: `same two commands, larger per-command scope peak including charged cache`
- Completion tail after last unrelated test: `same two commands, monotonic time from last non-selection test completion to final completion, summed for both modes`
- Prepare both test modes from empty target: `cd desktop; cargo test --locked --offline --jobs 4 --no-run; then --features remote --no-run, with empty private target`
- Prepare both test modes after an editor build: `cd desktop; cargo build --locked; then cargo test --locked --offline --jobs 4 --no-run; then --features remote --no-run, per side`
