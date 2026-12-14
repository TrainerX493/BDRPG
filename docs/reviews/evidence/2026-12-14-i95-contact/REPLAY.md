# Replay the first-contact proposal

Verified on x86-64 Linux with Python 3.14.10, the repository’s offline Rust 1.100.1 cache, and the [pinned Bend 2.0.40 installation](../../../FORMAL-VERIFICATION.md#checker-verdict). Run from the repository root in Bash. No proofs, native editor, network or privileged installation required. Each heavy command runs alone in the existing 6 GiB, no-swap scope.

## Bounded model checks

```bash
set -euo pipefail
kit="$PWD/docs/reviews/evidence/2026-12-14-i95-contact"
export BEND_HOME="$HOME/.cache/bdrpg/bend-home" BEND_NO_TELEMETRY=1
run() { systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
(
  cd "$kit/unsigned"
  echo 'f01e7e2220ac8d3710d14bf34af44730086f37f4ca7a805229887ed61f7363e2  UNSIGNED.sha256' | sha256sum -c -
  (sha256sum contact_law.bend contact_spec.bend contact.bend README.md
   cd "$BEND_HOME"; sha256sum bend2/base.bend bend2/bendtt.lean bin/bend) | cmp - UNSIGNED.sha256
  (cd "$BEND_HOME"
   echo '2ec354c0cdb2fde2d397999aa3753d80777737e3f917b4bc4d788698db0789c9  bend2/effs/write.js' | sha256sum -c -)
)
run python3 -IB "$kit/tests/compare.py" | cmp - "$kit/tests/compare.txt"
for name in contract parity variants; do
  run python3 -IB "$kit/tests/$name.py" "$kit/unsigned" | cmp - "$kit/tests/$name.txt"
done
```

See [the front-end transcript](unsigned/REPLAY.txt) for the open declaration and 15 additional hand-checked examples. The IO tests depend on the host, front end, JavaScript evaluator and printing. None is a BendTT verdict.

- [compare.py](tests/compare.py) independently splits each leg at all rational face coincidences, then looks for a point in both the solid and open body between adjacent cuts. It checks a second rational interval algorithm, every waypoint, reversal of the clearance bit, and translated/rescaled scenes. The [ten rational controls](tests/compare.txt) include the specific binary64 rounding seen at 44/66. The 192 original scenes use seed 95; 48 have no legs. The rest include 504 legs, 22 stationary. There are 602 boxes, 297 flat.
- [parity.py](tests/parity.py) encodes those 192 queries, 168 destination poses and 62 additional observations. The latter include the #99 approach and return, wall/slab ties in both list orders, #34 uphill and downhill, and the rise and crossing window from #84. The centre strip of the overhead tread covers the entire transverse body and the window ends at x=4250, the last face graze. This is a geometry projection, not a replay of map compilation. For Bend compare the **complete** answer, not text such as “blocked”. Translate per axis, scale X/Z together and Y separately, keep duplicate tags, and encode distance in units of the changing axis. The pinned parser accepts decimal natural literals through 2³²−1 only. Require that for every emitted literal, with fewer than 2³⁶ ranks and legs. Sums, increments and doubled centres then have ample room below the separate 2⁴⁸ JavaScript immediate bound in this small evaluator lane. Never treat a host limit as a theorem hypothesis. The timed run included 36 batches of up to 12 queries and driver startup. Peak RSS is Linux `RUSAGE_CHILDREN`, not the combined footprint.
- [variants.py](tests/variants.py) runs the original rows first. For each bad definition it edits only a temporary copy of the candidate and requires the **specific** divergent pair of answers. Example: a body of half-width 1 moves from x=0 to 3 toward a wall beginning at x=3. The exact entry is distance 2; rounding odd lower faces up to the next even coordinate changes this to endpoint-only contact and incorrectly returns Clear. A second source behind a skipped wall exposes the wrong rank and distance, not just a changed Boolean. The output is `leg:distance:rank:tag`, or `.` for Clear.

The [contract self-check](CHECK.md) includes a changing helper under a frozen declaration, attempted repinning, and the exact wrong winner that the ordinary comparison rejects. These are controls on an unsigned proposal, not failed proof terms. Check the manifest identity externally before relying on this checkout. The [independent rational oracle](independent/adversary.py) reuses the output driver, not the candidate geometry or scale conversion.

```bash
run python3 -IB "$kit/independent/adversary.py" "$kit" | cmp - "$kit/independent/adversary.txt"

# Historical R1 parser observation, not a pass requirement on the new encoder.
# Use the exact pre-fix harness in an empty directory, preserving the corrected one.
old=$(mktemp -d)
rev=eb675eb88fec9df332d69538ea72cf2c1eb9cc5a
sub=docs/reviews/evidence/2026-12-14-i95-contact
git archive "$rev" "$sub/tests" "$sub/unsigned" | tar -x -C "$old"
run python3 -IB "$kit/independent/literals.py" "$old/$sub" | cmp - "$kit/independent/literals.txt"
```

The two independent scripts omit one trailing blank line from the review copies. Their outputs are unmodified. The historical literal observation intentionally records three parse failures; the current encoder instead rejects those inputs before emission and executes the neighboring valid ones. No front-end error counts as a counterexample.

## Real kernel checks

Follow the [#94 replay](../2026-12-14-i94-deep-law-assessment/README.md#replay) for the pre-fix, post-fix and current stair traces and the 504-map contact comparison. It pins the same Rust sources used below. Check `git diff 66f379f HEAD -- src Cargo.toml Cargo.lock` before attributing these results to a newer revision.

```bash
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2
unset CARGO_TARGET_DIR
rev=66f379f6cf5a18bea5c85a75b9cf9055b4daf4fe
d=$(mktemp -d "$HOME/.cache/bdrpg/probe-contact.XXXXXXXX")
git archive "$rev" Cargo.toml Cargo.lock rust-toolchain.toml src \
  crates/editor-model/Cargo.toml crates/editor-model/src | tar -x -C "$d"
mkdir "$d/examples"
for name in observations first; do
  cp "$kit/kernel/$name.rs" "$d/examples/"
  (
    cd "$d"
    run cargo clippy -p bdrpg --locked --offline --example "$name" -- -D warnings
    run cargo build -p bdrpg --locked --offline --example "$name"
    status=0
    run "target/debug/examples/$name" > result.txt || status=$?
    test "$status" = 3
    cmp result.txt "$kit/kernel/$name.txt"
  )
done
```

Both examples **intentionally exit 3** on the pinned source. Compare the bytes too: exit 3 is not evidence of a specific failure. Assertion failure means a different result and must be investigated.

[observations.rs](kernel/observations.rs) measures the actual permission gate per attempt, deny then grant. It compares the callback’s source, destination and travel and the actor after each result. At 44/66 the arrived actor supplies the reverse attempt even though launch there fails. [first.rs](kernel/first.rs) compares exact wall/slab face positions before expansion by the same half-width, then reads physical and actor results. It varies thickness by 1 mm, uses 6/66/132/65532 subdivisions, neighboring slab edges where valid, X/Z, and translated locations including both grid extremes. Comparing the exact face difference avoids calculating binary64 time as the reference.

In separate disposable **example copies** the following changes each failed a check. Restore the example before the next. These are controls on the evidence, not mutations to game code:

| Change | Expected failure |
|---|---|
| In `directions`, skip a row whose origin cannot launch | Missing downward row despite valid compiled link |
| Use the separate B launch for all reverse attempts | Missing return at 44/66 |
| Increment the callback count only on a grant | Denial lost on a physically clear attempt |
| In `first`, swap the preferred obstruction at exact equality | Changed raw results and disagreement count |
| In `first`, report the forward cause for both directions | Wall expected on the reverse sweep past the earlier slab |
