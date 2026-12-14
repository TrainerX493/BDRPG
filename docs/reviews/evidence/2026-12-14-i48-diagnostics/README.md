# Find map problems

Clean base `4113d55d22b678cce79e9b80cc8481711ae172d4`, first review `2c6d23cca67926e9ebb7975fbc12730cc27c0a4f`, corrected `77fbe495c259ddc257e45d3b8cffc9423ed96845`. The kernel still decides clearance. The editor model orders the current rejection, start, link and standing problems. The desktop names and draws them.

## Replay

Use separate clean checkouts, the pinned Rust toolchain and cached dependencies. Run one Cargo job at a time with `CARGO_BUILD_JOBS=2`. In each checkout:

```sh
cargo build --manifest-path desktop/Cargo.toml --release --locked --offline
cargo build --release --locked --offline --example demo_project --example dense_project
```

Use a new scratch folder as the working directory. Run `demo_project abbey`, `dense_project dense 128`, then `python3 /path/to/fixtures.py`. The [generator](fixtures.py) writes new directories only. `checks` contains the five examples below. `repaired` shows the first four fixed. The last one starts valid and needs an attempted edit to produce a problem.

Launch the release `bdrpg-editor` with `checks --size 1366x768 --scale 1 --map 1 --elevation 0 --color-elevations on`. Replace the map, scale and view as indicated. The [native evidence](https://github.com/TrainerX493/BDRPG/tree/ee0bcba405897c21e34f3478641ea95d9c5c3122/branch-p2-i48-find-map-problems) includes executable and fixture hashes, opening poses and real interactive frames. These checks used isolated headless Sway, normal Wayland input, Intel Iris Xe, Vulkan and Mesa 26.3.1. Project bytes did not change.

1. **Lantern Abbey.** Six 1,799 mm doors block 12 directed paths for a 1,800 mm body. At 1.5×, right-click **Blocked #35 to #58** and inspect Door #2. Frame it. Now inspect the destination, Tile Space #58. Filter to **Blocked link**. Before the correction the regression selected the reverse path. The corrected editor keeps the forward row and shows #58. Turning on Links draws the graph. Hiding blocked-link markers keeps all 12 rows. Raising the doors to 1,800 mm clears them.
2. **Low catwalk**, `--view 2,0.5,90`, 1.5×. Choose **Inspect** and click the 2 badge at (497, 386) three times. The selection cycles from the blocked start on #101 to the standing problem on #101 and back. Tile Space #201 is overhead at elevation 7. The first and third frames matched. Select Tile Space #102 and choose **Set start here**. Revision 1 is playable but the standing problem remains. Raising #201 to elevation 8 clears both.
3. **Stair study**, `--view 3,1,64`. Select the violet marker at (528, 349) for the abstract stair #17 and amber at (784, 349) for the impossible flight #23. Enabling the first run and aligning the second clears both.
4. **Arrival hall**, `--view 1,0.5,90`. The corner marker has no target. Filtering to **Start** keeps the selected advice. Setting the start to Tile Space #11 clears the problem.
5. **Last wall**, `--view 0.5,0.5,90`. With Opening, try a new south side on Tile Space #1. The boundary IDs are exhausted. The refusal names that side at revision 0. Open the existing north wall instead. Its ID is reused and revision 1 clears the refusal.

The desktop capture switch freezes input. For the 17 opening comparisons, add `--capture NAME.png` on both sides, with dark theme, grid and generated walls on, colors on, default shortcuts, no simulation or seed. Capture maps 1–4 at both scales (1 and 1.5), the four repaired versions at 1×, map 1 at 1.5× again in dark and once in light, unmodified `abbey` at 1.5×, then maps 1 and 2 at 1280×720 at 1.5× and 1× respectively. The repeated Abbey case matched both PNG and sidecar exactly. The renderer, input fingerprint, scale, level and center matched across versions. Six 1366×768 cases at 1.5× lost 0.3125 logical point of view width; auto-fit Abbey zoom changed from 14.697265625 to 14.6875. The three published pairs use matched zoom. All 17 opening images and three interactive after images were byte-identical between reviews.

## Tests

`tools/verify.sh` passed (310 Rust test executions across debug and release, 39 workshop checks). Desktop formatting, debug and release Clippy with warnings denied, locked offline build and unmodified `tools/verify-desktop.sh` passed (59 desktop tests plus input and file-picker checks). The session and traversal totals, 48 and 29 per profile, are included above.

[Negative controls](controls.json) lists exact single-occurrence replacements and observed failures. From a disposable checkout at each indicated revision apply all substitutions of **one case**, run its suite, then restore the clean source before the next. Use `cargo test --locked --offline --test traversal` for kernel methods, `cargo test -p editor-model --locked --offline --test session` for the session and `cargo test --manifest-path desktop/Cargo.toml --release --locked --offline -- diagnos` for the desktop.

- First review: 12 single faults, 15 failed assertions. The additional model and filter tests run in the same suites.
- Correction: a missing gate, wrong stair classification and aliased portal ID failed independently. On the desktop, omitting only the generated link drawing changed the observed tuple from `(2, true, true)` to `(2, false, true)`. Retaining a stale row on a map switch failed separately. All nine desktop diagnosis tests failed against the grouped substitutions and passed after restoration. These deliberate checks are not a mutation score.

## Independent replays

Keep this directory outside the three checkouts. Set `kit` to its absolute path and `RUNS` to the absolute gallery directory. Produce one set of 17 opening PNGs with their same-stem JSON files from **each** checkout, using the commands above. Prefix the base filenames with `s7-`, the first review files with `s8f-`, and the corrected files with `s8b-`. The rest of the names can differ. Let the editor fit map 1. Use the listed views for maps 2–4.

In the first review checkout run `python3 "$kit/replay_r1.py" "$RUNS"`. It checks all 12 directed paths, repairs, refusal details and 34 opening pairs. The archived [R1 source](diagnostic_gallery_r1.rs) drops only an extra blank line at EOF. Appending one newline restores the original SHA-256 `9ca9f3976a157acd8a3f6a4743b45d64ecd9511702258d5445f58e982c809b3d`.

In the corrected checkout, run the four [fresh R1b checks](diagnostic_r1b.rs) from a scratch manifest. These distinguish obstruction and gate IDs, test parallel and reverse portals, exercise selection through filters and verify the other 34 opening pairs. The scratch test imports the editor without modifying it.

```sh
p=$(mktemp -d)
cp desktop/Cargo.lock "$kit/diagnostic_r1b.rs" "$p/"
sed -e "s|path = \"\.\.\"|path = \"$PWD\"|" \
    -e "s|path = \"\.\./crates/editor-model\"|path = \"$PWD/crates/editor-model\"|" \
    desktop/Cargo.toml > "$p/Cargo.toml"
printf '\n[[bin]]\nname = "review-r1b"\npath = "diagnostic_r1b.rs"\n' >> "$p/Cargo.toml"
export CHECKOUT="$PWD" RUNS BDRPG_DIRTY=unknown BDRPG_COMMIT=unknown
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
    cargo test --release --offline --locked --manifest-path "$p/Cargo.toml" \
    --target-dir "$PWD/desktop/target" --bin review-r1b -- \
    independent_r1b --nocapture --test-threads=1
```

## Timing

Run the two builds separately on the same host with `dense --size 1366x768 --view 64,64,4 --bench pan`, then with `--bench paint`. Each mode used base, candidate, candidate, base with no concurrent build and a 6 GiB process-group limit, swap disabled. These are ordinary default overlays, not a worst-case Links benchmark. [Samples](samples.json) include p50, p95, maxima, counts, release hashes and idle ticks.

| p95 (ms) | Base | Corrected |
|---|---|---|
| Pan | 2.17, 2.31 | 1.87, 2.24 |
| Drag | 2.47, 1.88 | 2.07, 1.87 |
| Commit to view | 53.65, 48.59 | 56.63, 50.02 |
| All paint frames | 41.92, 40.95 | 42.09, 41.25 |

Both candidate runs had 40 edits of 57 cells with no rejection or incomplete edit. Pan and drag stayed below 16.7 ms and commit below 100 ms. All-frame painting remains over 16.7 ms because of the [deferred synchronous release stall](https://github.com/TrainerX493/BDRPG/issues/28#issuecomment-7654200903). At rest on the same dense map, Linux process user plus system time over three seconds was 2 and 3 ticks before, 3 and 3 after, at 100 Hz. This is not evidence of a speedup.

## Physical pointer checklist

In fresh disposable copies at 1366×768 and 1280×720, try 1× and 1.5× with a mouse and a touchpad. Try the row menu and then the shared badge, verify the selection survives a matching filter, resize the Inspector, switch to a brush and drag across a marker. Pan with the middle button and zoom. Confirm a brush still paints, hidden markers cannot be picked, and only an actual edit changes the revision. These physical-device checks are separate from the native compositor runs.
