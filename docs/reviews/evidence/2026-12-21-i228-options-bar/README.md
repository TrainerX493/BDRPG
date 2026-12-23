# Issue 228: switching brushes leaves the Map View still

Real-input checks on private headless Sway ([docs/agents/z-stack.md](../../../agents/z-stack.md#choosing-a-native-editor-check)), on current master and on this branch.

- **Master:** `240d6ac`, release build, `editor-master`.
- **After:** branch `i228-steady-options-bar` at `ce08c07` (master `240d6ac` merged in), release build, `editor-after`. Hashes in `binaries.sha256`; host in `host.txt`.
- **Fixture:** `walk create fixture/project` (Cardinal and Archive), a fresh copy for every run, opening map 1 at elevation 0 with the default camera, dark theme.
- **Windows:** Sway's headless output at 1280×720 and 1366×768 at scale 1, 1920×1080 and 1366×768 at scale 1.5 (no `--scale` flag), and 2560×1440 at scale 1, where every brush fits on one line. `sway.conf` for each run is in `runs/`.

`drive.py` presses each brush's shortcut on the virtual keyboard (Ctrl+F, Ctrl+E, Ctrl+W, Ctrl+Shift+D, Ctrl+Shift+C, Ctrl+B, Ctrl+M, then Ctrl+F again, the keys since #287), waits for the frame to settle and captures it with `grim`. At 1280×720 it then paints a cell with a real click and presses Zoom +. `seat.py` is the #160 seat with the brush keys and Shift added. `measure.py` finds the Map View's top row in every frame (the first row whose middle third is the Map View's background colour) and writes `map-tops.json`. Each run's `shifts.json` also has a vertical shift found by matching a strip of the Map View, which the grid's repeating pattern can fool, so `map-tops.json` is the measure. `compose.py` stacks the top of three brushes' frames into the PR's comparison images.

## Map View top, in pixels

| Window | Master | After |
|---|---|---|
| 1280×720 @1 | Floor, Fill, Select 68; Erase, Wall, Door, Clear 46 (moves 22) | 68 for every brush |
| 1366×768 @1 | 46 for every brush | 46 for every brush |
| 1920×1080 @1.5 | Floor, Fill, Select 102; the rest 69 (moves 33) | 102 for every brush |
| 1366×768 @1.5 | Floor 129; Door 102; the rest 134 (moves 32) | 134 for every brush |
| 2560×1440 @1 | 46 for every brush | 46 for every brush |

Every brush puts the Map View where the tallest brush puts it on master, so the tallest gains nothing, and a window where every brush fits on one line looks exactly as on master. At 1366×768 @1 nothing moves on master either: every brush fits on one line there.

## Painting, zoom and panning

At 1280×720 the paint click changed the cell and the status bar showed Revision 1 and Unsaved, and Zoom + enlarged the cells (`runs/after-1280x720@1/shifts.json`, the two `input` entries).

`pan_drive.py` checks panning with a real middle-button drag at 1280×720: Ctrl+F, drag from (560, 400) by (+120, +80), Ctrl+E, drag back by (−120, −80). It records the centroid of the floor tiles' colour in each frame (`runs-pan/*/pan.json`).

| Step | Master (x, y) | After (x, y) |
|---|---|---|
| Floor | 570.5, 388.2 | 570.5, 388.2 |
| Panned | 690.7, 467.7 | 690.7, 467.7 |
| Erase | 690.3, 457.8 (moved up with the bar) | 690.7, 467.7 |
| Panned back | 570.3, 377.8 | 570.7, 387.7 |

Both builds pan by the drag, 120 and 80 px. On master the switch to Erase also lifts the map 10 px; after the change it doesn't.

## Inspect

`inspect_drive.py` is R1's probe: at 1850×1080 at 1.25×, it presses Ctrl+M, clicks Range, presses Ctrl+E, then clicks the Outliner tab to open Inspect. The Map View's top stays at 58 px for all four steps on both builds (`inspect-tops.json`); R1 found 85 px for Inspect in the PR's first version. Arguments: `python3 -I inspect_drive.py . editor-after PROJECT OUT 1850 1080 1.25 1196 42 126 76`.

## Folder picker and input probes

`verify-desktop.log` is `tools/verify-desktop.sh` at `ce08c07`, which passed: the release tests, the input probes and the Linux folder-picker portal probe (all eleven portal modes, the missing session bus, and both mutations caught). The portal probe needs PyGObject, which this machine's distribution builds for Python 3.12 only, so it ran with `python3` pointing at `python3.12`. Paths are shortened to REPO and TMP.

## Review records

- `review-r1/`: R1's Inspect regression image, its native tops and action logs, and its harness probe (`probe2.rs`) with logs for master and the first version.
- `review-r1b/`: R1b's Inspect and paste image at 1366×768 at 1.5× (before Inspect 123 px and paste 98 px, after 134 px for both), its native tops and action logs, its paste probe (`paste_drive.py`) and its harness sweep (`probe.rs`, `probe.log`). Those runs predate the merge of master and use the old single-letter brush keys.

To rerun: build both sides, put the binaries here as `editor-master` and `editor-after` (or set `EDITOR_DIR`), make the fixture, then `./run.sh after 1280 720 1` and so on, and `python3 -I measure.py`. The PNG frames are not committed; the PR's evidence section has the comparison images.
