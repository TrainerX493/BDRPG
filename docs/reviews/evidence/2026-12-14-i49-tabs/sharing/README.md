# S9 · Undo history regressions

Four-row edge buckets and 32-ID buckets keep the tested eight-map cases below **268,435,456 B** without losing any of the 50 steps per map. These are retained history bytes after 50 undos and 50 redos on each 128×128 map, not RSS. See [all cases](history.csv).

| Eight edited maps | Baseline (B) | Accepted (B) |
|---|---:|---:|
| Size 2 Line across two bands | 366,684,672 | 150,902,272 |
| Size 2 Freehand U | 245,391,872 | 171,062,272 |
| Size 3 Freehand L | 225,615,872 | 174,287,872 |
| Erase 96 cells per column | 255,668,288 | 131,243,648 |
| Erase alternate rows, column-major IDs | 565,900,160 | 246,122,240 |

**Not a cap.** A zigzag touching 1,128 sides retained 45,238,784 B on one map. Six independent logs like that project to 271,432,704 B. Only one was measured.

**Costs.** On eight dense maps the idle Session fell from 49,649,970 to 47,857,010 B, but each saved map’s index grew from 72,096 to 204,384 B. With north walls only every eighth row, eight unedited maps in Project grew from 18,486,732 to 24,343,756 B and the clone index from 63,936 to 108,192 B per map. Repainting two full rows with row-major IDs also increased history from 123,359,360 to 170,790,592 B.

## Replay

Use a clean checkout at `4113d55d22b678cce79e9b80cc8481711ae172d4` and repeat at `c7562ba8a872f2a5ed68adae91e7d0a1c9cd180f` (or S9 with the same kernel). Only `src/chunked.rs` differs among the build inputs; its Git blob starts with `c4785e7` and `3fb0adf`, respectively. Use Linux x86-64, the pinned Rust 1.100.1 and cached dependencies. Set `kit` to this folder’s absolute path outside the checkout. From each repository root:

```bash
(cd "$kit" && sha256sum -c SHA256SUMS)
out=$(mktemp -d)
cap() { systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- bash "$@"; }
cap "$kit/run.sh" "$out/shapes"
export CARGO_TARGET_DIR="$out/shapes/target"
cap "$kit/extra.sh" "$out/erase" 96 1
cap "$kit/own.sh" "$out/order"
# Accepted only: each isolated mutation must fail one sharing test.
cap "$kit/mutate.sh" "$out/mutants"
```

The probes reuse the counting allocator and fixture in `examples/history_cost.rs`. They pin current buckets, drop each map and subtract fixed overhead to isolate its history. Compare `log_drop_B` (Session edge samples replayed through Project), `redo_log_B` (Erase) and `history_B` (ID order and sparse cases). For Erase, the current map shrinks; do not substitute live growth for retained history. The Erase probe separately checks Session against Project through switching and undo/redo.

## Rejected variants

Use a fresh **throwaway** baseline checkout for each. Apply the patches in order and make a temporary local commit of `src/chunked.rs` so `run.sh` sees a clean tree. The patches reproduce the original file bytes; the intermediate commits need not be available.

- **H1-F1:** `git apply "$kit/edge8.patch"` reproduces `e5c8256` (blob `c8a866d`). Run the shapes probe. Eight-row edge buckets raised U and L history to 306,979,072 and 283,407,872 B.
- **H1-F2:** Apply `edge8.patch`, then `git apply "$kit/edge4.patch"` for `26c5363` (blob `9942aa3`). Run shapes and Erase. Four-row edges fixed U and L, but 128-ID buckets left Erase at 284,759,616 B. That workload erases x = 10…59, z = 8…103, one column per stroke.

The shape controls come from H1-R1, the erase controls from H1-R1b and the accepted values and ID-order comparisons from H1-R1c. The R1c shape replay uses the same measured cases as R1 with a wider range check and no separate deletion test. Reviewer files are unchanged except for removing one final blank line from `own.sh` (original SHA-256 `7dd5ce1ee308497a30625a7d91dba890f386b16348d8ddf319d48c712675fdfa`).
