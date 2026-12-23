# #327: a key for every Preview control

Before is `master 5132b26`, after is `a66942f` on `i327-preview-shortcuts`, which has that master merged in. Both are release builds (`cargo build --release --locked`) from clean checkouts, hashed in `binaries.sha256` with the fixture map.

**Fixture:** `cargo run --release --example demo_project -- abbey` (Lantern Abbey): it has a Start, #288, and each run selects a second tile, #11, in Outliner.

**Display:** private headless Sway, pixman, no Xwayland, dark theme, software Vulkan (`host.txt`), at 1280×720 and 1366×768, each at scale 1 and 1.5. `seat.py` sends real compositor pointer and key events. Each run starts with an empty home folder. Stop and Teleport start without a key, so `by_key` and `by_button` give them K and T in a shortcut file; every other case uses the defaults.

**Run it:** `bash run.sh BIN_DIR ABBEY OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR` (it stops if a binary doesn't carry its commit), then `python3 compare.py OUT` (needs Pillow). `points.json` holds the click positions, and the Preview buttons are found by their fill. `screenshots.sha256` hashes the frames of the run recorded here.

## Same outcome by button and by key

`by_button` and `by_key` run the same nine steps after selecting #11. At all four sizes, every step ends on the same window (`comparison.txt`), so one column of states covers both. All 40 pairs match pixel for pixel. In the run before this one (`a99d43d`), steps 1 and 2 at 1280×720, scale 1.5, had one pixel at the edge of the status text off by 1 of 255. Over 15 runs of each case at that commit, counting the R2 reviewer's, the odd value appears in 4 key runs and no button run. The same keys give both values, so text rendering is the likely cause, but the runs don't prove it. `compare.py` lists such pixels and fails on anything larger.

| Step | Button | Key | State shown |
|---|---|---|---|
| 1 | Play | Space | playing, #288 North, r0 |
| 2 | Pause | Space | paused, #288 North, r0 |
| 3 | Teleport | T (set by the user) | paused, #11 North, r0 |
| 4 | Resume | Space | playing, #11 North, r0 |
| 5 | paint a floor on the map | (the same) | playing, r0, **Map edited** beside **Reload** |
| 6 | Reload | R | playing, #11 North, r1 |
| 7 | Stop | K (set by the user) | stopped |
| 8 | Play here | Shift+Space | playing, #11 North, r1 |
| 9 | Stop | K | stopped |

The old build, run by button, matches the new one outside the control rows in every step.

## Other cases

| Case | What it does | Result |
|---|---|---|
| `rebind`, all four sizes | Play, edit the map, give Reload the key J in **Edit → Shortcuts**, save, press R, then J | The button changes from **(R or /)** to **(J or /)**. R leaves the walk on r0 and J takes it to r1. The saved file says `Preview reload=J`. |
| `one_by_one`, both builds | Press Space, Shift+Space, / and R in a row, once from stopped and once from playing, on an unedited map | The old build ignores all four. In the new one, from stopped, Space plays and Shift+Space pauses. From playing, Space pauses and Shift+Space does nothing. / and R never have anything to reload. |
| `running` | Play, hold Shift+Up to run and press Space, then edit the map and press / and later R the same way | Space pauses. / takes the walk to r1, and after another edit R takes it to r2. The first build ignored all three (R1-1). |
| `typing` | Click **Find by ID**, type r, /, Space and k, press Esc, press Space | The field gets the text and Preview stays stopped. After Esc, Space plays. |
| `input_check`, both builds | With the walk running, paint a floor, drag with the middle button, Ctrl+wheel | Each changes the Map View, and both builds match outside the control rows. |

R also turned a copy before this change, so with nothing to reload it still does, and with no copy made the status line says "Copy or cut a selection first", as before.

**Mutations** (`mutate.py`, output in `mutations.txt`): 29 deliberate breakages of the shortcut and Preview code each fail a named test. At `a66942f` one of them, "Shift is ignored while stopped too", got through. `d6834dd` adds the assertion that catches it, and the four Shift breakages were rerun there; the other lines are from `a66942f`. Two checks now keep the keys away from an open palette, so removing only the first one changes nothing and is not in the list.

**Other desktop checks at `a66942f`:** `cargo fmt --check`; Clippy with `-D warnings`, default and `--features remote`; 464 tests, 470 with `remote`; `tools/verify-desktop.sh` exits 0. `d6834dd` changes only that test; formatting, both Clippy runs and both test runs pass there too.

**Earlier runs:** `94e0265` and `21baf65` against `master 13e4bbc`, before #338 merged, and `a99d43d` against `5132b26`. The published pictures come from the first and are pixel-identical to this run's.

**Not shown:** the light theme, macOS, a real keyboard layout where / needs Shift (a test covers its key event), a real GPU and the owner's desktop.
