# PR 299: the Strata sample with ramps, in the real editor

The pull request changes a sample project, not the editor, so one editor ran everything: a clean release build (`cargo build --release --locked`) of `281c8ac`, which has `master 06ef585` merged in. The samples are what each side's own generator writes: `ramps` from this change and `stairs` from `06ef585`. `inputs.sha256` hashes all three.

**Display:** private headless Sway, 1366×768 at scale 1, dark theme, software Vulkan (`host.txt`). [`tools/native-check.py`](../../../../tools/native-check.py) sends real pointer and key input. `traces/` holds the input and the hash of each capture.

**Run it:** make `RAMPS` and `STAIRS` with `cargo run --example strata_project -- FOLDER` on each side, then `bash run.sh EDITOR RAMPS STAIRS OUT` (about three minutes; `check.py` needs Pillow). `check.txt` is its output. `screenshots.sha256` hashes the pictures, except those of `save`, whose status bar shows the folder it ran in, and of the two `standard` runs. `save` opens `RAMPS`, `looks@stairs` and `landing@stairs` open `STAIRS`, and every other case opens the project that `save` wrote, in a fresh editor.

| Case | What it does | Result |
|---|---|---|
| `save` | Ctrl+S on the new project | The file is replaced with the same bytes. |
| `there` | Play, then 17 steps from Start #84 through both doors and up the ramps to #234, and all the way back with Down | Every step lands on the expected Tile Space. On the way back all 18 stops look exactly like the way there, across the whole window. |
| `back` | The same way there, then turn around and walk back facing forward | Every step lands on the expected Tile Space, down both ramps and through both doors to #84. |
| `looks@stairs`, `looks@ramps` | The same spots on the old stairs and on the ramps | See below. |
| `landing@stairs`, `landing@ramps` | The landing from its west cell #213, facing east | See below. |
| `compare` | Compare with B1F Gallery, raise it by 0.4, show it at 0.4 and at −0.8, then compare with Survey Annex and click each greyed-out control | At 0.4 the Gallery's corridor meets the Cistern's landing. At −0.8 its own band 0 shows the east room one cell east of the hall, and following the viewed band shows nothing. The Annex isn't drawn, the legend says that its cells are 3000 mm wide and this map's are 2000 mm, and the clicks change nothing. |

Each of these cases also checks that the saved project's bytes didn't change. The standard check of `native-check.py` (paint, save, pan, zoom) passes on the sample at display scale 1 and 1.5 (`standard@1`, `standard@1.5`). `cargo run --example walk` makes the same 34 moves.

**How the ramps look:** the floor rises evenly from #174 through #236 to #214, and the side walls follow it with no gap beside the slope. The old stairs were open on both sides.

**What still looks unfinished:** the ramp's last metre lies inside #214, in the middle of the three-cell landing and lower than the floors on both sides of it. Preview draws nothing below a floor's edge, so the background shows through beside the ramp:

- **Halfway up**, at #236 facing the landing, as a dark triangle on each side of the ramp.
- **On the landing**, at #213 facing east and #215 facing west, as a dark triangle in the floor near your feet, and smaller from #233 and #235 (found by review R1).

With the stairs, the landing's floor was whole, but the background showed past both open sides of the flight, also from #154 and #174. From those two the ramps show only a small dark corner, the landing's underside. #313 has a similar gap in Culvert Crossing, where the ramp is higher than the floor beside it instead of lower.

**Does the test notice?** `mutate.py` breaks the generator in seven ways, one at a time, and `tests/strata_project_route.rs` fails each time (`mutations.txt`).

**Not shown:** the light theme, a real GPU, macOS and the owner's desktop.
