# Automatic Step differential · 2026-12-07

`diff.rs` replays every map the four [AR1 probes](../2026-12-06-AR1-probes/) generate through two compilers: the base revision, built as `bdrpg_old`, and the #29 branch, built as `bdrpg`. It moves each map between them as cardinal v2 records and classifies every difference in the compiled output. It exits 1 if any difference falls outside these classes:

- **(a)** a new neighbor link between side-by-side floors whose heights differ by at least one level and at most the step allowance;
- **(b)** a generated exterior wall removed from an edge that has such a neighbor;
- **(c)** a traversal verdict or standing-volume obstruction that changed because the base reported a wall removed in (b);
- **(d)** a removed link, which must not occur.

Every other difference is unexplained and fails the run: a changed link, an added wall, a wall removed elsewhere, or any change to floors, dimensions, boundaries or stair flights.

## Running

```sh
docs/reviews/evidence/2026-12-07-automatic-step/run.sh 75b7d31 <branch SHA> [work dir]
```

`run.sh` extracts both revisions and renames the base package. It drops the base's `#[no_mangle]` attributes, because two copies of the workshop ABI cannot link into one binary. It then inserts a call to `check` before each probe compiles its map. It runs `lead 3000`, `ar1 4000`, `budget 300` and `tie 2000`, the seed counts used in AR1.

## Result

Base `75b7d31`, branch `242cbd0` (rerun at `38cb8dd` with identical counts):

| Probe | Maps | Changed | (a) links | (b) walls | (c) verdicts | (c) occupancy | (d) | Unexplained |
|---|---|---|---|---|---|---|---|---|
| lead | 3000 | 1349 | 4626 | 2232 | 41 | 0 | 0 | 0 |
| ar1 | 4000 | 1399 | 12272 | 5576 | 456 | 51 | 0 | 0 |
| budget | 300 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tie | 2000 | 759 | 18290 | 7048 | 588 | 126 | 0 | 0 |

`budget` sets a step allowance of 5–24 mm, less than one level, so no floors are within it.

Sensitivity: on the branch, one extra level of step reach gives 6474 unexplained differences in `lead` and 58743 in `tie`. Ignoring a wall between same-level neighbors gives 466 and 1220.
