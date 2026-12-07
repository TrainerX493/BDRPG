# AR1 differential probes · 2026-12-06

These four programs show that the collision refactor (`4578f0c` → `a5fe3ae`) leaves compile and traversal output byte-identical. They are evidence, not part of the build. Issue #9's equivalence test should start from them.

| File | Author | Seeds | What it generates | Expected sha256 of stdout |
|---|---|---|---|---|
| `lead.rs` | lead | 3000 | Random grids, levels, exterior walls, boundaries, surfaces, transitions; prints `compile()` | `9edb052847e284b44728bbbc20fd14f4b73d7de1bb1dc69105842dc178b6578f` |
| `ar1.rs` | AR1 reviewer | 4000 | Stacked levels, long stairs, random `Dimensions`, up to 25 surfaces; `try_follow` over BFS paths with permits denied and allowed, plus `MissingLink` | `24a08663aba57bc7b6a659bc92be98b6da4004814fd25a6e4b94554250038cb7` |
| `budget.rs` | AR1 reviewer | 300 | 4–11 flights of up to about 1000 risers; reached `StairBudgetExceeded` until #9 removed the budget | `606b587bab600737f7a620eb6cfeb4f57cc9b54417dc8ccf7e65f9e0b471982f` |
| `tie.rs` | AR1b reinspector | 2000 | Closely stacked levels, random `Dimensions` and subdivisions, up to 40 overlapping custom surfaces; `try_follow` on every link from up to 16 start nodes | `d95ac7e6c263b52593537e21aa24a6672a8c75ed3c5cb9e7b33e60429df92f17` |

The hashes hold for both `4578f0c` and `a5fe3ae`. They change if any `Debug` output of the compiled map changes, including for unrelated reasons, so compare two builds of the same probe rather than relying on the hash at a later commit.

## Running

Each probe uses only the `bdrpg` crate and the standard library. Build each revision from its own copy with its own target directory (a shared one reuses stale binaries):

```sh
for rev in 4578f0c a5fe3ae; do
  mkdir -p /tmp/p/$rev && git archive $rev | tar -x -C /tmp/p/$rev
  mkdir -p /tmp/p/$rev/examples && cp docs/reviews/evidence/2026-12-06-AR1-probes/*.rs /tmp/p/$rev/examples/
  (cd /tmp/p/$rev && cargo run --release --offline --example lead -- 3000 > out.lead.txt)
done
cmp /tmp/p/4578f0c/out.lead.txt /tmp/p/a5fe3ae/out.lead.txt
```

Use `ar1 -- 4000`, `budget -- 300` and `tie -- 2000` for the others. Each prints a tally to stderr.

Sensitivity: reversing the solid scan changes output in 298/3000, 1801/4000 and 1911/2000 seeds (lead, ar1, tie). Reversing only the occupancy scan changes 61, 1395 and 1847. See the [AR1b report](https://github.com/TrainerX493/BDRPG/pull/19#issuecomment-7465615742) §2.
