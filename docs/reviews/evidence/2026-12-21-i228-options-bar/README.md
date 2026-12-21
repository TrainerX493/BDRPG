# Issue 228: switching brushes leaves the Map View still

Real-input check on private headless Sway ([docs/agents/z-stack.md](../../../agents/z-stack.md#choosing-a-native-editor-check)), before and after the fix.

- **Before:** `master` at `32e5083`, release build, `editor-before`.
- **After:** branch `i228-steady-options-bar` at `943c07e` (after the R1 and R1b corrections), release build, `editor-after`. The PR's comparison images were taken at `cb3d818`; `943c07e` changes only how the measurement is cached, and these runs give the same Map View tops. Hashes in `binaries.sha256`; host in `host.txt`.
- **Fixture:** `walk create fixture/project` (Cardinal and Archive), a fresh copy for every run, opening map 1 at elevation 0 with the default camera, dark theme.
- **Windows:** Sway's headless output at 1280×720 and 1366×768 at scale 1, 1920×1080 and 1366×768 at scale 1.5 (no `--scale` flag), and 2560×1440 at scale 1, where every brush fits on one line. `sway.conf` for each run is in `runs/`.

`drive.py` presses each brush's shortcut on the virtual keyboard (F, E, W, D, O, C, B, M, then F again), waits for the frame to settle and captures it with `grim`. At 1280×720 it then paints a cell with a real click and presses Zoom + to check that painting and zoom still take input. `seat.py` is the #160 seat with the brush keys added. `measure.py` finds the Map View's top row in every frame (the first row whose middle third is the Map View's background colour) and writes `map-tops.json`. Each run's `shifts.json` also has a vertical shift found by matching a strip of the Map View, which the grid's repeating pattern can fool, so `map-tops.json` is the measure; `compose.py` stacks the top of three brushes' frames into the PR's comparison images.

## Map View top, in pixels

| Window | Before | After |
|---|---|---|
| 1280×720 @1 | Floor, Fill, Select 68; Erase, Wall, Door, Opening, Clear 46 (moves 22) | 68 for every brush |
| 1366×768 @1 | 46 for every brush | 46 for every brush |
| 1920×1080 @1.5 | Floor, Fill, Select 102; the rest 69 (moves 33) | 102 for every brush |
| 1366×768 @1.5 | Floor 129; Door 102; the rest 134 (moves 32) | 134 for every brush |
| 2560×1440 @1 | 46 for every brush | 46 for every brush |

After the fix every brush puts the Map View where the tallest brush put it before, so the tallest brush's bar gains nothing, and a window where every brush fits on one line looks exactly as before. At 1366×768 @1 nothing moved before either: since #263 every brush there fits on one line.

The paint click changed the cell and the status bar showed Revision 1 and Unsaved; Zoom + enlarged the cells (`runs/after-1280x720@1/shifts.json`, the two `input` entries).

## Inspect after R1

R1 found that the first version kept an extra line when Inspect opened at some widths (its report is on PR #283). `inspect_drive.py` is the reviewer's probe: at 1850×1080 at 1.25×, it presses M, clicks Range, presses E, then clicks the Outliner tab to open Inspect. With `cb3d818` and `943c07e` the Map View's top stays at 58 px for all four steps, as on master (`inspect-tops.json`; the first version put Inspect at 85 px). Arguments: `python3 -I inspect_drive.py . editor-after PROJECT OUT 1850 1080 1.25 1196 42 126 76`.

## Review records

- `review-r1/`: R1's Inspect regression image, its native tops and action logs, and its harness probe (`probe2.rs`) with logs for master and the first version.
- `review-r1b/`: R1b's Inspect and paste image at 1366×768 at 1.5× (before Inspect 123 px and paste 98 px, after 134 px for both), its native tops and action logs, its paste probe (`paste_drive.py`) and its harness sweep (`probe.rs`, `probe.log`).

To rerun: build both sides, put the binaries here as `editor-before` and `editor-after` (or set `EDITOR_DIR`), make the fixture, then `./run.sh after 1280 720 1` and so on, and `python3 -I measure.py`. The PNG frames are not committed; the PR's evidence section has the comparison images.
