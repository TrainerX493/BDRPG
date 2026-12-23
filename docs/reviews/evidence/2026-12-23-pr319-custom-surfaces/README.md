# PR 319: inspect and frame a custom surface from Diagnostics

Before is `master 7d35ab7`, after is `523d200` on `p4-custom-surface-diagnostics`. Both are release builds (`cargo build --release --locked`) from clean checkouts, each carrying its own commit stamp. `binaries.sha256` hashes them.

**Fixture:** `fixture/`, written by `fixture.rs`, is a 12×8 floor at elevation 0. Custom surface #7, half a cell wide at elevation 0.70, lies across the line between Tile Spaces #14 and #15 and blocks the way both ways. Surface #8 has the same rectangle at 2.00, too high to block. Both numbers are also Tile Space IDs. `fixture-long/` is the same map with both surfaces running 40 cells south, far past the floor.

**Display:** private headless Sway, pixman, no Xwayland, dark theme, software Vulkan (`host.txt`). The window fills a 1280×720 or 1366×768 output at scale 1 or 1.5. The input goes through the compositor: `drive.py` uses the `Run` class of the [#335 evidence](../2026-12-23-i335-camera-height/) and the virtual mouse and keyboard of the [#314 evidence](../2026-12-22-i314-lower-camera/), with a right-click added. Each run starts with an empty home folder.

**Run it:** `bash run.sh BIN_DIR OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR` and at least 16 digits of each commit and nothing else running, then `python3 compare.py OUT`. `points.json` holds the click positions. `screenshots.sha256` hashes the frames recorded here, and `traces/` holds each run's input trace with the hash of every capture.

| Case | What it does | Result (`comparison.txt`) |
|---|---|---|
| `surface`, 4 windows | Right-click the row **Blocked #14 to #15**. After only: **Inspect Custom surface #7**, then **Inspect and frame Custom surface #7**, type 7 in the Outliner's Find, pan the surface out of view, **Inspect** it again, and **Frame problem** | The old choices are in the same place, with two new ones below them. Inspect highlights a square half a cell wide and names the surface's subgrid bounds and elevation, and the view stays put. Inspect and frame enlarges it and centers it. Find lists Tile Space #7 only and says that the surface is still selected. After the pan and the second right-click and Inspect, all of the surface is in view again. The status bar stays at Revision 0 and Saved. |
| `long`, after only | On `fixture-long`, right-click **Blocked #2 to #3**, which is in view, and **Inspect Custom surface #7**, which runs out of view | The right-click leaves the view alone. Inspect then brings both ends of the surface into view. |
| `input` | Ctrl+E and a click erase a floor, Ctrl+F and a click paint it back, a middle drag pans, Ctrl+wheel zooms | Each changes the Map View, and every frame of the whole window is identical in both builds. |

In `surface`, the right-click after the pan already brings the blocked path back into view, as on master, and the surface lies inside that. `long` shows Inspect itself moving the view, and a test covers it with the far and the near end out of view.

**Mutations** (`mutate.py`, output in `mutations.txt`): 16 deliberate breakages, such as a surface that is missing from the menu, a wrong outline, elevation or name, an Inspect that always moves the view, one that never does, one that looks at the blocked path instead of the surface, and a removed surface that frames the floor instead. Each fails a named test. M1 to M13 ran at `bfdddb8` and the others at `523d200`, which differs only in a hint and a test.

**Other desktop checks at `523d200`:** `cargo fmt --check`; Clippy with `-D warnings`, default and `--features remote`; 493 tests in debug and release, 499 with `remote`; `tools/verify-desktop.sh` exits 0. Later commits change only docs and this folder.

**Rerun at `f5e7f68`, with `master 853b05a` merged in:** since `523d200` the branch gained master's native check command (#342) and Preview colors (#296), and its own newest test got stricter surfaces (R1b-2). All the checks above pass again, and M14 to M16 still fail that test. `tools/native-check.py` reports `passed` on a release build with `fixture/`, at 1366×768 and scales 1 and 1.5: paint, save, pan and zoom. The captures weren't retaken: Preview shows no picture on maps with custom surfaces.

**Not shown:** the light theme, macOS, a real GPU, a surface removed while it is selected (tests cover it; the editor can't edit surfaces yet), coordinates large enough to lose precision on the map, and the owner's desktop.

**Earlier run:** review R1 inspected captures of `bfdddb8`, before the `long` case, the test for it and M14 to M16.
