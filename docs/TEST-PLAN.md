# Test plan

The first playable slice has Rust tests for passage joins and forward/backward travel. The table describes the full prototype targets. Use original fixtures and record the revision, environment, command or manual steps, and observed result.

| Case | Check | Expected |
|---|---|---|
| T1 | Apply successive default rotations and wrap | G alternates two four-direction sets offset by 45°. Two presses restore the original set. This check covers the legacy workshop brushes. Exercise native lattice directions separately. |
| T2 | Compile open neighbors then insert a wall or door | Open neighbors connect. A wall blocks. A door follows its gate rule. |
| T3 (legacy passage) | Meet two open ends at a 45° change in direction. Try equal heights, the chosen step limit, and one elevation increment above it. | Equal heights auto-join level. At the limit, steps appear and allow travel both ways. Above the limit, the ends stay separate unless explicitly connected. |
| T4 | Walk underneath an upper surface and take the stair | Stacked surfaces stay distinct. The stair leads to the authored upper anchor. In Preview, check that the [treads meet](reviews/evidence/2026-12-14-i28-stair-risers/) and the sides remain open. |
| T5 | Draw then erase an element | Map overlay, geometry and graph reflect the same revision. |
| T6 | Save, reload and compile fixture | IDs, heading and elevation survive. Derived behavior matches. Invalid references produce diagnostics. |
| T7 (workshop movement reference) | Press forward through the angled join, attempt a blocked route, then inspect the sign | Forward follows the passage without a turn input. With a wall ahead and a side exit open, position and facing stay fixed. No turn prompt appears. Text displays on interaction. Camera smoothing does not change the committed anchor. |
| T8 | Inspect stacked Tile Spaces, a door and a stair from the Outliner and Map View. Repeat a click, frame the selection, move the start, undo, change maps and return. Remove a selected item by editing and by undo. | The row, highlight and Inspector agree on ID, cell, elevation and metres. Picking never paints. Start moves in one undo step. Each map remembers its own selection, separate from the Map List row. Removed items leave no stale selection. |
| T9 | Exercise obstruction modes when implemented | Eligible objects fade, sphere cast adjusts camera position, and visual behavior preserves collision. |
| T10 | Compare deletion, heading requests and compiled connections with the reference models. Run heading and connection fixtures and the small generated Rust comparison in `tools/verify.sh`. Use the Bend examples for the optional full comparison. | Record agreement, named disagreements from mutations, runtimes and the scope of the evaluated cases. |
| T11 | Draw and erase with square brushes, lines, rectangles and Ctrl-lock. Fill across an opening, wall or door, from disconnected floors and from enclosed or leaking empty space. Repeat at stacked elevations and run `bdrpg-editor --bench fill` on the filled 128² fixture. | Each shape and fill is one undo step. Wall rectangles paint only their perimeter. A door preview and drag target just the pressed side at every size and shape. Separate clicks may place adjacent doors. Fill respects the mode and active elevation, and a leaking fill leaves the revision intact. The dense fill reaches the view within 100 ms p95. |
| T12 | Open an empty map, a small room and a dense 128² map at 1280×720, 1366×768 and maximized, at scales 1 and 1.5. Zoom over a landmark, pan, then frame the map. | About 32 cells span the initial drawing area regardless of contents. Zoom keeps the landmark under the cursor. Only explicit framing fits the floors. |
| T13 | [Capture the native workspace](agents/z-stack.md#capturing) twice from one build and fixture. Compare against an ordinary launch, vary elevation, view, size, scale, theme and the View switches, and try to reuse a name. | Each matching pair has identical PNG and JSON bytes. The first view matches the ordinary workspace at the same settings. The sidecar describes the drawn frame. Hiding generated walls leaves painted sides visible. No project writes or overwritten output. |
| T17 | Stack floors above and below an active floor and across a gap. Toggle View → Color by elevation, change elevation, frame the map, paint, erase, undo and save. Repeat captures with the flag omitted, on and off. | Only immediate neighbors show faintly by default. Coloring includes distant floors. The active floor wins, then the nearest, lower on a tie. Paint and erase previews remain distinct. Only active floors determine framing and edits. Other elevations and their boundaries survive. The sidecar records the switch. |
| T18 | Open maps by double-click and Enter. Change the view, elevation and Outliner selection on each. Switch with Links enabled and both sidebars hidden. Scroll, close an inactive tab, reopen its map and change projects. Measure 1, 4 and 8 dense 128² maps before and after 50 edits per map. | A single click inspects without opening. Tabs restore their own state even with repeated IDs. Only the active map retains compiled and drawing data. Closing a tab preserves edits and undo. Opening another project clears the tabs. Report native RSS separately from retained history and check the latter against 256 MiB without shortening undo. |

Run legacy brush, auto-step and bend-follow cases against the workshop. For native P1 exercise T2, T5 and T6 on cardinal records. Before P3 movement, test an obstructed upper walkway, a clear bridge, supported and unsupported steps and a geometrically clear but runtime-locked passage. For P4 test exact vector multiples, reflection, reversal, quarter-turns, endpoint snapping and residual loop offsets, including cases requiring multiple alignment pieces. T8–T9 follow applicable UI slices. Record T10 independently as a feasibility outcome.

## Ordinary graded floors

- Type an exact height and click without pressing Enter. Check Floor and Fill against Enter controls, invalid and out-of-range drafts, split and batched inputs, the visible grid coordinates, revision and undo. Before pressing Enter, also try 5.6 then Up and −1.3 then Down. The next click should apply 5.7 and −1.4 respectively. Check both bounds and invalid text. Repeat at both desktop scales.
- While typing 3.1, press Up and replace the whole value with 6.0. Reverse that order. Confirm the first press paints 6.0 and 6.1 respectively whether the events share an update or not. Include Down, partial edits across a carry, text and paste, both scales and an empty center enclosed at −0.6 for Fill. From the focused 0.0 field, press Down and type 1 without reselecting; paint 1.0. From 9.9, press Up, Backspace and 4; paint 10.4. Preserve the direction of a reversed selection when the sign or digit count changes. In a focused 3.1 draft, Up then Tab must accept 3.2, and Tab then Up must leave 3.1. Replace the draft before Tab and repeat with Shift+Tab; check focus, invalid text and the first canvas press.
- Compare tangent and positive-overlap roof cases in both directions, after translation and near signed coordinate limits. Keep existing flights clear at their departure, arrival and interior. Distinguish a blocked lower route from a separated underpass. Compare standing, arrival and the next walk where a smooth profile meets a flat floor. Include a chain of disagreements, a clear boundary, a portal, and a flight touching the affected stop. Keep a wholly ungraded control.
- On the same straight 0 → 0.6 → 1.2 approach, compare both finishes from the same eye position. Check the actual floor and both wall crests in profile as well as the image. Check both wall contacts from oblique angles, uphill and downhill. Smooth must show both floor colors on one plane, with no intervening flat or false riser. Stepped must retain treads and closed fronts. Keep openings, stacked passages and old maps unchanged.
- On the northbound approach, check where the inside wall joins its finish. Compare the shared texture row, adjacent rows and their mirror before filtering to window pixels. Keep the inclined cutoff, exterior and underside controls.
- With default dimensions the authored centers are at 0, 150 and 300 mm. The supported bases on the continuous incline are at 18.75, 168.75 and 300 mm. Check stand, move, pause, turn, reverse, side entry, toe and crest in the live and scripted poses. Test a roof that just clears and one a millimeter lower.
- Keep unmarked, unknown and mixed graded sources out of the in-place writer. Refuse an occupied Create copy or Save As destination. If the chosen path plus the manifest filename is too long, fail before publication.
- Paint adjacent 0, 0.6 and 1.2. Select and frame the middle Tile Space and test Start. Check undo and redo, exact occupancy on a stack, negative heights, both edit bounds and color-only rounding.
- Compare step and Smooth uphill profiles from the same approach. Stop, wait and turn on the middle tile, then step again and reverse. Check roofs, walls, doors, ambiguous stacks, malformed inputs and odd physical dimensions. Do not substitute another link or force a permission check after a physical refusal.
- From a synthetic whole-level source, create a separate new-format project, reopen it, check IDs, heights, metadata and preferences and compare the original bytes. Refuse an occupied target without replacement. Compare the original Culvert Crossing and Lantern Abbey routes, and inspect real editor interactions at 1× and 1.5×.
- Save twice inside the marked v3 copy without opening a folder form, then reopen and Save again. Undo all graded edits and confirm in-place Save still writes v3. Check selection, IDs, undo/redo, dirtiness and the unchanged original bytes. Open a second session on the copy and Save a newer edit; the stale session must refuse without overwriting the newer bytes or dropping its own edits. A deliberate fresh open establishes a new baseline. Distinguish a visible publication with a sync warning from a refusal.

## Live preview · #86

On a disposable Lantern Abbey, compare the same editor size, scale, map and overlays before and after. Play from Start #288. Back up into a refusal. Five forward steps pass through the door to #219 and climb to #173. Turn left, pause, try a step, resume and stop. Check the first-person view, gold marker, heading, revision and unchanged Inspector. Repeat from an inspected Tile Space with Play here. Confirm that neither the authored Start, project bytes nor undo history changed. Keep a short native recording and trace separate from the scripted tour below.

Test missing and blocked starts, standing clearance at the requested tile, ambiguous routes, permission after physical checks, mid-motion pause, remapped keys, switching projects or maps and accepted versus rejected edits. A different revision ends play. An invalid launch must not silently try a different tile.

For [#92](reviews/evidence/2026-12-14-i92-contact/README.md), back into the exterior at #288 and try to advance into Wall 7 at #171. Only the camera should lean toward the wall and return. Check the marker, heading, Tile Space and revision, then walk away. A low door, denied access or missing route without a wall must not trigger the cue. Pause, focus loss, Stop and the next legal action must clear it.

For [blocked-step hints](reviews/evidence/2026-12-14-i28-step-reasons/README.md), compare Back at #288 (south, not north), Wall #7 at #171 and low Door #1 at #242. A permission refusal or ambiguous route must not blame a wall. Hover a long ID to read both the full reason and the controls. Walk away and check that the warning clears.

For [Preview movement speed](reviews/evidence/2026-12-14-i28-preview-speed/README.md), walk from #288 to #219 at 0.5×, 1× and 1.5×. Compare settled views against the original 1× walk. Check flat steps and stair timing separately from turns, wall nudges and the scripted tour. A speed change must not retime a step in progress.

For [Run in Preview](reviews/evidence/2026-12-14-i28-preview-run/README.md), compare holding Shift+Up from #288 with seven ordinary steps and one refusal at #127. Check every destination, stair timing, the final wall nudge and a remapped shortcut. Release, Pause, a turn, a menu, loss of focus or a map switch must not leave another step pending.

For [looking left and right](reviews/evidence/2026-12-14-i28-preview-look/README.md), drag across the live view at Lantern Abbey #242 and release outside the image. The view should turn by up to 60° each way and return to the same frame. Check that a click and a vertical drag have no effect and that leaving the window, losing focus, Esc and Pause cancel the look. Verify the next northward step, heading, marker, revision and saved bytes.

## Scripted preview evidence · #22

Run the [scripted motion check](agents/z-stack.md#scripted-motion) on an unedited Lantern Abbey fixture. The two runs have identical 82-line traces and a stable dock. Frame 27 shows access denied with the actor still on #242, frame 36 reaches #219 through the door, frame 54 reaches the upper landing #173 by stairs, and frame 81 reports no connection from #127. Inspect the video against the trace. Check a low doorway independently: it reports obstruction before runtime permission. Confirm the project bytes remain unchanged, existing output is refused and ordinary stills look the same without a tour. The capture does not establish interactive input, real-time performance or support for arbitrary geometry.

## 2026-12-02 session evidence

The workspace provided no usable Git revision. Git 2.56.0 found no repository metadata in the read-only .git directory. The host was Omarchy Linux x86_64. Rust 1.100.1 and Cargo 1.100.1 were installed in a temporary rustup toolchain with native and wasm32-unknown-unknown targets. Node 26.14.0 and Python 3 were available. pkg-config found X11, Wayland client, Vulkan, ALSA, libudev and XCB render/shape/xfixes. These package checks do not establish renderer operation.

On this host the following environment selected the existing toolchain. Other installations can use their normal Cargo PATH.

```sh
export CARGO_HOME=/tmp/bdrpg-cargo
export RUSTUP_HOME=/tmp/bdrpg-rustup
export PATH="$CARGO_HOME/bin:$PATH"
```

| Execution | Observed result and scope |
|---|---|
| Original package, `cargo test --workspace --locked --offline` | Both original passage tests passed before changes. |
| `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` | 12 Rust tests passed, including the two passage regressions. No Rust doc tests are defined. |
| Cardinal graph property test | Enumerated 16 occupancy masks × 81 edge assignments on a 2 × 2 grid, checked expected directed links, valid endpoints and independence of floor insertion order. Assignments on absent cells can describe equivalent maps. |
| Heading and elevation tests | All 256 byte values for strict heading parsing, both brush sets, workshop vectors, signed normalization including i32 extrema, canonical edges near coordinate limits and every i16 elevation round-trip through meters. |
| Same revision, T2/T5 | Changed the archive's door from its opposite face to a wall, then opened it. Checked the plan edge, solid blocks, both graph directions, permitted/blocked playtest, prior preview isolation and undo/redo. Measured geometry was tested in memory. |
| T4, T6 subsets | Stacked cells stayed separate. An explicit directed stair granted access. Canonical authored records rebuilt the same maps and links. Invalid references and duplicate IDs were rejected. Later, [Culvert Crossing](reviews/evidence/2026-12-14-bridge-route/README.md) kept both IDs and elevations through save and reload. The recorded walk passed under the bridge at #35, climbed from #39 to #119 and crossed above at #135. A low deck stopped the walker at #34 before permission. |
| Rust deletion and transactions | Compared erase on 1,000 seeded random graphs, including absent IDs, self-links and repeated links, with `erase` restated as an exact multiset (#26; this replaced a test of 54 hand-picked cases). Tested preservation of unrelated data, cleanup of incident links, rejected batch rollback and redo branching. |
| `cargo run --example walk -- archive 2 4 5 1` | Crossed door 1→2, walked through 4 and 5 and returned by portal 5→1. Requesting `archive 5` from the start returned exit 1 with a missing-connection diagnostic. The cardinal fixture walked 10→20→30→40. |
| `cargo build --workspace --locked --offline --release`, `python3 editor/build.py`, `node tests/workshop.mjs` | Native release build and Wasm packaging succeeded. All six JSON cases exercised the payload in the rebuilt HTML. Browser UI inspection was blocked by the local-file URL policy. |
| `cargo check --manifest-path spikes/desktop/Cargo.toml` | Registry DNS failed before fetching Bevy. No native window run or pointer test. Repeat with `cargo run --manifest-path spikes/desktop/Cargo.toml` and click the probe button on a host with dependencies. |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Components absent. The user-local rustup component download also failed at DNS. Formatting and Clippy remain unchecked. |
| `bend verification/PROOF.bend --verdict` | Exit 127, executable missing. No checked proof, backend, differential result or Rust/Bend integration. |

Use the locked root workspace for compilation and regression checks. Run the desktop probe independently until its dependencies resolve and the window is verified. Run the checker separately and inspect its verdict before recording any formal guarantee.

The final all-target Cargo check passed with compiler warnings denied. The same 12 Rust tests also passed under the release profile. Node syntax checks passed for the three existing editor scripts. Local file links in the top-level project documentation resolved.

### Session file inventory

| Area | Files |
|---|---|
| Rust kernel | src/lib.rs, src/spatial.rs, src/dungeon.rs, src/navigation.rs, src/records.rs |
| Runnable examples and fixtures | examples/walk.rs, fixtures/cardinal.rs, fixtures/door_and_shortcut.rs |
| Tests and formal experiment | tests/kernel.rs, tests/workshop.mjs, verification/passage-cases.json, verification/PROOF.bend |
| Desktop feasibility | spikes/desktop/Cargo.toml, spikes/desktop/src/main.rs, .gitignore |
| Documentation | README.md, CHANGELOG.md, docs/ROADMAP.md, docs/DATA-MODEL.md, docs/ARCHITECTURE.md, docs/DESIGN-DECISIONS.md, docs/FORMAL-VERIFICATION.md, docs/TEST-PLAN.md |
| Rebuilt output | target/Passage Workshop.html and native/Wasm Cargo build artifacts |

### Native save follow-up on baseline 85ed879

Git now exposes the initialized master branch and baseline commit. The session sees the Git metadata mount as read-only. Fetching the pinned desktop manifest still failed at crates.io DNS, and adding the user-local rustfmt and Clippy components failed at the Rust distribution host. Bend 2 was absent.

The native file writer passed three filesystem regressions in tests/storage.rs. They cover partial encoder output followed by failure and retry, a failed rename, and two concurrent writers. All 15 root tests passed with compiler warnings denied. The locked offline all-target Wasm compilation check passed. These are file-publication tests with synthetic payloads. The archive's JSON disk round trip and a Bend verdict are still pending.

### Independent foundation review · 2026-12-03

Reviewed the working tree based on 85ed879, including pending native storage changes. A second reviewer independently inspected the kernel, atomic writer, packaged workshop, desktop probe and verification evidence.

| Check | Observed result after fixes |
|---|---|
| Native kernel and filesystem tests | All 17 tests passed in debug and release. The boundary-ID index releases IDs on opening or erasing a boundary. Saving to a symlink returns a pre-replacement error and preserves both the link and target. The directory case now exercises destination validation before rename. |
| Packaged Wasm movement | Eight tests passed, including movement before the first reset and stable blocked-join diagnostics under both orderings of candidate pieces. A compatible closed endpoint takes precedence over an out-of-range height when no legal join exists. |
| Workshop UI handlers | Two Node tests ran the bundled handlers with DOM/canvas stubs. Reloading the same file, overlapping file selections, clipped-sheet placement and legacy diagonal import passed. |
| Packaging with a custom Cargo target | A clean copy using an external target directory produced HTML containing the exact Wasm bytes reported by Cargo. The previous builder failed to locate them. |
| Code quality | Root and desktop rustfmt checks and strict offline Clippy checks passed. Root all-target Wasm compilation passed with compiler warnings denied. |
| Desktop | Locked offline Bevy/egui check and native executable build passed. Starting the probe exited 101 with Wayland NoCompositor before window creation. Pointer interaction remains unverified. |
| Bend | The verdict command exited 127 because the checker was absent. Zero checked proofs. |
| Boundary load cost | One optimized native run loaded 16,384 distinct north boundaries in approximately 511 ms before the index and 9 ms afterwards. The supplied batch used 128 cells per row. Timings illustrate this machine and input. |

The open stacked-floor clearance case and legacy turn semantics are recorded in ARCHITECTURE.md. Whole-map snapshots still scale with map size for each retained undo revision. [HISTORY-COST.md](HISTORY-COST.md) records the measurements and the owner's 256 MiB budget for switching to structural sharing.

Behavioral changes are in src/lib.rs, src/dungeon.rs, src/storage.rs and editor/{app.js,painter.js,build.py}. Regressions are in tests/{kernel.rs,storage.rs,workshop.mjs,workshop-ui.mjs}. Rustfmt also normalized existing Rust examples, fixtures and kernel modules.

## Cardinal project v1 checkpoint · 2026-12-04

The locked offline native suite passed 24 tests: 2 passage, 11 kernel, 7 project and 4 atomic storage. Rustfmt, strict all-target native Clippy, the native all-target build and the Wasm all-target check passed. The rebuilt workshop passed 4 packaged handler tests and 8 Wasm cases. Its handler tests use a simulated DOM.

Separate native CLI processes created a new project and reopened each map. Observed routes were 10→20→30→40 in Cardinal and 1→2→4→5→1 in Archive. A direct step from 1 to 5 was rejected. The manifest digest was unchanged after exploration. The checked-in v1 sample also exercises a directed stair and return portal.

The independent reviewer reproduced an indefinite FIFO open and identified a missing compatibility test based on fixed input. Corrections restrict opening to regular manifests and add a hand-authored v1 fixture. Reinspection passed, including a FIFO with no writer, a symlink, the fixed sample and normalization of positional input. The Bend verdict command exited 127 because the Bend 2 executable was unavailable. Zero formal proofs were checked.

## Stage 1 stabilization · 2026-12-05

Branch `stabilize/p1-checkpoint-recovery` from `origin/checkpoint/audit-traversal-20261205` (`83a209d`) plus the recovered uncommitted work. The previous `/tmp` toolchain was gone; Rust 1.100.1 with rustfmt, Clippy and wasm32 was installed user-local (`CARGO_HOME=$HOME/.cache/bdrpg/cargo`, `RUSTUP_HOME=$HOME/.cache/bdrpg/rustup`), not on the default PATH.

| Execution | Observed result |
|---|---|
| `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` and `--release` | Before corrections 39 passed; after R1–R1d corrections 48 passed (2 lib, 11 kernel, 4 layout, 1 movement_routes, 10 project, 4 storage, 4 structural_history, 12 traversal). |
| `cargo fmt --all -- --check`, strict Clippy, Wasm all-target check | rustfmt initially failed on 9 files and was applied; all three pass. |
| `python3 editor/build.py`, `node tests/workshop.mjs`, `node tests/workshop-ui.mjs` | Built; 13 Wasm + 10 handler Node tests pass (simulated DOM). |
| `walk` example: cardinal, archive, blocked archive 5, create + project | Same routes as 2026-12-04; blocked request exits 1; existing directory refused. |
| Desktop probe `cargo build --locked`, then run for 20 s | Built in 3 min 34 s. Bevy selected Vulkan on Intel Iris Xe (Mesa 26.3.1) and created the window. [Screenshot](reviews/evidence/2026-12-05-desktop-probe-window.png) shows the egui panel with "Clicks: 0". Pointer input was not exercised; click the button and confirm the counter increments. |
| Bend | No `bend` executable. Zero proofs checked. |
| Independent review R1, reinspection R1b | R1 CHANGES REQUIRED (5 Medium); R1b PASS WITH FOLLOW-UPS (N1 Medium, fixed); R1c PASS WITH FOLLOW-UPS (N1 confirmed, F1 Medium fixed); R1d PASS WITH FOLLOW-UPS (Low only, corrected). See the [R1 summary](reviews/R1.md). |

## Bend 2 verdict and Rust parity · 2026-12-06

Bend 2.0.40 (`624dd9f`) with Lean 4.34.0 ran `bend verification/PROOF.bend --verdict` on the development host: ALL PROOFS CHECK, exit 0, for all five deletion laws. Eight negative controls each failed as expected. Independent review RB reproduced the verdict from a clean kernel build. Commands, trust findings and scope are in [FORMAL-VERIFICATION](FORMAL-VERIFICATION.md#checker-verdict); logs are in [evidence](reviews/evidence/2026-12-06-bend2-verdict/).

T10 feasibility result (#3): `cargo run --example bend_parity` ran the 54 shared deletion cases through real erase commands and, as a `bend` subprocess, through the model. All 216 membership queries agreed in 20 runs with identical output, at a median of 264 ms per Bend run. Thirteen controls each produced the failure they target, including planted disagreements in the model and in the ID mapping and an empty fixture. Scope: three node IDs, one Portal transition and one erase; this is empirical evidence, not a proof about Rust. Encoding, ID mapping, Gate statements and the owner's Gate step 5 decision (deep laws first, #26) are in [FORMAL-VERIFICATION](FORMAL-VERIFICATION.md#rustbend-parity); logs are in [evidence](reviews/evidence/2026-12-06-bend-parity/).

## Deep deletion laws · 2026-12-07

#26: `bend verification/PROOF.bend --verdict` printed ALL PROOFS CHECK for reference integrity and exact effect over every graph of the reference model, proven by induction, and for nine laws that, as FORMAL-VERIFICATION argues, fix what `same`, `node_of`, `link_of` and `wellformed` mean on every graph; the remaining helpers appear in no law and matter only through those functions and `erase`. `cargo run --example bend_parity -- 5000 3` compared the kernel's `Erase` with the model's `erase` on 5,000 seeded random graphs: all agreed, in 3 runs with identical output. Controls each failed where they should: `erase` mutations, a `?TODO`, an `@unsafe` proof, weakened helpers, and two Rust `Erase` mutations. Scope: up to 6 floors three cells apart, Portal transitions only, IDs below 5,000; this is empirical evidence about Rust, not a proof. Details are in [FORMAL-VERIFICATION](FORMAL-VERIFICATION.md#checker-verdict); logs are in [evidence](reviews/evidence/2026-12-07-deep-deletion-laws/).

## Native editor acceptance

[Owner testing, December 12](https://github.com/TrainerX493/BDRPG/issues/28#issuecomment-7654200903) covers the interactions tried on the initial S1–S4 and folder picker build. The owner accepted floor painting and erasing, brush shapes, wall and door placement, fill modes, panel resizing and collapsing, project and map management, folder dialogs, saving and reopening, undo and redo. This does not cover later changes, every modifier sequence or failure path.

For #45, rebind Wall to Ctrl+Shift+Y after verifying that Ctrl+Y conflicts with Alternate redo. Restart and check both the old and new keys. Type brush keys during rename and in a dialog. Check that a quick Ctrl+O opens the folder picker and that changing tools cancels a pending stroke. Keep the shortcut file outside the project. Check that typing an AltGr character and another letter does not select or delete the field. Send a map press, drag, Esc or Undo, and release in one update. Repeat with rebound Undo and Redo and with the release in a later update. Keep both history branches and the saved map intact. Pick Erase in Brushes immediately after a map click. Only a fresh press may erase. Start with Erase, click Floor and immediately click an occupied tile in the same update. Repeat with only the button release and map click together. Neither may erase. Bind Undo to 1, press 1, hold Shift, release 1 as !, then release Shift. Redo and start a drag. The next 1 must cancel the drag without changing either history branch.

For #50, open the palette at all four corners of the Map View and with its assigned key. Verify the active tool, the rebound tooltip and the Brushes highlight after choosing a tool. Press Esc as the pointer releases, or click just outside the grid and move over Erase or Exterior walls in the same update. The tool, revision and Redo must not change. A fresh deliberate click must still work. Hold Erase over a floor, then press P and Save and release the pointer in one update. The saved map and the open map must still match. Repeat with Undo and with a release in a later update. Drag away from Erase and back or hold it for a second, then release and click Wall in the same update. The rejected gesture must not select Erase. Test a click just before and just after a drag with P and Undo or Redo. The drag must cancel without navigating history. Interrupt a held right button with Esc or focus loss, release it in a later update, then right-click again. Only the fresh click should open the palette. Batch the canceled release with the next right-button press. Wait for a real release before showing the palette. Open Edit, move into the map, then press the palette shortcut. Only the palette should stay open. Click on the map and move onto the former Undo or Redo button before redraw. A dismissal must leave the saved map and both history directions intact. Reopen Edit and try Undo deliberately.

For #48, compare a 1,799 mm door with a 1,800 mm body, then raise the door to 1,800 mm. Verify both blocked directions name the right door and then disappear. Check an unmarked stair, an impossible marked run, a low ceiling, a missing or obstructed start and a rejected edit that makes no revision. Inspect related IDs from rows and markers, cycle overlapping markers and hide each overlay. The affected row must clear on correction. Moving a blocked start alone must leave the standing obstruction.

## P2 tracer bullet · 2026-12-10

#38: `crates/editor-model` tests cover one transaction per stroke, overlapping and revisited cells, a side-joined diagonal drag, erasing at one elevation, cancel and no-op strokes (including undo and redo during a drag), unsaved tracking across save, undo and redo, a refused stroke when floor IDs run out, and a byte-identical save, reopen and save. Each test failed under a mutation of the behaviour it protects. `bdrpg-editor --bench pan|paint` on a filled 128² map (release, Intel Iris Xe, Mesa 26.3.1, vsync off, 6 runs, load 1.5–2.6): pan frame p95 3.99 ms (3.79–4.20), paint frame p95 while dragging 3.70 ms (3.58–3.86), commit-to-view p95 51.59 ms (50.41–54.29), idle CPU 0.4–0.5 % of a core; the stroke-release frame took 45–70 ms. The independent review reproduced them at load 5.4–6.8. Touchpad zoom and monitor scale 1.5 remain separate checks.

#40: session tests cover walls, doors, openings and Clear keeping one boundary ID from either face; an opening suppressing the generated wall and Clear restoring it through undo, redo and reopen; one record per face beside floors at another level; the exterior-wall toggle as one undo step; a drag starting at the corner nearest the press, stepping only when the pointer is clearly nearer the next corner, staying put when the pointer wobbles at a cell centre, and painting each side once when it doubles back; no gap in IDs when a drag drops its pressed side; and a refused stroke named in a plain sentence. Each test failed under a mutation of the behaviour it protects. On the filled 128² map, wall strokes reach the view in 52.26 ms p95 (51.16–53.45) with frames at 3.92 ms p95 while dragging (5 runs, load 1.1–1.6). The exact corner threshold was outside the reported owner checks.

#42: session tests cover maps added, renamed and deleted outside undo surviving save and reopen with deleted IDs never reused; map changes leaving the project unsaved (the close prompt) until saved, with blank and unchanged names refused; the last map staying and deleting the open map opening another; each map keeping its own undo history and revisions; Save As creating the folder and moving the project there; a corrupt destination refused with its problem named, the project left where it was and still unsaved, then recovery keeping it as `project.unreadable-1.json` and saving; a v1 project saved once with `project.pre-v2.json` reported; a new project with one saved empty map, refused in a folder that holds a project; strokes refused outside elevations −12 to 12 while such a map still opens; Save As asking before replacing only another readable project (not the same folder, an unreadable manifest or a missing folder); and opening the open map changing nothing. Each test failed under a mutation of the behaviour it protects. Captures at 1366×768 (scale 1.0 and 1.5) and 1280×720 show the workspace fits. On the filled 128² map, paired runs of the previous and new builds (5 each, load 1.6–4.7 with another build running) agree within noise: pan frames 4.16 and 4.45 ms p95, paint commit-to-view 68.9 and 72.2 ms p95, wall commit-to-view 103.6 and 100.1 ms p95 (medians). Closing with unsaved changes still needs a separate check.

#58: a [portal probe](reviews/evidence/2026-12-12-i58-portal/) runs the production picker against a fake file chooser portal on isolated session buses. Its 12 cases cover a chosen folder, a non-UTF-8 path, Cancel as a response and as a method error, portal failures, a missing portal, a portal that never replies, a non-local or empty answer, a missing session bus, and dropping a pending picker. It fails when a failure is reported as Cancel or Cancel as a failure. The desktop's real picker opened against a synthetic project and closed when its task was dropped. Further checks include creating a folder inside the picker, cancelling each picker, exercising replacement and recovery prompts and verifying that a late result after switching to a typed path cannot switch projects.

## Connection fixture · 2026-12-11

#51 and #60, T10. `tools/verify.sh` checks the Bend definition hashes and runs the kernel and independent Rust reference on 68 hand-written cases and 512 generated cases from each of seeds 60 and 7. It also covers all 575,008 combinations in the bounded continuation test. The optional `bend_connections` example agreed on the 68 hand-written cases and 10,000 generated cases per seed. The comparison checks door IDs and link counts, including repeated portals. Each seed has 625 dedicated two-door plans and 78 stacked plans with two distinct doors, 703 in all. On the kernel, Rust reference and Bend sides, four mutations produced named disagreements for door choice, heading 33, inclusive reach and repeated portals. Checking only the last exit in Bend produces disagreements in the generated run and fixture. Omitting either Bend definition hash fails verification. The generated comparison is evaluated agreement. [Commands, scope and evidence](FORMAL-VERIFICATION.md#connection-fixture)

## Signed plan and heading proofs · 2026-12-13

#55, T10. Verify both approved manifest roots and all six entries in each. Rebuild the BendTT kernel with Lean 4.34.0. Require both unrestricted theorem types and the same translations, then check the two files directly with the rebuilt kernel. Each standalone law, a false helper and a substituted final body must fail at the intended obligation. The offline suite checks the model, adapter, approved repository inputs and proof source hashes without requiring Bend. [The replay](reviews/evidence/2026-12-13-bend-connections/) rejected 24 individual changes to sources and pins.

Check the typed model and specifications against the original Bend adapter’s ordered output for the 68 fixtures and both 10,000-case seeds. Retain duplicate portals, exact door IDs and invalid inputs. All 20,068 model answers matched. The JavaScript evaluator matched 19,878 specification answers and failed on each of 190 invalid starts at the [48-bit boundary](FORMAL-VERIFICATION.md#approved-connection-laws). Eight targeted model and specification mutations changed the expected named cases. The proof does not extend from Bend to Rust or JavaScript.

## Diagnostic identity · 2026-12-14

#96, T10. [Replay the approved proof](reviews/evidence/2026-12-14-i96-diagnostic-proof/) on a fresh kernel. Check the full observation-list type, every approved input and the complete translation. Reject reflexivity, a tied subject and related score, and a missing destination. Compare the two Bend definitions to the finite observer at every step. Separately check that the Rust panels retain 21→22 when inspecting #22 and restore the chosen Start diagnostic when a filter widens. These tests do not prove the editor implements the model.

## First contact · 2026-12-14

#95, T10. [Replay the approved proof](reviews/evidence/2026-12-14-i95-contact-proof/) with a fresh kernel. Check the full Answer type, all seven approved inputs and the complete translation. Reject reflexivity, a lost distance increment and a reversed tie rule. Compare exact answers on standing, stationary, empty, reversing and multi-leg routes. Separately reproduce the Rust grazing and tie discrepancies: require the documented output as well as the intentional nonzero status. Do not count them as Rust agreement.

## P2 history sharing · 2026-12-11

#43: `src/chunked.rs` unit tests cover key order across buckets, for IDs and for cells and edges at negative and extreme coordinates; `range` across buckets against `BTreeMap::range`; a clone sharing every bucket; and a write copying only its own bucket, with removal leaving no empty bucket and a missed removal copying nothing. Each failed under a mutation of the behaviour it protects. The existing history, structural-history, project and editor-model tests pass unchanged; `tests/layout.rs` now builds its floors as a `Chunked`. The four [AR1 probes](reviews/evidence/2026-12-06-AR1-probes/) print the same bytes on master and on the branch. [HISTORY-COST.md](HISTORY-COST.md) records the before and after measurements. `bdrpg-editor --bench paint` on the dense 128² project, two runs alternating master and the branch (release, vsync off, load 1.8–2.0): drag frame p95 4.00 and 4.00 ms before, 3.50 and 4.13 ms after; commit-to-view p95 76.8 and 64.4 ms before, 63.1 and 60.2 ms after. Master projected 62.2 MiB of history for that map; the bench now measures 4.1 MiB of heap growth after 50 paint strokes and 2.6 MiB after 50 wall strokes. `history_cost` also measures strokes inside the map along a row, down a column, across the full width and across a band line; a sweep of band heights picked 16 rows; and a `Cell` bucket mutation now fails the order test.
