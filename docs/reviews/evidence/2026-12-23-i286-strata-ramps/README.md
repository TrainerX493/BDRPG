# PR 299: the Strata sample with ramps, in the real editor

The pull request changes a sample project, not the editor, so one editor ran everything: a clean release build (`cargo build --release --locked`) of `60a4d73`, which is `master 06ef585` merged into this change. The samples are what each side's own generator writes: `ramps` from `60a4d73` and `stairs` from `06ef585`. `inputs.sha256` hashes all three.

**Display:** private headless Sway, 1366×768 at scale 1, dark theme, software Vulkan (`host.txt`). [`tools/native-check.py`](../../../../tools/native-check.py) sends real pointer and key input. `traces/` holds the input and the hash of each capture.

**Run it,** from the repository root, for each case below:

```sh
cargo run --example strata_project -- ramps
tools/native-check.py EDITOR ramps OUT/save --steps docs/reviews/evidence/2026-12-23-i286-strata-ramps/steps.py --size 1366x768
```

The other cases open `OUT/save/project`, the project that `save` wrote, in a fresh editor. `looks@stairs` opens `stairs`. Then `python3 check.py OUT` compares the captures (`check.txt`).

| Case | What it does | Result |
|---|---|---|
| `save` | Ctrl+S on the new project | The file is replaced with the same bytes. |
| `there` | Play, then 17 steps from Start #84 through both doors and up the ramps to #234, and all the way back with Down | Every step lands on the expected Tile Space. On the way back all 18 stops look exactly like the way there, across the whole window. |
| `back` | The same way there, then turn around and walk back facing forward | Every step lands on the expected Tile Space, down both ramps and through both doors to #84. |
| `looks@stairs`, `looks@ramps` | The same spots on the old stairs and on the ramps | See below. |
| `compare` | Compare with B1F Gallery, raise it by 0.4, show it at 0.4 and at −0.8, then compare with Survey Annex and click each greyed-out control | At 0.4 the Gallery's corridor meets the Cistern's landing. At −0.8 its own band 0 shows the east room one cell east of the hall, and following the viewed band shows nothing. The Annex isn't drawn, the legend says that its cells are 3000 mm wide and this map's are 2000 mm, and the clicks change nothing. |

Each case also checks that the saved project's bytes didn't change. The standard check of `native-check.py` (paint, save, pan, zoom) passes on the sample at display scale 1 and 1.5, and so does opening it with the command line in `examples/strata_project.rs`. `cargo run --example walk` makes the same 34 moves.

**How the ramps look:** the floor rises evenly from #174 through #236 to #214, and the side walls follow it with no gap beside the slope. The old stairs were open on both sides.

**What still looks unfinished:** the landing is three cells wide, a floor in the air with nothing drawn below it. Standing halfway up at #236 and facing it, you look just under its edge, and the background shows as a dark triangle on each side of the ramp. The stairs had no stop there, but the background already showed on both sides of them from #154 and #174, where the ramps now show only a small dark corner, the landing's underside. #313 has the same kind of gap in Culvert Crossing.

**Does the test notice?** `mutate.py` breaks the generator in seven ways, one at a time, and `tests/strata_project_route.rs` fails each time (`mutations.txt`).

**Not shown:** the light theme, a real GPU, macOS and the owner's desktop.
