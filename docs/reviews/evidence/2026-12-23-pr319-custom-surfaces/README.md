# PR 319: inspect and frame a custom surface from Diagnostics

Before is `master 7d35ab7`, after is `bfdddb8` on `p4-custom-surface-diagnostics`. Both are release builds (`cargo build --release --locked`) from clean checkouts, each carrying its own commit stamp. `binaries.sha256` hashes them.

**Fixture:** `fixture/`, written by `fixture.rs`, is a 12×8 floor at elevation 0. Custom surface #7, half a cell wide at elevation 0.70, lies across the line between Tile Spaces #14 and #15 and blocks the way both ways. Surface #8 has the same rectangle at 2.00, too high to block. Both numbers are also Tile Space IDs.

**Display:** private headless Sway, pixman, no Xwayland, dark theme, software Vulkan (`host.txt`). The window fills a 1280×720 or 1366×768 output at scale 1 or 1.5. The input goes through the compositor: `drive.py` uses the `Run` class of the [#335 evidence](../2026-12-23-i335-camera-height/) and the virtual mouse and keyboard of the [#314 evidence](../2026-12-22-i314-lower-camera/), with a right-click added. Each run starts with an empty home folder.

**Run it:** `bash run.sh BIN_DIR fixture OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR` and at least 16 digits of each commit, then `python3 compare.py OUT`. `points.json` holds the click positions. `screenshots.sha256` hashes the frames recorded here, and `traces/` holds each run's input trace with the hash of every capture.

| Case | What it does | Result (`comparison.txt`) |
|---|---|---|
| `surface`, 4 windows | Right-click the row **Blocked #14 to #15**. After only: **Inspect Custom surface #7**, then **Inspect and frame Custom surface #7**, type 7 in the Outliner's Find, pan the surface out of view, **Inspect** it again, and **Frame problem** | The old choices are in the same place, with two new ones below them. Inspect highlights a square half a cell wide and names the surface's subgrid bounds and elevation, and the view stays put. Inspect and frame enlarges it and centers it. Find lists Tile Space #7 only and says that the surface is still selected. After the pan, all of the surface is in view again. The status bar stays at Revision 0 and Saved. |
| `input` | Ctrl+E and a click erase a floor, Ctrl+F and a click paint it back, a middle drag pans, Ctrl+wheel zooms | Each changes the Map View, and every frame of the whole window is identical in both builds. |

After the pan, the right-click itself already brings the diagnosed path back into view, as on master, and here the surface lies inside that. The case where only the surface is out of view is covered by a test, not by a capture.

**Mutations** (`mutate.py`, output in `mutations.txt`): 13 deliberate breakages, such as a surface that is missing from the menu, a wrong outline, elevation or name, an Inspect that always moves the view, one that never does, and a removed surface that frames the floor instead. Each fails a named test.

**Other desktop checks at `bfdddb8`:** `cargo fmt --check`; Clippy with `-D warnings`, default and `--features remote`; 492 tests in debug and release, 498 with `remote`; `tools/verify-desktop.sh` exits 0. Later commits change only docs and this folder.

**Not shown:** the light theme, macOS, a real GPU, a surface removed while it is selected (tests cover it; the editor can't edit surfaces yet), coordinates large enough to lose precision on the map, and the owner's desktop.
