# Exact clearance: two replays for #94 / #95

At `66f379f`, crossing stairs clear at equal headroom. **A body touching a custom slab at its destination can still arrive but cannot stand there or walk back.** These are public Rust API measurements on synthetic maps, not proof or editor tests. No production files changed.

## One horizontal graze (#88 / #89, tracked in [#99](https://github.com/TrainerX493/BDRPG/issues/99))

[The original probe](https://github.com/TrainerX493/BDRPG/blob/66f379f6cf5a18bea5c85a75b9cf9055b4daf4fe/docs/reviews/evidence/2026-12-14-i86-live/r1-probe/endpoint.rs) reported the same kernel discrepancy seen in reachability work. [arrival.rs](arrival.rs) needs no desktop code. Start at A = (−1,0,0), walk to B = (0,0,0). Both links exist. A level-1 slab spans [m,0]..[66,66] in subgrid units. Its height (250 mm) intersects the 1800 mm body; its transverse span covers the path. Only the leading edge matters.

With cell size C, width W and S subdivisions, the body's farthest edge in B is (C+W)/2. The slab starts at mC/S. The exact gap numerator **2mC − S(C+W)** uses denominator 2S. Translation cancels. The same extremum governs standing at B and either sweep: a negative gap blocks; zero only touches a face ([contact](https://github.com/TrainerX493/BDRPG/blob/66f379f6cf5a18bea5c85a75b9cf9055b4daf4fe/src/navigation/collision.rs#L206-L234)). The probe computes this before compiling each map, with small signed integers.

| m (C=2880, W=960, S=66) | Exact gap (mm) | Forward | Launch at B, both APIs | Reverse link | Permission calls / final node |
|---|---:|---|---|---|---|
| 43 | −480/11 | Block | Block | Block | 0 / A |
| 44 | 0 | Pass | **Block** | **Block** | 1 / B |
| 45 | +480/11 | Pass | Pass | Pass | 2 / A |

[Raw output](arrival.txt) shows these three rows and every disagreement. `roof` means exactly `Surface(Custom(SurfaceId(1)))`. `go` and `reverse` are physical verdicts; the actor attempts both in order, except `return=-` when forward fails. The probe checks the actor, the total permission calls, obstruction ID, occupancy, `try_preview_at(B)` and ordinary Start=B on a recompile.

Both runs gave **8/504 disagreements**, all among 56 exact grazes. Four admit arrival and deny standing. In the other four, shifting the path and slab by +2 cells makes both directions and standing wrongly block. Thus agreement alone, or refusing every move into a flagged node, is insufficient. With 6 instead of 66 subdivisions, 4/6 describes the same edge as 44/66 and passes. The matrix crosses four (C,W,S) choices with both axes, seven translations, three widths (nominal ±1 mm and nominal) and three edge offsets (nominal ±1 subdivision and nominal).

The arithmetic explains the original split: `Dungeon::compile` scales the edge as 44 × (2880/66). After subtracting 480, binary64 yields 1439.9999999999998 instead of 1440. The stationary test places B inside. The forward entry fraction rounds to 1 after subtracting −1440 and dividing by 2880. The sweep sees no interior. This is not evidence of a missing graph link, permission veto or separate preview bug.

## Vertical graze (#83 / #84)

[Retained fixtures and traces](https://github.com/TrainerX493/BDRPG/tree/66f379f6cf5a18bea5c85a75b9cf9055b4daf4fe/docs/reviews/evidence/2026-12-14-i83-crossing-stairs) replayed byte for byte. [crossing.py](crossing.py) computes expectations without reading the verdicts or trusting the trace's `matches` flag. It compares traversal, permission calls and final node.

The two flights have the same rise R (700 or 1700 mm) and n = ceil(R/250) risers. The lower foot first lifts at x=1000 and next at 1000 + floor(20500/(n−1)), beyond the crossing at x=1750..4250. The upper first tread spans z=−750 to −750 + floor(12500/(n−1)), covering the body's z=750..1250. Those stride budgets are the centre distances (22000, 14000) less a 1000 mm half-cell and two 250 mm margins. Both first heights add R/n to bases 1800 mm apart. Reversing either run preserves the gap.

| Revision | Wrong at 1799 / 1800 / 1801 mm (80 each) |
|---|---|
| `c66d7e7` before | 0 / 12 / 0 |
| `80fafbe` correction (same kernel as merge `183b8a0`) | 0 / 0 / 0 |
| `66f379f` | 0 / 0 / 0 |

Every old error reported a tread of transition 2 instead of allowing passage. #84 scaled the lift and the tread's lower face before division. The retained 168 rational cases and 12 floor/tie controls also passed on `66f379f`, including gaps either side of equality by 1/1,047,552 mm. A blanket tolerance could hide real intersections.

**Boundary.** Always-clear fails at m=43 and 1801 mm; always-block fails at m=45 and 1799 mm. An arrival-only implication misses false refusals. Exact decisions in both directions matter here because these are the same physical paths, not because every directed link should be reversible. Neither study establishes general support, obstruction ordering, index equivalence, permission semantics beyond granting access, nor Rust/model correspondence. Both trust the fixture adapter and the stated flight layout.

## Replay

From the repository root, set `kit` to this directory's absolute path. Bash, pinned Rust 1.100.1, Python 3 and cached dependencies on x86-64 Linux. Use one debug build at a time in isolated archives. The historical launch and current runs have identical `src/` trees, also shared by #88 merge `ff718d0`. The pre-fix stair trace and both horizontal probes intentionally give exit **3** (disagreement). Unexpected exits or mismatching traces fail the recipe. The stair oracle ignores the recorded truth flag and checks that cases are complete, distinct and internally coherent.

```bash
set -euo pipefail
: "${kit:?set kit to the absolute path of this evidence directory}"
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true
unset CARGO_TARGET_DIR
run() { systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
mkdir -p "$HOME/.cache/bdrpg"
scratch=$(mktemp -d "$HOME/.cache/bdrpg/probe-clearance.XXXXXXXX")
before=c66d7e71f19a80fd151ac28a070a5700e202758f
after=80fafbec08e880b4f72f9715ee6da8ad763b8e5b
launch=d303dbd88cb03a09fb2f5e8fddd8814c27bcfb86
current=66f379f6cf5a18bea5c85a75b9cf9055b4daf4fe
steps=docs/reviews/evidence/2026-12-14-i83-crossing-stairs
git archive "$current" "$steps" | tar -x -C "$scratch"
for rev in "$before" "$after" "$launch" "$current"; do
  d="$scratch/$rev"
  mkdir -p "$d/examples" "$d/tests"
  git archive "$rev" Cargo.toml Cargo.lock rust-toolchain.toml src \
    crates/editor-model/Cargo.toml crates/editor-model/src | tar -x -C "$d"
  (
    cd "$d"
    if [[ "$rev" != "$launch" ]]; then
      cp "$scratch/$steps/"{crossing_verdicts,r1_crossings}.rs tests/
      run cargo test --quiet -p bdrpg --locked --offline --test crossing_verdicts \
        -- --nocapture --test-threads=1 > run.log
      sed -nE '/^(base,rise,|-?[0-9]+,)/p' run.log > rows.csv
      trace=after; want=0
      if [[ "$rev" == "$before" ]]; then trace=before; want=3; fi
      status=0
      python3 -I "$kit/crossing.py" rows.csv || status=$?
      test "$status" = "$want"
      cmp rows.csv "$scratch/$steps/$trace.csv"
    fi
    if [[ "$rev" == "$current" ]]; then
      run cargo test -p bdrpg --locked --offline --test r1_crossings -- --nocapture --test-threads=1
    fi
    if [[ "$rev" == "$launch" || "$rev" == "$current" ]]; then
      cp "$kit/arrival.rs" examples/
      run cargo build -p bdrpg --locked --offline --example arrival
      status=0
      run target/debug/examples/arrival > arrival.txt || status=$?
      test "$status" = 3
      cmp arrival.txt "$kit/arrival.txt"
    fi
  )
done
```

## Sensitivity checks

These changes belong in **separate disposable probe copies**, never in production. Restore the original before the next. For the stair checker use the retained post-fix CSV, which normally returns 0. For the horizontal probe use the snapshot archive, rebuild the example and compare both its exit and bytes against the captured output. Merely exiting unsuccessfully is not a detection.

- Flip the first row’s final truth flag only. The checker must still give zero disagreements. Substitute the coherent but physically wrong triple `StairTread(2),0,1` for `Stair,1,2` there instead: one disagreement at 1799 mm, exit 3. Dropping a row, duplicating one or corrupting the call count is invalid input (exit 1), not a geometry discrepancy.
- Replace `gap >= 0` with `gap > 0`, `false`, or `true` in turn. Strictly rejecting contact gives 52/504 disagreements. Always blocked gives 276/504. Always clear gives 232/504. Each changes the raw output, even though all still return 3. These changes challenge the oracle, not the Rust implementation.
