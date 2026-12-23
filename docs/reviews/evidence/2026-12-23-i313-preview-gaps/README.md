# #313: gaps beside ramps and below doorframes, in the real editor

Before is `master 47bf3fd`, after is `1722a50` on `i313-preview-gaps`, which has that master merged in. Both are release builds (`cargo build --release --locked`) from clean checkouts, each carrying its own commit stamp. Later commits change only comments, tests and documents. `binaries.sha256` hashes the builds and the projects.

**Projects:** `strata` and `culvert` are fresh folders from `cargo run --example strata_project` and `--example bridge_project`, and `abbey` is from `--example demo_project`. `fixture/`, written by `fixture.rs`, has eleven small maps. Four have a door in the middle of a step: on the upper floor at rises of 0.4, 0.2 and 1.0 (maps 1, 3 and 4) and on the lower floor at 0.4 (map 2). Map 5 has a step of 0.2 up to the foot of a ramp. Maps 6 to 8 are maps 1 and 2 with a painted wall and map 1 with an opening in place of the door. In maps 9 and 10 a ramp climbs between a floor at 0.6 with painted walls and a floor at 0 with openings, seen from the ramp and from the lower floor. Map 11 has a wall, a door and an opening side by side on a step under a balcony.

**Display:** private headless Sway, 1366×768 at scale 1 and 1.5, dark theme, software Vulkan (`host.txt`). [`tools/native-check.py`](../../../../tools/native-check.py) sends real pointer and key input. `traces/` holds each run's input and the hash of every capture.

**Run it:** `bash run.sh BIN_DIR STRATA CULVERT fixture OUT BEFORE_SHA AFTER_SHA` with `editor-before` and `editor-after` in `BIN_DIR` (three minutes), `bash tours.sh BIN_DIR ABBEY CULVERT TOURS` (six minutes), then `python3 compare.py OUT TOURS`, which needs Pillow. `comparison.txt` is its output. `screenshots.sha256` hashes the pictures.

| Case | What it shows | Result |
|---|---|---|
| `strata`, 2 scales | B2F Cistern, up both ramps from Start #84 and along the landing beside the sunken top of the second one | The dark triangles at #236, #213, #215 and #235 and in the corners seen from #174 are closed. Review R1 saw the same at #233. |
| `culvert`, 2 scales | The passage from #35 to #38 facing the open side of the ramp, then from the landing #157 and back | The triangle under the ramp is closed at #35, #36 and #37, and so is the one beside it at #157. The view under the bridge is the same. |
| `door`, maps 1 to 8 and 11 | From two cells away to right in front of the step, and after pressing Up | The step's front now runs on below the doorway on maps 1 to 3, and the step before the ramp on map 5 has one. So does the step below the wall on map 6 and at the opening on map 8. On map 7 the wall stands on the lower floor and hides the step, so nothing changes. On map 11 the front runs below all three, though the balcony is close to the upper floor. On map 4 the floors are too far apart to step between; Auto Wall already filled the space below the door, and nothing changes. |
| `corridor` and `beside`, maps 9 and 10 | Up the ramp, looking to both sides, and along the lower floor beside it | The background below the walls on the higher floor and beside the ramp at the openings is closed, following the slope. |
| Tours of `abbey` and `culvert`, dark and light | The two scripted walks | The movement traces are the same. Lantern Abbey had the same gap on both sides of its ramp, now closed. |
| `standard` at 1 and 1.5, after only | `native-check.py`'s own paint, save, pan and zoom on Strata | Passes. |

In every pair, all pixels that differ lie in the 3D picture on or at the edge of a teal front (`compare.py` gives the exact rule). The Map View, the panels and the rest of the picture are the same.

**Do the tests notice?** `mutate.py` breaks the change in twenty ways, one at a time, and a named test fails each time (`mutations.txt`).

**Still open, on purpose:** the edge of a floor more than 0.7 above the next one with no wall on the lower floor, the space under a bridge, and the space below the higher floor when a third floor lies there within 0.7 of the lower one, even behind a wall. `master` drew a front in that last case when the walls are lower than the drop to that room, which can't happen at the default sizes ([R3-2](https://github.com/TrainerX493/BDRPG/pull/344#issuecomment-8008715421), [R4-1](https://github.com/TrainerX493/BDRPG/pull/344#issuecomment-8010726706)). A room further down is covered, as an ordinary step already covers it on `master`.

**Not shown:** a real GPU, macOS and the owner's desktop.
