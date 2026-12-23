# #313: gaps beside ramps and below doorframes, in the real editor

Before is `master b719690`, after is `25bd354` on `i313-preview-gaps`. Both are release builds (`cargo build --release --locked`) from clean checkouts, each carrying its own commit stamp. Later commits change only comments, tests and documents. `binaries.sha256` hashes the builds and the projects.

**Projects:** `strata` and `culvert` are fresh folders from `cargo run --example strata_project` and `--example bridge_project`, and `abbey` is from `--example demo_project`. `fixture/`, written by `fixture.rs`, has five small maps. Four have a door in the middle of a step: on the upper floor at rises of 0.4, 0.2 and 1.0 (maps 1, 3 and 4) and on the lower floor at 0.4 (map 2). Map 5 has a step of 0.2 up to the foot of a ramp.

**Display:** private headless Sway, 1366×768 at scale 1 and 1.5, dark theme, software Vulkan (`host.txt`). [`tools/native-check.py`](../../../../tools/native-check.py) sends real pointer and key input. `traces/` holds each run's input and the hash of every capture.

**Run it:** `bash run.sh BIN_DIR STRATA CULVERT fixture OUT BEFORE_SHA AFTER_SHA` with `editor-before` and `editor-after` in `BIN_DIR` (two minutes), `bash tours.sh BIN_DIR ABBEY CULVERT TOURS` (six minutes), then `python3 compare.py OUT TOURS`, which needs Pillow. `comparison.txt` is its output. `screenshots.sha256` hashes the pictures.

| Case | What it shows | Result |
|---|---|---|
| `strata`, 2 scales | B2F Cistern, up both ramps from Start #84 and along the landing beside the sunken top of the second one | The dark triangles at #236, #213, #215 and #235 and in the corners seen from #174 are closed. Review R1 saw the same at #233. |
| `culvert`, 2 scales | The passage from #35 to #38 facing the open side of the ramp, then from the landing #157 and back | The triangle under the ramp is closed at #35, #36 and #37, and so is the one beside it at #157. The view under the bridge is the same. |
| `door`, 5 maps | From two cells away to right in front of the step, and after pressing Up | The step's front now runs on below the doorway on maps 1 to 3, and the step before the ramp on map 5 has one. On map 4 the floors are too far apart to step between; Auto Wall already filled the space below the door, and nothing changes. |
| Tours of `abbey` and `culvert`, dark and light | The two scripted walks | The movement traces are the same. Lantern Abbey had the same gap on both sides of its ramp, now closed. |
| `standard` at 1 and 1.5, after only | `native-check.py`'s own paint, save, pan and zoom on Strata | Passes. |

In every pair, all pixels that differ lie in the 3D picture on or at the edge of a teal front. The Map View, the panels and the rest of the picture are the same.

**Do the tests notice?** `mutate.py` breaks the change in nineteen ways, one at a time, and a named test fails each time (`mutations.txt`).

**Still open, on purpose:**

- An authored **Opening** on a step or beside a ramp still shows the background, as `docs/ARCHITECTURE.md` says it does.
- So does the space below a **Wall** painted on the higher floor of a step or beside a ramp: the wall stands on its own floor, and nothing is drawn under it.
- So does the edge of a floor more than 0.7 above the next one when no wall stands on the lower floor, a step under a ceiling too low to climb, a side with two linked floors, and the space under a bridge.

Whether the first two should be closed as well is a question for the owner.

**Not shown:** a real GPU, macOS and the owner's desktop.
