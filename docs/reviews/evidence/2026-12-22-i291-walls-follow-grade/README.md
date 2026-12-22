# Walls follow ramps in Preview: method (#291)

Before is `240d6ac` (master), after is `38ac86f`. After the last fix, the walks on maps 1, 3, 5, 7 and 8, the Culvert Crossing walk and the real edit were run again at `ef38d36`: all 546 walk frames, all six traces and both compared edit pictures are identical to those from `38ac86f`. Both are release builds with `--features remote`, run on the same machine on a private headless Sway display (1366×768, scale 1, dark theme, software Vulkan). Pictures and the pixel report are on the `z-stack-evidence` branch, linked from the PR.

- **Maps.** `make_maps.rs` is the body of a small scratch program that uses the `bdrpg` crate to write eight synthetic maps: painted and Auto Wall climbs through 0, 0.5 and 1.0, a landing or a door beside the climb, Steps, and the same ramp seen from outside. Culvert Crossing comes from `examples/bridge_project.rs`.
- **Walks.** `tour.py EDITOR PROJECT MAP TOUR.json OUT` records a scripted walk. Maps 1, 4, 5 and 7 use `lane.json` (up, turn round, back down), map 3 uses `landing.json` and map 8 uses `outside.json`. Culvert Crossing uses `fixtures/bridge-current-tour.json`.
- **Movement.** Every walk has the same trace, byte for byte, on both sides (`traces.sha256`: before, after, walk). The trace records destinations, verdicts, obstructions and camera positions, so drawing the walls differently changed no movement.
- **Steps.** All 91 frames of the Steps walk are identical on both sides.
- **Real input.** `native.py` with `native-steps.json` sends pointer and key input to the editor: Play, three steps up, turn round, erase the middle floor at 0.5, paint it at 0.7 with Ramps checked, Reload, pan and zoom. The map file on disk is unchanged at the end because nothing is saved.
- **Deliberate breakages.** `mutations.txt` lists 21 single edits to the new code. Each one fails at least one named test.
- **Drawing time.** `bench.rs` is appended to `scene.rs` on each side and draws 60 frames of 786×442. The shared machine is noisy: medians of the same build vary by up to 40% between runs. In three alternating runs, medians in ms were:

  | Map | Before | After |
  |---|---|---|
  | 1 lane, 51 ramps | 31.1, 30.8, 23.6 | 22.8, 28.1, 24.4 |
  | 60 lanes, 3,060 ramps, painted | 39.1, 38.4, 30.6 | 37.7, 37.1, 37.9 |
  | 60 lanes, 3,060 ramps, Auto Wall | 42.3, 41.3, 38.3 | 44.5, 44.9, 45.8 |
  | 60 lanes, Steps | 30.5, 23.8, 25.2 | 27.8, 27.0, 21.9 |

  Working out the slopes takes 0.03 ms for the single lane and 1.3 to 1.5 ms for the 3,060 painted ramps, timed on its own. With Auto Wall it takes 8.5 to 9.0 ms, which includes the existing scan for evenly stepped grades. The Auto Wall map is slower by a few milliseconds; the other differences are within the noise.

- **Review R1.** `r1/probes.rs` holds the reviewer's ray and random-map checks, and `r1/crossing-picture.rs` draws a ramp crossing above a wall. Append either to `scene.rs`. On 3,000 random maps, `4a2cd66` had 19 samples where a sloped top pierced a floor above; `deec3d3` has none. The picture `r1/crossing-ramp-before-r1-fixed.png` shows master, `4a2cd66` and `deec3d3` from left to right.
- **Review R1b.** `r1b/probes.rs` checks tops against every drawn floor, ramp and stair tread on 4,000 random maps at a time. At `ef38d36` no top pierces anything at default dimensions, with or without a legacy flight nearby. `r1b/crossing-ramp-near-flight.png` shows the case this review found at `dc84567`, in the right column.

The drawing times were measured at `38ac86f` and not repeated after the review fixes.

Not covered here: scale 1.5, the light theme, a real GPU, macOS and the owner's desktop.
