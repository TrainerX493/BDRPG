# Shared finishes and support (#326, #162)

Use the pinned Rust toolchain offline. Run `cargo test --locked --offline -p bdrpg --test shared_finishes` and `cargo test --locked --offline -p editor-model --test i124_paint_replacement paint_either_end`. The expected positions below come from the authored heights and body dimensions. These are checks of production Rust. They extend no signed Bend definition or proof.

## Mixed row

The center is at (1, 0, 1) m. West and east are 0.75 m higher. The 0.5 m square body leaves the west Step at x = 0.25. Its leading edge first reaches the east slope at x = 0.75. At the center the supporting edge is 0.25 m along a slope of 0.75 / 2, so the body base is at 0.09375 m. It reaches the upper height at x = 2.75. Both directions must follow the same surfaces. A ceiling at 2.55 m just clears the Step. Lowering it 25 mm blocks both directions. A separate sideways lift of 268.75 mm stays open both ways for stored step sizes of 1, 268 and 269 mm. Only physical contact can close that walk after admission (#360).

## Four unequal approaches

The kernel case uses N, E, S and W heights of +0.75, −0.25, +1.5 and +0.5 m relative to the center. Along each shared edge its midpoint splits the two center heights. Each joined corner splits the extreme heights reaching that corner. Clockwise from NW the corners are 0.375, 0.25, 0.625 and 0.75 m. The highest point under the standing body is 0.1875 m. Eastward, the trailing edge clears the south ridge after 0.25 m. The base then falls to −0.03125 m at the east stop. The test checks each facet, all four routes and their reversals. Under the junction, a 400 mm wide body 2.5 m below the center has 2475 mm of headroom at the east edge of its footprint. One more millimeter must identify the junction floor as the obstruction.

## Replaying the native evidence

The [pinned evidence](https://github.com/TrainerX493/BDRPG/tree/a1dab7b19cebed1f16fdb2c132097a23a1c35fa3/branch-feat-i326-shared-finishes) includes two synthetic inputs, the finishes saved by paint, compositor actions, capture settings, videos and traces. The native cross uses four rises so every approach is visible from the center. Its heights in Elevation units are +0.50 north, +0.30 east, +0.20 south and +0.30 west.

From the worktree root build with `(cd desktop && cargo build --release --locked --offline --features remote)`. Leave remote control off. Copy the published `row/input.json` and `cross/input.json` to `row/project.json` and `cross/project.json` under a disposable folder. In that folder, put the two published `walk.json` scripts next to [paint.py](paint.py) as `row.json` and `cross.json`. Run the following from the worktree root with `inputs` set to the folder and `output` set to a fresh output prefix.

```sh
for scene in row cross; do
    elevation=3
    if [ "$scene" = cross ]; then elevation=0; fi
    tools/native-check.py desktop/target/release/bdrpg-editor "$inputs/$scene" "$output-$scene" \
        --steps "$inputs/paint.py" --size 1366x768 -- --size 1366x768 --map 1 \
        --view 0.5,0.5,72 --elevation "$elevation" --color-elevations on
done
```

The private compositor sends real clicks and saves each copy. The scripted tour reopens that copy facing north and turns east. Each input has nine frames. Inspect the first center stop at frame 18, then all return trips. The published traces use JSON arrays of the original JSONL records. The sidecars omit the local project path.

To reproduce the Inspector pairs, use the same executable and compositor arguments on each saved project in `$output-$scene/project`, this time with [inspect_center.py](inspect_center.py), a fresh output directory and `--elevation 0` for both. The editor opens at the same center and zoom as the paint run. The probe opens the Outliner and clicks the middle tile on the canvas. The separate tour uses the opening zoom, dark theme, scale 1, elevation colors, grid and generated walls. The continuous walk and the standing heights appear in the video and trace.

## Controls

On `17353c5d` the kernel, editor and clipboard tests pass. Each row below changes one behavior in its own archive of that commit with a fresh Cargo target. Each targeted run compiled and failed its assertion (exit 101).

| Mutation | Check that failed |
|---|---|
| Skip the pair write in `Edit::PaintFinish` | All five `shared_finishes` cases, the mixed row, the grouped move, wide strokes and Fill |
| Use the highest joined floor at a corner | Four-way facet heights and support |
| Disable the flat Step lift in `Profiles::walk` | The clear 2.55 m roof case |
| Ignore all triangle contacts | The 2476 mm body under the junction |
| Omit `SetFinish` on paste | The turn and mirror case and the Cut test with directed portals |

Release builds from clean `95882784` and `17353c5d` ran under private Sway on Intel Iris Xe, Vulkan, Mesa 26.3.1. Both versions admitted every requested walk. At the middle of the row the supported base changed from 0 to 0.09375 m. At the native cross it changed from 0 to 0.15625 m. All four arms returned to that same height. Both synthetic projects preserved every floor ID and elevation. The separate light theme captures at scale 1.5 matched on repeated runs of each build. The input and video hashes, settings and exact revisions are in the pinned capture records.
