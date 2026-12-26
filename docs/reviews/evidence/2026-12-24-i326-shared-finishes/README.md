# Shared finishes and support (#326, #162)

Use the pinned Rust toolchain offline. Run `cargo test --locked --offline -p bdrpg --test shared_finishes` and `cargo test --locked --offline -p editor-model --test i124_paint_replacement paint_either_end`. The expected positions below come from the authored heights and body dimensions. These are checks of production Rust. They extend no signed Bend definition or proof.

## Mixed row

The center is at (1, 0, 1) m. West and east are 0.75 m higher. The 0.5 m square body leaves the west Step at x = 0.25. Its leading edge first reaches the east slope at x = 0.75. At the center the supporting edge is 0.25 m along a slope of 0.75 / 2, so the body base is at 0.09375 m. It reaches the upper height at x = 2.75. Both directions must follow the same surfaces. A ceiling at 2.55 m just clears the Step. Lowering it 25 mm blocks both directions. A separate sideways lift of 268.75 mm stays open both ways for stored step sizes of 1, 268 and 269 mm. Only physical contact can close that walk after admission (#360).

## Four unequal approaches

The kernel case uses N, E, S and W heights of +0.75, −0.25, +1.5 and +0.5 m relative to the center. Along each shared edge its midpoint splits the two center heights. Each joined corner splits the extreme heights reaching that corner. Clockwise from NW the corners are 0.375, 0.25, 0.625 and 0.75 m. The highest point under the standing body is 0.1875 m. Eastward, the trailing edge clears the south ridge after 0.25 m. The base then falls to −0.03125 m at the east stop. The test checks each facet, all four routes and their reversals. Under the junction, a 400 mm wide body 2.5 m below the center has 2475 mm of headroom at the east edge of its footprint. One more millimeter must identify the junction floor as the obstruction.

## Replaying the native evidence

The [pinned evidence](https://github.com/TrainerX493/BDRPG/tree/5c7f915b3523e4080c5e2993cd5565d41109f1c2/pr-358) includes two synthetic inputs, the finishes saved by paint, compositor actions, capture settings, videos and traces. The native cross uses four rises so every approach is visible from the center. Its heights in Elevation units are +0.50 north, +0.30 east, +0.20 south and +0.30 west.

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

## Replaying the review cases

The [correction captures](https://github.com/TrainerX493/BDRPG/tree/5c7f915b3523e4080c5e2993cd5565d41109f1c2/pr-358/corrections) compare clean release builds of `ab859d9f` and `9d83b351` on the same synthetic inputs. For each case, copy its `*-input.json` to a fresh folder as `project.json`. Use the native command above with the script under [r1b](r1b) named in that case’s JSON. Set `--elevation 3` for the drag and `0` otherwise. Sway supplied real input at 1366×768, scale 1, in the dark theme.

- **Stack** — A wall hides one of two eligible neighbors. Clicking Smooth uphill must leave the file unchanged. **Legacy** starts from the file the old click saved. The Inspector must explain the retained ramp.
- **Partial** — Only the east ramp has a saved finish. Expect a mixed checkbox and a Step west. One click sets both to Ramps. Undo restores the mixed state.
- **Drag** — Hold the pointer down through three existing floors. All three must highlight before release. Saving must record four ramps.

For the legacy row with two rises, start with `oldrow-input.json` from the same captures. Run [oldrow.py](r1c/oldrow.py) at elevation 0. The first click saves two Ramps and the second saves two Steps. Reopen the saved project with [inspect_center.py](inspect_center.py). The Inspector should show both Steps without the old warning about several rises. The three crops show the same 374×158 area at (990, 119) on `009f3683`, on `9d83b351` and after reopening.

The independent [mesh probe](r1b/mesh.rs) clips the rendered surfaces to the walking body at eight widths. Both builds agreed on 65,844 footprints across 480 maps. The [unequal junction](r1b/unequal/saved.json) and its [trace](r1b/unequal/trace.jsonl) use the same walk as the native cross. The trace gives 0.1875 m at the center and −0.03125 m east. The dense alternating-height [timings](r1b/timing.txt) are a stress observation on the earlier build.

To replay the standalone probes, copy `r1b/*.rs` to `src/bin/` in a disposable Rust 2021 package. Add path dependencies on `bdrpg` at the repository root and `editor-model` under `crates/`. Seed it with the root `Cargo.lock` before the first offline release build. Run `mesh` directly. Pass the unpainted row project folder to `preview` and set `R` to an empty temporary directory for `short`. Compare [the original predictions](r1b/predictions.txt) with [the corrected ones](r1b/predictions-fixed.txt). The [stack result](r1b/stack-fixed.txt) keeps both directions walkable without adding a ramp.

The [R1c probes](r1c) use the same package. Copy its Rust files alongside `mesh.rs` and set `D` to a fresh temporary directory for `independent`. Run `independent`, `headroom`, `underpass` and `mesh` in release mode. [Results on 9d83b351](r1c/probes.txt) include 256 directed moves through unequal junctions and 3,600 clearance checks. Some roofs block the middle of a route even when both stops fit.

## The edge of a junction

The [Preview comparison](https://github.com/TrainerX493/BDRPG/tree/5c7f915b3523e4080c5e2993cd5565d41109f1c2/pr-358/junction-edge) uses the desktop renderer and the game's camera pose. From the worktree root, build the release editor as above and run `bash docs/reviews/evidence/2026-12-24-i326-shared-finishes/r1d/replay.sh --check`. The script prints the temporary output directory and uses ImageMagick to convert each render to PNG. It renders the scene directly on the CPU, without the editor window. The [before](r1d/before.txt) and [after](r1d/after.txt) records give the eye coordinates and positions on the walk.

Strafe east while looking north and down 60°. With 2,001 mm cells, the shared face is at 4.002 m. On `7b51182b` the clipped Ramp started at 4.002000000000001 m. The middle column showed the background through 105 rows of floor. On `24c18671` both sides meet at 4.002 m and all 105 pixels show the floor. The 2,000 mm control stayed byte-identical.

All five positions agree exactly after the change. For 2,029 mm cells, row 114 still looks beyond the floor into the missing northeast cell. At a height of 0.75 m that ray reaches z ≈ −0.00345 m. Adding `Edit::Paint(N(6), Cell::new(x + 1, -1, 3))` before painting the finishes covers the opening.

## Walls under a junction

The [paired renders and Inspector captures](https://github.com/TrainerX493/BDRPG/tree/5c7f915b3523e4080c5e2993cd5565d41109f1c2/pr-358/roof-and-stack) compare `24c18671` with `6b3a4e51`. The same replay script renders [the low roof](r1d/roof.rs) from above and repeats it with east and west swapped. The lower wall used to show through the upper floor. Its drawn top reached 3.875 m where the roof fell to 3.15 m. It now stays at 3 m on that half. Both builds give the same 3 m collision block. The desktop test also checks a roof that clears the wall at the edge and dips below the raised top within the wall’s thickness.

Copy `roof-and-stack/stack-input.json` to a fresh folder as `project.json` and repeat the native Inspector check above at elevation 0. The 374×158 crop at (990, 119) identifies the saved east Ramp and explains why the stack disables editing. Removing the extra floor restores the Ramp.

## Independent checks on 7b51182b

Copy the Rust files in [r1d/probes](r1d/probes) into the same disposable package as the earlier probes. Use a fresh directory for `W` and put the published `cross/input.json` at `$W/inputs/cross/project.json`. With `W` exported, run [inputs.py](r1d/probes/inputs.py) once and run the release binary `oracle` there. It checks [2,304 directed walks, Cut and ten invalid files](r1d/probes/checks.txt). For the [allocation measurements](r1d/probes/costs.txt), use the [revision-specific check below](#replaying-the-allocation-comparison). For the old reader, build only `reader` against `e392587c` and put the row input and the oldrow, legacy and partial correction inputs under `$W/inputs/<name>/project.json`. Only partial contains painted finishes and must fail to open.

For the live unequal junction, put [unequal.py](r1d/probes/unequal.py) next to `cross.json` and use the saved [unequal project](r1b/unequal/saved.json) as `project.json` at elevation 0. Use the default release output path so the script can find the tour recorder. The [recorded heights and replay comparisons](r1d/probes/replay.txt) cover every arm.

## Independent checks on 26ccd580

Run [grid.rs](r1e/grid.rs) in the same disposable package with `D` set to an empty directory. The [results](r1e/geometry.txt) cover 576 exact joins, eight rotated stacks and four one-ended clipboard cases. From the repository root, export `CARGO_TARGET_DIR` with the absolute path of the release editor’s target directory and run `bash docs/reviews/evidence/2026-12-24-i326-shared-finishes/r1e/renderer.sh` to repeat the [112 wall checks and the open corner comparison](r1e/wall.txt).

Repeat the native Inspector check on fresh copies of `roof-and-stack/stack-input.json` with [saved.py](r1e/saved.py) at `--elevation 0` and [reactivate.py](r1e/reactivate.py) at `--elevation -7`. The [native checks](r1e/native.txt) cover both ends of the saved Ramp, removing the extra floor and undoing that removal.

### Replaying the allocation comparison

The map groups pairs by the smaller floor ID. Each bucket covers 32 IDs on `e6a65a16` and eight on `26ccd580`. The [baseline patch](r1e/old-audit.patch) changes only the old probe’s expectation from `x >> 3` to `x >> 5`. Without it, the [first mismatch](r1e/baseline.txt) stops the run before any measurements. The candidate keeps the original assertion.

Run this in Bash from the repository root with the pinned toolchain. The tag `checkpoint/i326-shared-finishes` preserves both commits.

```bash
set -euo pipefail
evidence=docs/reviews/evidence/2026-12-24-i326-shared-finishes
scratch=$(mktemp -d "$HOME/.cache/bdrpg/probe-326-audit.XXXXXX")
export CARGO_BUILD_JOBS=4
for rev in e6a65a16 26ccd580; do
    dir="$scratch/$rev"
    mkdir "$dir"
    git archive "$rev" | tar -x -C "$dir"
    cp "$evidence/r1d/probes/audit.rs" "$dir/examples/audit.rs"
    if [ "$rev" = e6a65a16 ]; then
        patch "$dir/examples/audit.rs" < "$evidence/r1e/old-audit.patch"
    fi
    (cd "$dir" && CARGO_TARGET_DIR="$dir/target" systemd-run --user --scope -q \
        -p MemoryMax=6G -p MemorySwapMax=0 -- cargo run --locked --offline --release -p bdrpg --example audit)
done
```

Each run must check 3,072 keys and 12,284 ranges, then print ten workloads. Compare the [recorded results](r1e/costs.txt) for the first painted erase. The baseline retained 316.57 MiB and the candidate retained 233.88 MiB against the 256 MiB budget.

## Undo history

On the same Linux i7-1185G7 with Rust 1.100.1, compare `e6a65a16` (before) with `9d83b351` (after). From the repository root run `bash docs/reviews/evidence/2026-12-24-i326-shared-finishes/r1c/budget.sh "$probe/src/bin"` for the disposable package above. This combines the counting allocator with the [map tab fixture](../2026-12-14-i49-tabs/sharing/own.rs). Use the same generated programs on both revisions. In the package run `cargo build --release --offline --bins`, then run each command below three times.

| Command in `target/release` | Eight dense 128² maps, 50 revisions each | Before (MiB) | After (MiB) |
|---|---|---:|---:|
| `./budget` | Erase alternate rows, no finishes, column-major IDs | 234.74 | 195.73 |
| `PAINTED=1 ./budget` | Same erase with 32,512 explicit Steps per map | 316.57 | 233.88 |
| `PAINTED=1 ./reopened` | Same erase after a record round trip | 316.57 | 234.68 |
| `PAINTED=1 ./budget` | Painted, row-major IDs | 158.70 | 137.30 |
| `PAINTED=1 ./reopened` | Painted, row-major IDs after a record round trip | 158.70 | 137.92 |
| `./history` | Alternate Ramp and Step along column 63 | 292.70 | 133.29 |

Each value was identical in all three runs. The [raw samples](r1c) give process RSS separately. The erase probe pins current buckets and removes fixed project overhead. The column probe measures the change in live allocations from the painted map. Both undo and redo all 50 edits. These workloads do not bound arbitrary strokes.

Run `cargo test --release --locked --offline -p bdrpg --example history_cost` for the 256 MiB check. It counts the current indexes too, so the result is an upper bound for these erases. It checks the full records after Undo and the edited map after Redo. The old index failed at 333,908,864 bytes.

In five [alternating runs](r1c/history-cost.txt) of `target/release/examples/history_cost 128 dense`, the median time to fill a 50-edit log rose from 3.316 ms (3.201–4.237) to 3.698 ms (3.594–3.913). A line across two bands retained 14,431 KiB per map, down from 18,401 KiB. These timings cover kernel edits only.

## Controls

On `9d83b351` the kernel, editor and clipboard tests pass. Each control changes one behavior in a clean archive with a fresh Cargo target. The mixed checkbox control ran on `deb0148b` with the same desktop source. The rest ran on `9d83b351`. The targeted tests must compile and fail their assertions (exit 101).

| Mutation | Check that failed |
|---|---|
| Skip the pair write in `Edit::PaintFinish` | Four `shared_finishes` cases, the mixed row, the grouped move, wide strokes and Fill |
| Use the highest joined floor at a corner | Four-way facet heights and support |
| Block vertical lifts above 250 mm in `Walk::obstruction` | The clear 2.55 m roof case |
| Ignore all triangle contacts | The 2476 mm body under the junction |
| Omit `SetFinish` on paste | The turn and mirror case and the Cut test with directed portals |
| Write the old tile flag from the Inspector | The wall on the stacked side |
| Omit implicit Steps from the Inspector | The mixed checkbox on the reopened row |
| Ignore cells when predicting changes | The exact-height repaint |
| Resolve a repaint before moving its neighbor | The drag that makes a stacked face unambiguous |
| Restore the old bucket size and index clone | Eight painted maps exceed the budget |
| Restore the old ramp diagnostics | The Inspector still reports several rises for two explicit Steps |

On `24c18671`, restoring the old calculation for either the horizontal position or the height independently failed the exact grid check. On `6b3a4e51`, the previous wall calculation and the previous Inspector each failed their respective tests. Two separate controls retained the old finish after a horizontal move or attached a Ramp when pasting a single endpoint. Both failed the corresponding identity check. All six controls compiled and failed their assertions.

Release builds from clean `92a3fdbf` and `9d83b351` ran under private Sway on Intel Iris Xe, Vulkan, Mesa 26.3.1. Both versions admitted every requested walk. At the middle of the row the supported base changed from 0 to 0.09375 m. At the native cross it changed from 0 to 0.15625 m. All four arms returned to that same height. Both synthetic projects preserved every floor ID and elevation. The separate light theme captures at scale 1.5 matched on repeated runs of each build. The input and video hashes, settings and exact revisions are in the pinned capture records.
