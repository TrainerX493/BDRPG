# Outliner Find: independent replacement replay

With Rust pinned by the repository and its offline dependencies available, run from
the repository root. Both Git commits must be local. Use a new scratch directory
outside the checkout; the command below creates one.

```bash
proof=docs/reviews/evidence/2026-12-15-outliner-id-search/r2e/reviewer
(cd "$proof" && sha256sum -c SHA256SUMS)
scratch=$(mktemp -d)
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- \
  bash "$proof/replay.sh" "$scratch/run" > "$scratch/results.txt"
diff -u "$proof/trace.txt" "$scratch/results.txt"
```

The script tests disposable source archives with a synthetic five-tile map.
Select #2, search for `2`, double-click the word and type `12`. Vary whether
the first digit arrives on the second press or release and whether an idle
egui update intervenes. Each trace shows the query after release, then the
final query and matching Tile Space IDs.

A passing run **requires** the old defect on `04afbf58`: second press plus
idle yields `12 → 122` and finds #122. On `63e97078` all eight cases must
yield `1 → 12` and find only #12, with #2 still selected. The trace covers
deterministic egui input at 1× and 1.5×, not physical timing or frequency.
