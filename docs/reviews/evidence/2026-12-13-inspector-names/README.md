# Read a long name without widening the Inspector

Build clean `670c19118cf64c06dee70cc5e51c612862f3fd38` and `5f8b3cb24a9cd93b3b1eb0c9f4b2c8a1c6a22d75` separately with `cargo build --release --locked --offline --manifest-path desktop/Cargo.toml`. The [capture records](https://github.com/TrainerX493/BDRPG/blob/434fcb2c88ed50a6e9e6f1b427eb180bc7fe111c/branch-fix-inspector-map-name/captures.json) include the release and fixture hashes, window settings, cameras and driver.

## Native check

Build `cargo build --release --locked --offline --example demo_project`. From a new, disposable directory run the resulting `demo_project lantern-abbey`, then change only the generated map's name:

```python
import json
from pathlib import Path

p = Path("lantern-abbey/project.json")
project = json.loads(p.read_text())
project["maps"][0]["name"] = "Main hall: the lanterns of the western atrium and northern bell tower, lower crypt"
p.write_text(json.dumps(project, indent=2, ensure_ascii=False) + "\n")
```

1. Run each editor with `lantern-abbey --size 1366x768 --map 1 --elevation 0 --scale 1.5`. Leave the theme dark, grid and generated walls on. Append `--capture NAME.png` with a fresh name to capture the resting view. Repeat at 1×.
2. In the regular window, hover over the Inspector name at (1200, 258) at 1.5× or (1265, 172) at 1×. The old name cut off mid-word. Now it ends in an ellipsis, and the tooltip shows the full sample name. Move away: both scales returned exactly to the original resting image. Map 1 has 158 Tile Spaces and 12 Boundaries.
3. Compare the resting windows at 1.5×. Only the Inspector and its lower divider changed. The 346×168 Inspector crop starts at (1020, 168); 620 pixels reached the comparison threshold. A lower-contrast 12×2 change straddles the divider at (1354, 335). It does not reach the map or the next panel.

## Regression checks

`cargo test --manifest-path desktop/Cargo.toml --release --locked --offline inspector_keeps_counts_visible` tests two scales and a selected map different from the open one. Restoring the old count label failed the accessible-name check. Removing truncation failed the painted-bounds check.

The [independent matrix](https://github.com/TrainerX493/BDRPG/pull/78#issuecomment-7681405881) crossed 1280×720 and 1366×768, 1× and 1.5×, both themes, 170 and 230 point panels, IDs 3 and 18446744073709551615, and four names: Atrium, a 96-character sentence, a 182-character unbroken name and 256 Ws. Hover at the middle and just inside the right edge. A short name needs no tooltip. All 192 long-name hovers fit. At still greater lengths, see [R1-L1](../../InspectorNames.md).

After #77 landed, the clean merge of the reviewed source with `1cc4bee` produced tree `877e5c9f479c0a2867abd04fbb5253b7035a9627`. Formatting, release Clippy with warnings denied, and 37 desktop tests passed on that exact tree.

## Timing

Use the release example `dense_project density 128` in a fresh directory. Run each editor with `density --size 1366x768 --view 64,64,4 --bench pan`, then repeat with `--bench paint`. Use default overlays, a 6 GiB memory cap and no swap. Test one at a time in base, candidate, candidate, base order. [Raw samples](samples.json) include the executable hashes. All numbers are p95 milliseconds.

| Operation | Before | After |
|---|---|---|
| Pan | 2.71, 1.88 | 1.82, 1.99 |
| Drag | 1.75, 1.87 | 1.99, 2.31 |
| All paint frames | 40.82, 41.67 | 41.71, 41.89 |
| Commit to view | 47.53, 48.21 | 46.70, 48.46 |

Active pan and drag stayed under 16.7 ms. Frames that include committing a stroke still exceeded that target.
