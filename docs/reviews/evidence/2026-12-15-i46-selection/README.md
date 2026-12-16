# T19 · Select, copy, paste, turn and mirror (#46)

The [capture index](captures.json) pairs each PNG’s SHA-256 with its native sidecar. The clean release builds are master `4ea4d8f`, the bottom-edge baseline `bfb5dbe`, the narrow-view baseline `fb45826` and the corrected editor `df1d4a3`. The PR links to the images and sidecars from a second build at the commit that adds this evidence. Compare the PNGs byte for byte and the sidecars field by field, except for the new commit ID.

## Reproduce the map states

Use an empty directory outside the checkout for `FX`. From the repository root, build the fixtures and replay the selection in a disposable copy of the desktop tests.

```sh
ev=docs/reviews/evidence/2026-12-15-i46-selection
fx=$(realpath "$FX")
cargo build --release --locked --offline --example demo_project --example dense_project
bin=${CARGO_TARGET_DIR:-target}/release/examples
"$bin/demo_project" "$fx/lantern-abbey"
"$bin/dense_project" "$fx/dense" 128
mkdir "$fx/saved" "$fx/replay"
cp -R "$fx/lantern-abbey" "$fx/saved/"
git archive HEAD | tar -xC "$fx/replay"
cat "$ev/replay.rs" >> "$fx/replay/desktop/src/workspace/tests/selection.rs"
(cd "$fx/replay/desktop" && ABBEY_REPLAY="$fx" cargo test --locked --offline replay_abbey_selection)
python3 "$ev/summarize.py" "$fx/lantern-abbey/project.json" "$fx/saved/lantern-abbey/project.json"
```

[The replay](replay.rs) sends the workspace a drag from (1, 1) to (4, 5), copies the selection, pastes at (24.5, 15.25), turns with a right-click and mirrors with H before placing. It checks the turn, mirror, undo, redo and reopened map. The [saved project](interaction-summary.txt) gains 15 floors (IDs 291–305) and one door. The original remote run’s [driver](drive.py) and [log](brp-log.json) remain as historical evidence.

## Capture

Use a separate target directory per revision to keep Cargo from reusing another checkout’s build metadata. Build each revision in a clean checkout with `cd desktop && cargo build --release --locked --offline`. Run [cap.sh](cap.sh) on a private headless Sway display with absolute paths to each executable, the fixtures and a fresh output directory. Use the same output directory for the four calls.

```sh
"$ev/cap.sh" "$MASTER" "$fx" "$OUT" master
"$ev/cap.sh" "$BOTTOM" "$fx" "$OUT" bottom
"$ev/cap.sh" "$CLASH" "$fx" "$OUT" clash
"$ev/cap.sh" "$AFTER" "$fx" "$OUT" after
```

From the same clean checkout that built `$AFTER`, check the 17 candidate sidecars.

```sh
jq -se --arg rev "$(git rev-parse HEAD)" \
    'length == 17 and all(.[]; .commit == $rev and .dirty == false)' \
    "$OUT"/after/*.json "$OUT"/label-fix/after-*.json "$OUT"/interaction/*.json
```

The six comparisons reuse the matching master view at each scale and theme. The nine interaction frames use `--capture` with staged selections and previews over the fixture and replay snapshots. Capture freezes input and opens each map afresh, so transient messages and live history are absent. Physical mouse, touchpad and monitor scaling remain owner checks.

## Paste timing

Run the release editor three times on the same private display, one run at a time.

```sh
"$AFTER" "$fx/dense" --size 1366x768 --scale 1 --view 64,64,4 --bench paste
```

On Intel Iris Xe (Mesa 26.3.1, Vulkan, 6 GiB limit, no swap), each run completed 40 placements of 4,096 cells. The median p95 was 59.59 ms from commit to view and 2.89 ms while moving the preview. Median copy time was 0.85 ms. After 50 pastes the map and undo log added 184.1 MiB. The [sample file](samples.json) keeps the earlier llvmpipe results separate.
