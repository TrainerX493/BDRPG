# T8 · Inspect a map

Build clean base `2be5c5193b8684795cdbf9f12b19fa7c8b350691` and candidate `557d24ffeddc772e6e5f51d477d23ab17acca469` separately:

```sh
cargo build --manifest-path desktop/Cargo.toml --release --locked --offline
cargo build --release --locked --offline --example demo_project --example dense_project
```

In a new directory, run the `demo_project` binary with `abbey` and `dense_project` with `dense 128`. Run [the T17 generator](../2026-12-13-i28-map-heights/fixtures.py) and then [gallery.py](gallery.py). Gallery contains three Tile Spaces, a door, an opening, a stair, a portal and a start. A level is 500 mm here. Courtyard, the second map, reuses T17’s data. [Capture records](https://github.com/TrainerX493/BDRPG/blob/98bd8a760340d6fde4a67cf38042b4ec3d3364aa/branch-p2-i47-inspect-map-objects/captures.json) contain the release and fixture hashes, poses, overlays and renderer.

## Native check

The two builds ran one at a time under headless Sway on Intel Iris Xe, Vulkan and Mesa 26.3.1. Only disposable examples were open. All their files retained the original bytes.

Launch with `abbey --size 1366x768 --scale 1.5 --map 1 --elevation 0 --color-elevations on`. Open Outliner and click the middle Tile Space at (11, 11). The gold outline, visible row and Inspector agree on #265 at (11, 11). Before this change the Outliner was disabled. For Gallery use `gallery --size 1366x768 --scale 1 --map 1 --elevation -2 --view 6,-3.5,75 --color-elevations on`.

- At 1×, click (635, 393) six times in the Map View. The selection runs through Tile Space #91, its Start, Tile Space #8, Stair #3, Portal #5, then #91 again. The first and last frames matched byte for byte. Revision 0 and Saved did not change. At 1.5× use (611, 412). The paint elevation stays at −2 even when inspecting #8 at elevation 4.
- At 1×, click (673, 394). Door #7 belongs to the west side of (6, −4), level −2, height −1 m. The Inspector shows the door and no start button. Click (711, 394) for Tile Space #2. Click **Frame selection**, then **Set start here**. Revision rose to 1. **Edit → Undo** returned to Revision 0 and exactly the same pixels as the framed view.
- Inspect #2 in Gallery, then choose **Map List → right-click Courtyard → Open**, then **Outliner → Tile Space #2**. Use the same route back and forth. Both side panels matched their first visit exactly on each map. Gallery kept (6, −4), level −2 at −1 m. Courtyard kept (−6, −6), level −2 at −6.4 m. This checks the selections, not the cameras. Two timed clicks had selected the row without opening the map, so this trace does not certify double-click timing.
- On `dense --size 1366x768 --scale 1 --map 1 --elevation 0 --view 127.5,127.5,24 --color-elevations on`, a click at (674, 396) revealed #16384, cell (127, 127), at the far end of the list. The app creates widgets only for visible rows.

The built-in `--capture OUT.png --theme dark` or `--theme light` froze input for the opening frames. The interactive views came from ordinary native windows under the same compositor with a virtual pointer. The Inspect toolbar can wrap differently without a change to world centre or zoom. Ten paired startup checks included 1280×720 at both scales and 1366×768 in both themes. The 1.5× repeat dark PNGs and sidecars matched byte for byte for each fixture and build. All startup poses matched between builds.

## Regression controls

Use the full locked, offline release tests in `desktop` and `cargo test --locked --offline -p editor-model --test session`. Each added test failed under a deliberate behavior change. The originals were restored before verification.

- The two session tests caught mutants that skipped the first start, added history for a repeated start or ignored a missing Tile Space. They check revision, undo, redo, save and reopen.
- Four picking tests rejected reversed height ties, matching a replacement boundary by its old ID, incorrect face ownership at the grid limit and ignoring a link’s second endpoint.
- The workspace tests caught default rather than map-specific heights, forgetting selections on a map-list round trip, stale selections on undo, ignoring the row menu target, never advancing the drill, skipping row reveal and accepting a start command for a different map. Omitting the canvas refresh brought back a stale start selection after undo.
- In `bfd7faf`, a switch to a shorter object shrank the Inspector and hid actions and link destinations. The revised cycle test failed on the original 109-point initial panel. At the default 150 points and after extending the divider, it checks visible text and button bounds, not just widget existence.

## Timing

Run the built-in `--bench pan` and `--bench paint` separately with `dense --size 1366x768 --view 64,64,4` and default overlays. The editor starts in Map List. These do not time Outliner picking. Each mode ran base, candidate, candidate, base with a 6 GiB cap, swap disabled, no concurrent builds. [Raw p95, p50, maxima and sample counts](samples.json).

| p95 (ms) | Base | Candidate |
|---|---|---|
| Pan | 1.81, 2.01 | 2.04, 1.84 |
| Drag | 1.97, 1.93 | 1.83, 2.24 |
| Commit to view | 48.05, 47.23 | 48.24, 58.43 |
| All paint frames | 41.86, 42.04 | 41.76, 41.26 |

One commit run was slower. Both stayed below 100 ms. Pan and drag met 16.7 ms. The [deferred synchronous release stall](https://github.com/TrainerX493/BDRPG/issues/28#issuecomment-7654200903) still puts all paint frames above that target. With no input for three seconds the same dense map took one process tick in Map List on base, three in Map List on the candidate and three with the final Outliner row selected (100 Hz clock, 0.33–1.00% of one core). These short samples do not establish a speed change.

## Real pointer checklist

Use a fresh copy of the example. At 1366×768 and 1280×720, try both 1× and 1.5× with a mouse and touchpad.

1. Open **Outliner**, click the same Gallery spot repeatedly and check the selected row, gold outline and Inspector together. Pan and zoom, then frame a row from its context menu.
2. Drag the divider below the Inspector. Switch among a Tile Space, Start, a link and a Door. The divider should stay put. Confirm **Set start here** appears for an editable Tile Space, not a Door.
3. Inspect a Tile Space on each map, then switch back. Changing maps must not move the start. Move it explicitly and undo once.
4. Check that a brush or Quick Tool Palette choice returns to painting, but dismissing the palette leaves Inspect active. If an edit removes an inspected object, its row and selection must disappear.

These physical-device checks are separate from the recorded headless compositor sessions.
