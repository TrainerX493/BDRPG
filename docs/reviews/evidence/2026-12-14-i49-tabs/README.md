# Map tabs and inactive maps · #49

Compared clean master `730abe1a1a8ff09b553595e3ad5c47d4a5a4f5c8` with clean `df75ba7b7536b907322d1594bed17b97801ca966`. The combined correction tests and headless runs use `ff0954c5185c82d6681c07d223eb52311b4f64bc`, which differs from the candidate only in documentation.

Use the release editor, synthetic projects and a fresh configuration directory. Measurements used x86-64 Linux, Rust 1.100.1, Intel Iris Xe, Vulkan and Mesa 26.3.1. Limit heavy processes to 6 GiB with no swap. Do not run Cargo builds concurrently.

## Repeat the small-map checks

Build separate, clean release checkouts at the two revisions. Use the repository’s pinned toolchain and cached dependencies, with `CARGO_BUILD_JOBS=2` and one Cargo process at a time.

```sh
cargo build --manifest-path desktop/Cargo.toml --release --locked --offline
cargo build --release --locked --offline --example demo_project --example dense_project
```

Set `root` to the checkout and `kit` to this directory, both absolute. Use a new working directory. All projects here are disposable:

```sh
"$root/target/release/examples/demo_project" abbey
"$root/target/release/examples/dense_project" dense 128
python3 "$root/docs/reviews/evidence/2026-12-13-i28-map-heights/fixtures.py"
python3 "$kit/fixtures.py"
```

Use `bdrpg-editor` from each checkout’s `desktop/target/release`. Run from the directory above with `--size 1366x768 --map 1 --scale 1.5 --color-elevations on` unless noted. Use dark theme, default shortcuts, grid, generated walls and markers on, Links off. There is no seed, 3D view or simulation. The paired interactive frames come from the real application on an isolated headless Sway display. Input came through Wayland. The editor’s own `--capture` mode freezes input, so it supplies reproducible opening poses, not the frames after a click.


### What to look for

1. Start `tour` at `--elevation 4 --view 11.5,5.5,48`. Use Outliner to select Tile Space #127 at (11,5). Under Map List, double-click the next map, Terrace Court. In Outliner inspect #118 at (0,0). Repeat with Upper Walk and #100 at (6,3). Double-click Lantern Abbey, then reopen Outliner. Both versions remember #127. Master resets the view and paint level. Tabs restore the close-up and level 4. Clicking tabs 1, 2, 3 and 1 gives the same final screen. The other two tabs remember #118 and #100 and paint levels 0 and 2. The inspected object can be on a different elevation from the brush.
2. At 1×, open `tour` at the same camera. Middle-drag from (655,380) to (757,446) and wheel in around (646,412). Open maps 2, 3, 1 via Map List. On the candidate the view returns, shifted down only by half the new strip height. Master restores the default view instead.
3. Open `many` at 1× and elevation 0. Drag the divider beneath Project down 112 px. Double-click through maps 2–8. The last tab is visible. Scroll over the strip in both directions. At 1280×720, hover on map 8 for its full name, scroll all the way left, then click Lantern Abbey. The result matched reopening map 1 from the list.
4. At 1280×720 and 1.5×, open `tour` at `--elevation 0 --view 11.5,6.5,25`. Paint one Floor in the empty middle near (625,398). Open map 2, then close the **inactive** first tab with ×. Map 2 remains active. Reopening map 1 returns to revision 1; Edit → Undo returns to revision 0. **Unsaved** remains correct: a new ID stays retired even after Undo. No map was deleted or saved. Compare the old unsupported square with the new dot beside Unsaved.
5. Also check single-click inspection and opening a focused row with Enter. The UI harness tests these separately, including repeated object IDs, per-map histories, a hidden Outliner, map switches with Links on and both sidebars collapsed, and opening another project. Physical mouse and touchpad feel still need a person.

For frozen openings, add `--capture NAME.png` and compare the PNG and JSON. At 1366×768 use `tour` maps 1, 2 and 3 at 1× and 1.5×, respectively level 0 with camera 11.5,6.5,25; level −2 at 0.5,0.5,27; and level 2 at the default camera. At level 0, use `many` map 1 twice at 1× in dark and once at 1.5× in light, then `tour` map 1 at 1280×720 and 1.5× with camera 11.5,6.5,25. At 1366×768 also check the opening of (1) twice, its default view at level 0, `tour` map 2 at level 0 at 1.5×, and `many` map 8 at level 0 at 1×. The 15 opening pairs, including repeats, matched pixel for pixel across versions. The repeated poses matched both PNG and sidecar in the same build.

## Timing and control tests

Run the release binary with `dense --size 1366x768 --view 64,64,4 --bench pan`, then replace `pan` with `paint`. Alternate builds in ABBA order within each mode. These measurements are not a wall-brush benchmark.

| p95, ms | Master | Tabs |
|---|---:|---:|
| Pan | 1.83, 2.04 | 2.09, 1.93 |
| Dragging | 1.91, 2.37 | 2.04, 1.84 |
| All paint frames | 41.77, 42.05 | 41.99, 41.36 |
| Commit to view | 48.25, 58.56 | 55.07, 47.53 |

All 80 candidate edits completed. Synchronous commits still interrupt smooth frames. [Raw timings](measurements/timing.json) separate dragging from all frames. [Idle](measurements/idle.json) used the same project without the benchmark. With the cursor outside the canvas each run used 3 ticks on master or 4 on the candidate at 100 ticks per second over 3 seconds (about 1.0% vs 1.3% of one core).

In a separate disposable checkout of the combined source, apply the literal substitutions in [the tab controls](controls/tabs.json) together and run the recorded arguments. Five reversions broke six tests. Starting from a clean copy, apply [the graph control](controls/links.json) alone. Without clearing the previous graph, the empty map kept drawing both generated and authored links. The new assertion failed at line 180. Restoring the source passed all six. Three storage mutations and the two earlier review findings are covered in [the storage replay](sharing/).

## Memory and compile checks

The [project history benchmark](../../../HISTORY-COST.md) explains the bucket changes and their tradeoffs. The question for history is how much memory **the logs retain beyond the current maps**, not how much RAM the graphics driver maps into the process. Report both. A process delta is not a live allocation count.

### Headless editor session

Run from the root of each clean checkout. Use a different output directory per revision, with `kit` set as above.

```sh
work=$(mktemp -d)
export CARGO_TARGET_DIR="$work/target" TMPDIR="$work" CARGO_BUILD_JOBS=2
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
    bash "$kit/history/run.sh"
```

[History probe](history/probe.rs) appends to the existing counting allocator and fixture helpers. It visits every map, edits all of them through Session, then undoes and redoes all 50 steps per map. It checks the active revision and compiled links, compares each map with the intended geometry and verifies the original project bytes did not change. It replays the exact edits through Project to count current map, history, saved indices and active compile separately. The remaining session allocations must be smaller than another compiled map. All runs returned to zero live allocation after dropping the session.

[Paired traces](measurements/) cover clean master and the integrated source before its documentation update. In each of three alternating runs per revision, use `history_cost 128`, `history_cost 128 dense` and `compile_cost 128` from a separate locked offline release build of the examples. The [storage replays](sharing/) reproduce both rejected variants, their High findings, range checks, direct retention counts and fixes from the independent storage reviews.

### Native process

For each revision run the clean editor and a second release built with the [measurement-only patch](native/measurement-only.patch). The patch runs only on the exact synthetic dense fixtures and validates IDs, geometry, brush, revision and history before launching the ordinary UI. It exists only for this measurement. It is not linked into the shipping editor. The [native replay](native/) gives setup and run details.

The maps are filled 128² grids. Each cell has a north and a west wall. An edited project has 50 size-one horizontal Opening strokes on every map, each across 64 existing north sides. The operation on map 1 occurs first. The application returns to map 1, revision 50, with the Floor brush. No project is saved.

The raw process numbers below are the median of three settled Linux `VmRSS` samples, in MiB, after visiting each map and returning to map 1. The one-map run stays on map 1. This includes the current maps, editor, renderer, allocator retention, file-backed pages and history when present. The synthetic edited build prepares its history before graphics startup. The clean and edited cases are **different processes**. Do not treat their subtraction as history.


| Maps | Master, clean | Tabs, clean | Master, edited | Tabs, edited |
|---|---:|---:|---:|---:|
| 1 | 232.6 | 229.4 | 245.7 | 250.7 |
| 4 | 312.0 | 317.0 | 372.3 | 389.6 |
| 8 | 326.7 | 351.9 | 453.2 | 440.8 |

The 4- and 8-map **whole processes exceed 256 MiB**, even with no edits on master. [Native samples](measurements/native-rss.json) cover 142 confirmed frames, three process samples each. On three complete eight-map tours the edited master returned at 453.2/475.3/472.6 MiB and a fresh candidate at 453.9/447.9/448.8. Clean processes returned at 326.7/334.5/339.1 and 364.5/373.3/383.5. This short sequence justified a longer look.

### Eight clean tours

In two further builds we recorded live bytes from the editor’s counting allocator after each UI layout, along with the active map and link count. Each build made 64 switches, visiting maps 2–8 and then 1 eight times. The eight return images matched within each build. The [retention samples](measurements/revisits.json) include three process samples after every switch and a corresponding live count.

| MiB | Master | Tabs |
|---|---:|---:|
| Live Rust, range over 64 switches | 107.77–108.09 | 106.09–106.40 |
| RSS, first return | 365.7 | 366.1 |
| RSS, eighth return | 383.6 | 396.0 |
| RSS growth from return 1 to 8 | 17.9 | 30.0 |

The candidate had a real 12.4 MiB RSS premium at the last sample, but its live Rust count decreased by about 8 KiB from return 1 to 8. The RSS change was anonymous memory. The last three candidate returns all read 396.0 MiB. These observations are consistent with allocator or graphics high-water retention. They do not identify a particular allocator or rule out every leak. In the independent headless breakdown, the entire residual session after accounting for the current map data, project metadata, saved indices and the one active compiled map was 3,713 bytes after visiting eight clean maps, versus 4,211,488 bytes for the compiled map alone. Inactive tabs store only an ID, camera, level and inspected map ID. Object picks stay in the existing per-map selection store.
