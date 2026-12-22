# #314: Preview starts with the lower camera

Before is `master 94bec43`, after is `077c3a1` on `i314-lower-camera-default` (the same editor code as `2aa7479`; it adds tests). Both are release builds (`cargo build --release --locked`) from clean checkouts, and each binary carries its own commit stamp with `dirty: false`. They are hashed in `binaries.sha256` with the two fixture maps.

**Fixtures:** `cargo run --release --example demo_project -- abbey` (Lantern Abbey) and `cargo run --release --example bridge_project -- culvert` (Culvert Crossing).

**Display:** private headless Sway, 1366×768, pixman, no Xwayland, dark theme, software Vulkan (`host.txt`). `compact` uses an output at scale 1.5; the rest use scale 1. `seat.py` sends real compositor pointer and key events. Each run starts with an empty home folder, so nothing is saved from an earlier run.

**Run it:** `bash run.sh BIN_DIR ABBEY CULVERT OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR` (it stops if a binary doesn't carry its commit), then `python3 compare.py OUT` (needs Pillow). `points.json` holds the click positions. `screenshots.sha256` hashes the frames of the run recorded here.

| Case | What it does | Result (`comparison.txt`) |
|---|---|---|
| `menu`, `compact` | Play, open the Preview menu, click **Lower camera**, Stop, Play, click it again | A fresh editor starts low with the box checked. Unchecked, the whole window matches the old default byte for byte; the new default matches the old build with the box checked. The choice survives Stop and Play. |
| `abbey`, `culvert` | Play, then 7 and 13 keys: steps, turns, ramps | After every key, both builds show the same window outside the 3D picture: Tile Space, facing, revision and the gold marker. Only the picture differs. |
| `open` | Play here in a fresh editor, uncheck the box, open a second project with Ctrl+O, Play | Play here starts low. The second project starts low again with the box checked. |
| `input` | With the walk running, Ctrl+F and a click paint a floor, a middle drag pans, Ctrl+wheel zooms | Each changes the Map View, and both builds match outside the 3D picture. |

**Scripted tours:** `tour.sh` recorded `fixtures/abbey-tour.json` on both builds. `trace.jsonl` and all 82 frames are byte-identical, so tours keep the higher view.

**Mutations** at `2aa7479` (`mutate.py`, output in `mutations.txt`): starting high, keeping the last choice for another project, a picture that ignores the checkbox, and Stop resetting the choice each fail a named test.

**Other desktop checks at `077c3a1`:** `cargo fmt --check`; Clippy with `-D warnings`, default and `--features remote`; 429 tests, 435 with `remote`; `tools/verify-desktop.sh` exits 0.

**Not shown:** the light theme, macOS, a real GPU and the owner's desktop.
