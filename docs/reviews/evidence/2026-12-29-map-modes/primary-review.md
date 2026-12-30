# Independent local primary review of #404 / #136, R1e

**PASS.** No unresolved Critical, High, Medium, Low or Suggestion findings. No owner decision needed for the editor interaction. The Second Lead manages #404. I reviewed the owner’s option A and tested the exact hosted merge trial as a fresh independent reviewer. The source-only result in [R1e](https://github.com/TrainerX493/BDRPG/pull/404#issuecomment-8207405177) covered the last correction. The checks below establish the separate executable review.

## Scope and identity

- [Owner decision](https://github.com/TrainerX493/BDRPG/issues/136#issuecomment-8206076568), Master §7, P2, TEST-PLAN T8a and #136. PR author TrainerX493, branch codex/i136-map-modes, draft. Source e064ece46e50c15d4bdac54dbd546346be179cad. Master 2b1ebd3a0659c47ea4083f77a9740268f6e58f46. Trial 56a1c823c6395e6827caa377d0517ff9d2062bc7, tree 437dc8a4dc888a043b517daeb7dd932387fcbafc, parents master then source. Clean detached independent worktrees throughout. The 16 changed Rust files match the source head byte for byte. The trial diff from current master also changes three docs. No model, format, dependency, kernel, signed or Bend changes in #404. The current base includes #401. I built both releases cold.
- The PR, trial, master and latest ownership checkpoint matched at launch, before stages and at final recheck. Other drafts advanced while I worked. #402 went from 7f238ace through be9c9dd1 to 579e8fc7, #403 from 94ddeb03 to f2d80eef and #405 from 20165536 through aee9c99b to 2086fe09. These heads stayed separate from the reviewed trial. The final reference receipts are end-refs.json and final-refs.json. Any change to the #404 head, merge trial or master requires fresh qualification.
- I inspected the changes, requirements, tests, source corrections R1–R1e, current workflows and live CI jobs. Scope covers the rendered toolbar, actual mode routes, press ownership and cancellation, Inspect, selection, copy, view navigation and Preview guards. No Bend or Lean replay or proof claim, owner desktop, physical touchpad, publication, branch integration or cleanup. No hardware acceptance required here. I used the private review folder for the evidence and separate disposable detached worktrees for compiled controls.

## Independent source judgment

Canvas holds the mode alongside persistent inspection and keeps the brush in Session. Map View, sidebar, shortcuts, radial, Outliner and paste route through mode changes or the existing inspection operations. Brush selection interrupts unfinished work. Choosing Pointer reveals the inventory. Show blocker uses reveal_target, retaining Move. Inspect ranks the visible band first, then elevation and distance, and preserves ties across tile, Start and links. The repeated-position key includes map, revision, elevation and zoom. Empty input clears the target. Rectangular Select and clipboard remain separate. The only observed deliberate clipboard transformation came from the existing right-turn action.

The distinction between protective hit correction and actual capture matters in canvas.rs:1018–1226. A held map-origin press can need early correction when egui's final cursor hit lands on a divider. A stale middle release allows that correction but also makes fresh_move_buttons false for both the early claim and the later logical gesture. The subsequent test checks a genuine foreign middle drag on the divider, not just a missing map ID. The original accepted primary still earns its final displacement. The claim control restored the mismatch and failed the actual refused-ID assertion for the primary-first release order.

In canvas.rs:652–793 and 1227–1408 the cancellation record distinguishes an accepted primary with a shared middle chord from a refused contender and an established independent middle-first drag. The release and new press have ordered ownership. The tests retain real initial and final drag IDs, camera deltas, width, selected objects, history and copy. I checked the inverse cases, including legitimate fresh Middle and a foreign divider. A merely prospective egui drag before the threshold is an inherited ambiguity. I observed a shortfall in one legacy middle-drag calibration described below. I found no new defect in the #404 paths.

The toolbar uses selectable named buttons and reserves the tallest measured layout across brush, inspection, Move and Paste. The focused fallback in workspace.rs:1432–1558 requires a previously focused mode, plain Space or Enter and a map-only primary batch. The tests explicitly exercise transferred focus, foreign releases, modifiers, repeated keys and IME. Preview's Show and Geometry share ownership guards. Compare's active pick before a reference-only clear avoids a vacuous empty result. Model updates still use the existing authoring paths. The extra ordered processing is bounded by the input batch and the existing cache keys. I made no benchmark claim.

## Hosted evidence

I queried all four live run records and checked completed jobs and steps, the actual checkout line following git log -1, pins, commands and the raw SHA-256 receipts under the controller's ci-r1e directory. hosted.json links the records and logs. The PR jobs checked out the exact trial and push jobs the source. Desktop used Rust 1.100.1 x86_64 Linux, fmt, Clippy with warnings denied for both feature sets, the locked debug build and locked default and remote tests. All 20 named tests appear once in each feature configuration on each revision. Verify ran tools/verify.sh and Chromium with three passing tests each.

- [PR Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/52663088903/job/162976028752) 689 default and 695 remote, zero failures or ignored.
- [Push Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/52663079195/job/162975997574) 685 default and 691 remote, zero failures or ignored.
- [PR Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52663088945/job/162976029418) and [push Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52663079259/job/162975998247) succeeded.

I reused only the matching completed hosted commands. Earlier R1b/R1c failures and the R1d results are historical. I did not repeat hosted debug, Clippy, Verify or Chromium locally. Standalone type checking, release, controls and native evidence are independent local runs.

## Local release and checks

Rust 1.100.1 (20ddd0171), x86_64-unknown-linux-gnu, LLVM 23.1.5. Project Cargo and Rustup homes, offline locked, four jobs, one Cargo command at a time. Guard systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 --. I checked the active base scope at 6442450944 bytes and zero swap. The normal release helper sets the guard internally. Per-stage JSON records the full command, working directory, timing, exits, environment, hashes, reference and process checks, forecasts and physical disk samples. No shared or cross-PR builds. No cleanup.

| Local check | Exit | Log SHA-256 |
|---|---:|---|
| Pinned desktop cargo fmt -- --check | 0 | 73cf307142a71b060306be2459fd8200f23616133a2820aee49dcc0abb4bd477 |
| Base tools/build-desktop.sh, 10m 52s | 0 | aba14f1e1f7c27e9bc3305bbce735746199432db248e3bcd0146ef0fa6c8e2e3 |
| Trial tools/build-desktop.sh, 10m 37s | 0 | eb06b371255b87f2fb3dededb0833ae57e082f9e46475d4c1ab22a26ba23962e |
| Trial rustup run 1.100.1 tools/verify-desktop.sh | 0 | 0d2de305e53aeaf5a7d97843c357785ba4c9daf92a0c16a7e20c01459cb389cb |
| Desktop cargo check --locked --offline --all-targets | 0 | b1416ea994dfd64eea39232203018b391e0200c54e332b6a5fb12d3441e954f0 |
| Same with --features remote | 0 | e40c98d821c2a6dbc181c9a784c95586e8349961126d77080bb2f4f36a8154c7 |

The stock release passed 689 tests with zero failed, ignored or filtered. All twelve raw-input combinations ran. The isolated portal cases, absent bus and both deliberate portal failure controls completed. The guard and stock script returned zero. Both editors embed their exact revision. I read BDRPG_COMMIT and BDRPG_DIRTY=false in the build-script output and checked clean source and executable bytes independently.

- Base editor 810b8cec6cc4415f100eac65e71197fffec4549d6a6d1ec3264e6d5bcda65343.
- Trial editor 15d6d2ea52194639e3fa201198cb517c8c5674c569e540c20dec28fd012ce151.
- Stock release test f775df3f01531433a3806678b40391140c4e5ab058e3583f14fef7b8ecd39637.
- Desktop lock 53c3399424b46e2dd389e542f3a71de5d7973530d0dcd2411a839644aa90299e.

The initial physical minimum was 14,582,816,768 bytes and statfs 15,600,984,064. Base and trial each had a 2 GiB forecast. The type checks used a separate target. The last native stage ended at 10,472,009,728 minimum and 11,490,177,024 available. Every sampled stage stayed above the six GiB floor. The final ordinary five-hour usage reading was 72.0% used at final sealing. I observed no competing Cargo process or protection refusal.

## Compiled controls

Each of the 15 new and five strengthened tests passed individually on the clean stock release, then failed individually at its behavioral assertion on a compiled control. Each isolated run filtered 688 others. I used ten detached trial specimens, each with its own initially absent target. The guarded offline kernel library check initialized the target. I verified matching manifests, locks, build script and pin, and copied only registry units from this exact clean trial's release/build with cp -p --reflink=always. Each seed had 4,426 files and 2,251,370,449 logical bytes. I checked registry membership, regular files, independent inodes, one link, sizes, mtimes and SHA-256. The normal guarded release test build with --no-run recompiled all three local crates in each specimen. There were no manual fingerprint edits. The stock binary, source and release output stayed protected.

The raw patches, logs, seed manifests, exact commands, exit results and compiled hashes sit beside the numbered receipts. The clean files are positive-00 through positive-19. The matrix uses the matching control label and same index. The controls exercised the ordered release delta, preclaim at the divider, independent middle movement, stale chord cancellation, genuine fresh ownership, the false capture mismatch, focused input, radial transitions, exact cycling and clear, layout, Show and Geometry. The separate negative-10 control admitted modified Space and failed at modes.rs:1393. I retained chord-07 and guards-06, which passed under their combined mutations. The isolated pointer-07 and fresh-06 specimens removed the independent-owner exception and revoked the new owner respectively, each producing the intended ID failure. I credited actual failures only. The claim-08 custom assertion message lacked the word assertion and my first matcher missed it. The drag-02 and guards-15 checks failed at the later persisted panel width and earlier top-edge comparisons respectively. I verified those source locations and values directly. The original receipts retain the initial matcher results.

| Test | Private specimen | Assertion | Clean exit | Mutant exit |
|---|---|---|---:|---:|
| workspace::tests::selection::modes::explicit_modes_keep_retained_brush_and_use_native_target_cycle | select | src/workspace/tests/selection/modes.rs:143:13 | 0 | 101 |
| workspace::tests::selection::modes::move_owns_ordered_primary_delta_and_never_applies_middle_twice | ordered | src/workspace/tests/selection/modes.rs:33:5 | 0 | 101 |
| workspace::tests::selection::modes::move_press_cannot_resize_divider_but_a_real_divider_drag_can | drag | src/workspace/tests/selection/modes.rs:362:9 | 0 | 101 |
| workspace::tests::selection::modes::move_release_repress_uses_latest_map_owner_even_when_shortcut_cancels | drag | src/workspace/tests/selection/modes.rs:439:17 | 0 | 101 |
| workspace::tests::selection::modes::move_competing_primary_press_cannot_suppress_an_established_middle_delta | drag | src/workspace/tests/selection/modes.rs:33:5 | 0 | 101 |
| workspace::tests::selection::modes::cancelling_accepted_primary_stops_its_shared_middle_chord_until_fresh_input | chord | src/workspace/tests/selection/modes.rs:664:17 | 0 | 101 |
| workspace::tests::selection::modes::changing_mode_does_not_revoke_middle_first_or_fresh_middle_after_primary_release | fresh | src/workspace/tests/selection/modes.rs:797:9 | 0 | 101 |
| workspace::tests::selection::modes::pointer_cancellation_preserves_the_original_independent_middle_drag | pointer | src/workspace/tests/selection/modes.rs:864:13 | 0 | 101 |
| workspace::tests::selection::modes::stale_middle_cannot_turn_a_latest_map_repress_into_a_divider_drag | claim | src/workspace/tests/selection/modes.rs:992:9 | 0 | 101 |
| workspace::tests::selection::modes::focused_mode_transitions_cancel_held_stroke_marquee_paste_move_and_pointer | focus | src/workspace/tests/selection/modes.rs:1231:17 | 0 | 101 |
| workspace::tests::selection::modes::focused_mode_fallback_only_recovers_plain_unambiguous_activation | focus | src/workspace/tests/selection/modes.rs:1345:9 | 0 | 101 |
| workspace::tests::selection::modes::focused_mode_fallback_leaves_foreign_release_and_transferred_focus_with_their_owner | focus | src/workspace/tests/selection/modes.rs:1482:9 | 0 | 101 |
| workspace::tests::selection::modes::sidebar_radial_shortcuts_and_outliner_use_the_same_mode_transitions | select | src/workspace/tests/selection/modes.rs:1527:5 | 0 | 101 |
| workspace::tests::selection::modes::move_respects_focus_modal_numeric_and_map_switch_owners_and_recovers | focus | src/workspace/tests/selection/modes.rs:33:5 | 0 | 101 |
| workspace::tests::selection::modes::move_navigates_sparse_overview_and_brush_shortcut_claims_old_primary_batch | drag | src/workspace/tests/selection/modes.rs:33:5 | 0 | 101 |
| workspace::tests::map_view::switching_brushes_leaves_the_map_view_top_where_it_was | guards | src/workspace/tests/map_view.rs:329:17 | 0 | 101 |
| workspace::tests::compare::the_reference_takes_no_part_in_painting_erasing_filling_walls_or_picking | select | src/workspace/tests/compare.rs:274:5 | 0 | 101 |
| preview::panel::tests::show_authored_blockers_selects_and_frames_without_authoring_or_moving | guards | src/preview/panel/tests.rs:1552:13 | 0 | 101 |
| preview::panel::tests::show_blocker_waits_for_held_map_gestures_and_the_view_menu | guards | src/preview/panel/tests.rs:1868:9 | 0 | 101 |
| preview::panel::tests::geometry::geometry_waits_for_paste_stroke_marquee_menu_and_text_owners | guards | src/preview/panel/tests/geometry.rs:715:9 | 0 | 101 |


## Private native evidence

All eight paired runs used the current tools/native-check.py with --steps, real private headless Sway pointer and keyboard, dark theme, grid and generated walls enabled, opening pose (0.5, 0.5, 56), simulation stopped, gles2 compositor and Vulkan editor on Intel Iris Xe TGL GT2, Mesa 26.3.1-arch1.3. The driver hash is c0c75f279aa840afa1e0a1d3d3e0b5133813a844a83953d3db22dd24cd6c8dca. The deterministic synthetic fixture has no random seed. I added #36 above #10, #37 beside #10, portal #1 from #10 to #22 and reference-only #105 to #400's two-map project. Its SHA-256 is 8c00211f8c8905e5b84ec4d15d619521c13fd41508d0400a2185e6467d91dd90. Native cases, actual commands, captured models, timestamps and individual frame hashes are under native/ and the native-*.json receipts. The case names below identify the evidence. Each paired case returned zero with status passed and reason null.

| Physical size and scale | Base | Trial | Base / trial map top, px | Trial Move displacement, px |
|---|---|---|---:|---:|
| 1280×720, 1× | base-b | trial-a | 67 / 67 | 36, 24 |
| 1366×768, 1× | base-c | trial-c | 46 / 67 | 36, 24 |
| 1280×720, 1.5× | base-d2 | trial-d3 | 165 / 192 | 54, 36 |
| 1366×768, 1.5× | base-e | trial-e | 133 / 165 | 54, 36 |

In each run the map bounds were stable across mode, brush, rectangle and paste changes. The extra row space at some widths is visible when comparing the opening layouts. Each button remained legible, with one active fill and a separate focus outline. The older Outliner activated Inspect. The new Pointer button reached the same tile, Start, portal, stacked tile, first tile again, north wall and empty clear. The Inspector named Tile Space #10, Start #10, Portal #1, Tile Space #36 and Wall #1. Move's primary click retained the target, short right selected #12 and the mode stayed Move. I inspected the actual captures. Move and Pointer showed navigation or inspection instructions without a paint preview.

The common middle drag and the new primary Move drag displaced the floor mask by the same 36×24 logical points. The reverse motion returned it. A press outside the map produced zero movement. A map-origin drag across the divider moved 60 logical points without resizing. An actual divider drag in extra-a moved the right map edge from 919 to 885. The sparse overview-a fixture adds a floor at x=400. Framing put zoom below 2. The left landmark moved exactly 36×24 pixels and the return restored the whole map image. The Pencil click at that zoom left the model untouched. Nav-a exercised middle, wheel and Ctrl-wheel in all three modes.

The paired saves matched byte for byte across all eight cases for every common model state. A single Pencil click allocated #38 at (-2, 1), elevation -0.13. Undo restored the prior geometry with retained allocation and Redo restored the exact edit. Select took two floors and a north wall. After the quick right turn, cancellation, restart and placement, the two floors landed at (-3, -2) and (-2, -2) at -0.13, with a new east wall #4. Paste Undo and Redo matched their model states. The second map stayed intact. The common final saved SHA-256 is 2c7d652f89ccf9edfa54bbb246d9385d48eb6183dbee0ba6c11990d4462b07ca.

- Keyboard-a, keyboard-c, keyboard-d2 and keyboard-e2 reached the focused Pencil, Pointer and Move controls with Tab and Shift+Tab. Space chose Pointer, Enter chose Move and Space returned to Pencil. Enter on the focused Pointer during a held stroke cancelled the stroke. Release left the saved project unchanged. Tab counts depended on the layout.
- Held-b and recover-b show interrupted stroke, marquee, Pointer, Move and paste, stale releases, fresh selection, paint, pick, pan and placement. A previously undone edit remained available through those cancellations. I checked displayed selection and saved models, including both history directions. The routed release tests additionally compare exact clipboard, orientation, elevation, revision and undo depth. The actual held inputs were split. The same-update, release-order, competing owner and focus-transfer cases use the compiled in-memory routes.
- Held-b, time-a and extra-a cover the seven sectors, persistent P, short right, hold, Escape, sidebar, shortcuts and Outliner. Time-a recorded a 170 ms short press, no ring at the 227 ms capture and a ring by the 437 ms capture. The source uses a 250 ms threshold. Held-b's paste right press lasted 1,514 ms and cancelled before release. Escape and fresh placement worked. These observations bound the timing on this host. The precise thresholds also have routed tests.
- Compare-a showed the reference-only floor while picking the active #10 and clearing at the reference-only cell. Maps-b used real timed double-clicks and tabs to switch maps and restore the first elevation. Preview-c used a separate north wall fixture. During held Move, Geometry and Show wall were disabled, then re-enabled on release. Show framed Wall #7 while retaining Move and revision 0. The preview remained paused at #8.
- Final native operation, the unmodified tools/native-check.py with the current candidate and no custom steps, passed paint, save, pan and zoom. Smoke result.json has status passed, step 4-zoom, reason null. Log SHA-256 89591e779c7b3078665102f051c313176003eaca514afb068abfde0fd519610c.

## Attempts and limitations

Native-audit.json and the case logs preserve all 42 runs, including 34 passed, six failed, one interrupted and one not run. The total includes calibration and route discovery. A successful process alone does not establish a visual claim. I selected only the verified cases listed above.

- Base-a failed a legacy middle-pan measurement. Twelve small increments for 36×24 moved 34×22 pixels. The inherited middle branch uses egui's drag delta and the first subthreshold motion can be lost. I used three larger increments on both sides for the matched comparison, with the same total input and the original displacement assertion. This calibration does not establish equivalence for every small increment.
- Base-d, trial-d and trial-d2 failed the pixel-boundary detector. A grid line coincided with the side in base-d and a blended grid line with the bottom in trial-d and trial-d2. I checked the raw colors and extended the private detector to recognize the grid and blended pixels. The original bounds check remained exact. The reruns passed.
- Held-a stopped externally at Shift+Tab without a recorded cause. I retained the partial capture and exit 143 and repeated it once as held-b. A separate multi-case launcher ended with 143 after sealing trial-c and before starting base-d. I ran the outstanding cases individually.
- Recover-a failed because my coordinate was in cell -3 rather than -2. Its saved #38 proves the actual location. I corrected the input coordinate for recover-b. Preview-a's save omitted an optional empty finishes list. The only difference was that field. Preview-b lacked the intended fixture file and returned not run. I restored the first fixture bytes by hash and used a separate canonical fixture for preview-c. Both failed routes remain available.
- Early keyboard runs showed menu or zoom focus and did not count as mode activation. I traced Tab from startup and checked the focus outline for each accepted route. Early map-row clicks selected a list row. Maps-b supplied actual open and return evidence. The first private stamp and clean-test readers had path errors before a gate could run. The private preparation record documents both. The first issue-comment lookup used an incorrect endpoint, then I retrieved the exact owner comment via the issue-comments endpoint.
- I used actual compositor input for native claims. The headless display does not represent physical touchpad or owner monitor behavior. Focus loss, modal, numeric-field and same-pass ownership witnesses are routed test evidence. No hardware, formal or broad P2 claims.

## Evidence handoff

The private report, matrix, per-case native audit, exact control receipts and SHA256SUMS are in the assigned review folder. The hosted raw logs remain under review-i136-plan/ci-r1e. The managing agent can use the four default pairs, trial-d3 Inspector and Move captures, the keyboard-d2 focus sequence, held-b radial and interruption captures, trial-a turned and pasted states, compare-a reference-only and preview-c Show. Include the distinct base-a discrepancy and calibration limits. Sanitize private paths and status text before publication. The raw evidence and targets are retained for controller review.

**PASS.** All assigned local and hosted gates have completed evidence on the exact current trial. No unresolved blocking findings.
