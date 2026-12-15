# Outliner Find: independent input replay

Requires the pinned Rust toolchain, cached default desktop dependencies and the three Git objects below. Start in the repository root with Cargo on PATH. The runner extracts each pin to a fresh scratch directory and includes the probe only in that copy's existing inventory test module. It uses synthetic maps in egui's headless workspace. It does not launch the native editor.

```bash
set -euo pipefail
e="$PWD/docs/reviews/evidence/2026-12-15-outliner-id-search/r2d/reviewer"
(cd "$e" && sha256sum -c SHA256SUMS)
scratch=$(mktemp -d)
unset CARGO_TARGET_DIR
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- \
  bash "$e/replay.sh" "$scratch/replay" |
  sed -nE 's/^[.]+//; /^(compact |replace |[0-9a-f]{40}$)/p' >"$scratch/trace.txt"
diff -u "$e/trace.txt" "$scratch/trace.txt"
```

- `73e5bbe`: base, compact list only. No search field.
- `f3e7440`: pre-correction Find on graded floors.
- `04afbf5`: reviewed Find. For a later reinspection, substitute the new full SHA for this last pin in a disposable copy of the runner and compare the changed lines; a different trace is expected after a correction.

**Reading the trace.** A successful test run means the controls held and observations were recorded, not that all outcomes are correct. The replacement probe starts with `2`, then double-clicks five logical points from the field's left edge. It sends the first digit with the second press or its release, optionally inserting an empty update between those events. Each observation is `query:[matching tile IDs]`. Compare identical input with and without the empty update; the last row should be #12. The optional #122 makes a false match distinguishable from a miss.

At 1366×768, the compact probe drags the Project divider by a logical offset from its default position. It records panel heights before filtering, after filtering and after expansion. Lists show fully visible tile labels before filtering, after filtering, after a wheel scroll and after expansion. The pre-feature base has no filtering step. The test requires the selected #2, Floor tool, Inspect mode, revision and clean state to remain intact. Times are synthetic update boundaries, not observations of physical keyboard latency.
