# Independent primary review of PR #396, issue #395

**PASS WITH FOLLOW-UPS.** One Medium test coverage finding, zero Critical, High, Low or Suggestion findings. The candidate handled the extra held-motion case. The shipped test misses the regression when denied input leaves a prospective divider drag alive. The Medium finding requires correction and independent reinspection or written deferral under WORKFLOW. No owner decision needed for this review.

Fresh regular Codex Xhigh reviewer after the ordinary quota reset, independent of implementation. Scope covers Geometry navigation, projected clipping, ownership and compatibility under Master §7, UI “Inspect the geometry” and Test Plan #395. The draft belongs to TrainerX493, managed by the Second Lead on `codex/i395-geometry-navigation`. I checked the live draft and remote refs before and after the work. Clean detached trial at both checks.

- Master `1202b69735161b305410baf28c04d9da60442207`
- Head `e52c3371deedec2dffca69f5cc768fccb6a29781`
- GitHub merge trial `0add997f07f086eebf72d0ffd2946f438157e9d7`, parents master then head
- Trial tree `a6bf4f4898b33a050b4a5d71596b327a4b890fc9`
- Candidate release `f79c07accb65761fa99ed13e15319fc9714c113a6c7115e344e12d915083dce6`, 202433152 bytes. Embedded trial and `BDRPG_DIRTY=false`.
- Baseline #394 release `e628e3d20d9140bca33810051a3291ad634f4f5e57b30fd267d752b5a349c7d8`, 202394816 bytes, embedded clean trial `c03094893d09de3c11d201a1580bfcc394285140`. All 442 paths from this trial to master are under `docs/reviews/`. Both binary hashes, the eight build inputs, five resolved runtime libraries, fixture and original build receipts matched. The baseline supplied only the before captures.
- Private evidence root `<review-cache>/review-i395-e52c3371-full`. Raw screenshots and logs include local paths in save notices. Keep these private. Crop or redact before publication.

## M1 — Medium — a denied gesture can lose its protection without failing test 06

At `desktop/src/preview/panel/tests/geometry.rs:1348–1359,1393–1407`, the paste and stale Undo cases release the middle button immediately after the first batch. The pinned egui interaction code defers a click-and-drag widget's drag while the button is newly pressed. Its release clears the potential drag. The panel acts on a drag or drag stop before its content draws. See egui `interaction.rs:162–224`, `input_state/mod.rs:1515` and `containers/panel.rs:737–769`.

The original grouped control failed at line 1386 because it reset the camera during an edit. That was unrelated to divider ownership. The isolated allowed-press control failed at line 1319, establishing the ordinary camera claim. The `divider-06` and `denied-06` controls both passed. The latter removed the entire denied claim after the refusal flag in `desktop/src/preview/panel/geometry.rs:351–388`. Its diagnostic showed 12 fresh presses with no active, started or stopped drag, including eight denied presses. The test's first frame exercised the prospective drag path.

I copied the test into disposable review specimens and added one held pointer movement to `at + drag` before release in each denied case. With the candidate implementation, `heldclean-probe.log` passed both panels at both scales for paste and stale Undo. With only the denied protective claim removed, `helddenied-probe.log` failed at the added assertion on line 1583. During paste, the right divider owned the next frame's drag, `Some(id_851F)` matching the actual handle. The stored size at that instant was still [358.8, 658.0]. This establishes wrong ownership in the mutant and a regression-test gap. The candidate passed the extra witness.

Add the second motion while still held to both denied cases, check the actual drag and stop IDs and visible panel bounds before release, then check persisted size, image, camera, copy and history after release. Keep the positive primary-resize checks. The current test also needs an independently established hit for any claim about an already started drag. The first-frame diagnostic only establishes the prospective case.

## Sealed positive evidence and commands

I read `manager-parked.md`, `review-report.md`, `progress.txt`, `prompt.txt`, `new-tests.txt`, `extended-tests.txt` and the earlier audit. I checked the actual hashes, named clean rows, failure logs and source. The original records supply the completed runs. [Prior independent audit](https://github.com/TrainerX493/BDRPG/pull/396#issuecomment-8195241899)

- [Desktop push](https://github.com/TrainerX493/BDRPG/actions/runs/52577446775/job/162685272046) and [Desktop PR](https://github.com/TrainerX493/BDRPG/actions/runs/52577457939/job/162685310089) checked out head and trial respectively. Both passed fmt, default and remote Clippy, build and 658 default / 664 remote tests, including all 12 named rows.
- [Verify push](https://github.com/TrainerX493/BDRPG/actions/runs/52577446869/job/162685272519) and [Verify PR](https://github.com/TrainerX493/BDRPG/actions/runs/52577457937/job/162685310102) passed `tools/verify.sh` and three Chromium tests each.
- Prior local `rustup run 1.100.1 cargo fmt -- --check` exit 0, 1.0s. Guarded `cargo check --locked --offline --all-targets` and the same with `--features remote` exit 0, 84.5s and 49.0s. Normal cold `tools/build-desktop.sh` exit 0, 641.2s, 443 compile records.
- The clean positive receipt is `verify.log`, SHA-256 `1c4191986c8539ac3c06e844756dcbffe9709678d9e748e92103314ceb9aa158`. Guarded `rustup run 1.100.1 tools/verify-desktop.sh` exit 0, 83.0s, 658 release tests passed, zero failures or ignored, batched pointer/modifier and isolated portal cases passed. All twelve rows below occur exactly once as `ok` in that receipt. The original command and exit records are in `progress.txt`, SHA-256 `d6631ae84c0609e518db9b080cd7e225f6554f092c301ea801b0eb7495c53e84`.
- The prior corrected literal survey `v2/survey2` SHA-256 `fc34b7870a28db57c1ec383ed313b46704123169bd6d742266de621ceb0ca90b` compiled and ran with exits 0 and 0. `probe2.log` records 247 pixel samples per draw order, four outside edges, ramp checker, depth, anchor and door/step samples. The first attempt used the wrong intercept and exited 101. The corrected slope is (x+1)/8. Both logs remain available.
- Guard prefix `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 --`. Serial Rust 1.100.1, locked offline Cargo, four jobs. All new controls used detached copies of the trial, private targets initialized by `rustup run 1.100.1 cargo check --locked --offline -p bdrpg --lib --target-dir TARGET` (all exit 0). I verified the 4426 registry files against the same-trial SHA-256 manifest, with distinct inodes and link count one. Local crates compiled in each specimen. No cross-PR build cache. Physical disk and quota checks in `resume-progress.txt`. Final minimum estimate 9127759872 bytes, statfs free 11756539904 bytes, no competing Cargo, compiler, editor or Sway process.
- Prior projected build exit 0. The original routing build finished in 48.89s before the quota interruption. `routing-build.log` SHA-256 `3c8e25d8c406dc67e0516bd6044f3fb5bb220bb75e7bb64369abe277943abcff` records three local compiles and no process exit. I ran only the guarded same-specimen `rustup run 1.100.1 cargo test --release --locked --offline --no-run` in its desktop folder, exit 0 in 38.5s. The exact trial-embedded 116195504-byte artifact matched before and after. The other control builds used that same command in their respective private targets. The first divider build stopped with SIGTERM (143) at 38.518s, 2.2G peak, cause unrecorded. The single workflow retry exited 0 in 39.5s. Denied, claim, heldclean and helddenied builds exited 0 in 50.5s, 50.0s, 49.0s and 53.5s respectively.
- The first continuation audit stopped on a Python path-type error before any build. I corrected the local receipt reader. The image analysis initially assumed the Top cursor fell inside the light checker at 1.5 scale. The cursor was one pixel left of the seam in b. I used the nearest run and sampled the vertical span three pixels inside it. The final reader also checked cycle restoration only where the direction button actually cycled after keyboard Fit. These were analysis corrections on the existing captures.

## Compiled controls

Each command used the guard and `timeout 45 EXECUTABLE --exact FULL_TEST_NAME --nocapture` in its specimen's desktop folder. The exact executable path and command are in the progress records. All credited failures were single named assertion failures. The original incidental `projected-06` pass was a wrong index on the renderer specimen. The grouped `routing-06` exit 101 was an unrelated edit reset. Neither supplies the credited row.

| Specimen | Patch SHA-256 | Executable SHA-256 |
|---|---|---|
| projected | `905e4a0daa3ba75902b18100eb3b9e4ef671d6d8f14209eb057138fd7ba2f8c9` | `7d9b69eb3c47009b525aaf9de93b373b22ec1bd5ed6ef27d4e7547a5902660b7` |
| routing | `db413feac2b4a7d3e7a779f0fcddf4877303ed6e469b145bd80435a8d8605818` | `8237e3242b4e9652395a28e2c71f48efb877bec349c972130a7dd9687b57d11d` |
| divider | `c89dd4d814ded6cf719d421a87f61baab65edb0d80fac15a1015105056dbc182` | `d530a4ce17cca0fb6acfdd05f4cf1f6e05e6bfd41265583812eb98b8258e25c0` |
| denied | `95112ce40585ada4493876c189129b2e2b86bcda0141e9b178a9a96237434d0a` | `b844d2d4eac15b2ef6ad23df0549a048b1f1b46aae9402e1913fdbe5dcd9468e` |
| claim | `f0f1cdcf414a787bee1c5348d468783a371cacd7e1bdc1b4f33a4ebd1588fb56` | `3c78deb95ef4c6c5017de3a37372d0aba2fd4d0227b2880d4920e30c6373bc9c` |
| heldclean | `b606ba6da99cb554bbed8d0e3f575ed9ddafd5143e68bcd9c601b61e2ae1d297` | `b1fa4fd8af4e205e23742a460d0420fbba21defa89744089b164f15e42601431` |
| helddenied | `05f4780a5b4cf895c29a1ff873825acf0d794afed7bbb4860970b172d4e959c0` | `8242732556020a3881567acb8faf31a52c068ee06d847897dece3c595d359acd` |

| # | Named test | Clean release | Control and exit | First relevant assertion |
|---|---|---|---|---|
| 01 | `orthographic_clipped_faces_keep_actual_depth_and_ramp_checker_in_either_order` | ok | projected-01 / 101 | Clipped depth 32.4444 vs 11.5, orthographic.rs:696 |
| 02 | `orthographic_clipped_subpixel_edges_never_paint_an_offscreen_border` | ok | projected-02 / 101 | Lost crossing edge, void vs floor #56697E, orthographic.rs:1161 |
| 03 | `orthographic_manual_extreme_navigation_is_bounded_and_fit_restores_sparse_map` | ok | projected-03 / 101 | Minimum span 0.75 vs 0.5 m, orthographic.rs:696 |
| 04 | `orthographic_manual_view_clips_real_ramp_step_and_door_openings` | ok | projected-04 / 101 | Clipped ramp depth 0.50625 vs 0.56484375, orthographic.rs:696 |
| 05 | `orthographic_pan_zoom_anchor_and_fit_use_metric_coordinates_in_all_views` | ok | projected-05 / 101 | Anchored coordinate 38.4 vs 153.6, orthographic.rs:696 |
| 06 | `geometry_middle_press_cannot_resize_previous_or_final_hover_dividers` | ok | claim-06 / 101 | Missing camera after allowed press to divider, geometry.rs:1319. Denied survivor M1 above |
| 07 | `geometry_navigation_resets_on_owner_changes_but_refreshes_manual_camera` | ok | routing-07 / 101 | Manual camera lost on same-map refresh, geometry.rs:1027 |
| 08 | `geometry_navigation_updates_actual_texture_about_cursor_and_keyboard_fit` | ok | routing-08 / 101 | Reversed pan center [6.9502, 0.1097] vs [6.7687, 0.0046], geometry.rs:912 |
| 09 | `geometry_navigation_wheel_and_middle_have_one_pane_owner` | ok | projected-09 / 101 | Foreign Map View center changed from [3.5, 0.4] to [3.5, −1.1], geometry.rs:1152 |
| 10 | `geometry_wheel_does_not_scroll_foreign_map_list_or_leave_smoothed_tail` | ok | routing-10 / 101 | Map List row y 119 vs 141 after captured wheel, geometry.rs:1502 |
| 11 | `geometry_controls_fit_the_narrow_short_dock_and_resize_the_texture` | ok | routing-11 / 101 | Oversized Fit forced dock beyond 171 points, geometry.rs:434 |
| 12 | `geometry_waits_for_paste_stroke_marquee_menu_and_text_owners` | ok | routing-12 / 101 | Blocked paste wheel changed camera span 2.2564 to 1.5901, geometry.rs:792 |

## Native evidence

Private headless Sway with virtual pointer and keyboard, gles2 compositor, Intel Iris Xe TGL GT2, Mesa 26.3.1-arch1.3 Vulkan, default dark appearance, fresh private homes. The four paired runs used the synthetic Hall, Loft, Empty, Deck fixture `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819`, view `0.5,0,28`, controls and display scale recorded below. Before used the #394 binary, after and all extra runs used the candidate. The overflowing Map List added 45 empty maps using the actual candidate kernel with `list.rs`, compile and export exits 0, preserving the first four maps exactly. Its initial SHA-256 is `734d9b172fd1911747478ee9d5d08e01fb8fd959619cbae627e8e7acccd584f3`.

Commands were guarded `tools/native-check.py EDITOR PROJECT OUT --size SIZE --scale SCALE --steps FILE --limit 600 -- --view 0.5,0,28` with exact paths in `resume-progress.txt`. Before and after-a used `native.py`, after-b used `pair.py`, after-c/d used `focus.py`, which loads the calibrated steps. Extra runs used the matching `recover.py`, `wheel.py`, `ownership.py`, `clip.py`. All result files reported passed, reason null. I checked the screenshots and action hashes, including the individual results below. A script exit only establishes completion of its actions.

- All twelve fitted canvas pairs had zero different pixels. The candidate added an accessible Fit beside the direction button, with readable controls in all four short docks. The image reduced from 344×286 to 154×101 in a, 516×247 to 229×150 in b, 344×310 to 153×101 in c, and 516×271 to 229×150 in d. Primary divider drags changed the actual dock. Each candidate's navigation save matched the fixture byte-for-byte.
- The first script aimed at the Front Fit position after cycling. Side and Top buttons are shorter. The first a clicks missed Fit. The single Tab in a/b focused File, so Space opened that menu and the subsequent cycle did not occur. I preserved those captures. Calibrated Fit positions in b/c/d and the separate `recover-a` actions establish exact mouse Fit in every view. In c/d and recover-a/b, the 24th Tab focused Fit with a visible white outline. Space restored the exact Top canvas in all four, and Enter independently did so in recover-a. Cycle reset from manual Top to Front was pixel-exact in c/d. Reopen, focus loss with middle held, and release beyond the canvas were checked in every pair. The crossing drag moved the scene, the released picture stayed identical on re-entry, and the focus-loss picture matched the fit.
- The first map-list clicks followed by Enter selected rows without opening them. In `recover-a` I used actual double clicks. Loft displayed its distinct geometry, Empty showed “No geometry to show.”, and Deck showed the custom-surface message. Returning to Hall restored the original Front picture. The file hash stayed identical.
- In after-a, one deliberate paint changed 1247 Geometry pixels. Undo restored the prior manual canvas exactly, Redo restored the painted canvas exactly. The second Undo and save restored the model except the node allocation high-water mark, 81 → 82, following the explicit paint. The same difference occurred in ownership-a after its deliberate paint and Undo. No extra authored changes. In ordinary Preview, Space started play at Tile Space #21, Up moved the actor north to #22, Space paused and Stop returned to the dock. Re-entering Geometry restored Front. The clean release test 08 independently checks revision, both history directions, selection, Inspector, rotated copy, brush, elevation, Map View camera, absence of a walk and saved bytes.
- In ownership-a the first keyboard attempt opened File and the attempted return from Side reached Top. I used the actual Top frames for the ownership check. An active paste disabled the controls. Wheel and a held middle crossing to the divider left all canvas pixels identical. The clipboard still produced a two-tile paste preview. During deliberate paint and Undo with adjacent middle input, the image returned to the prior manual view. Redo matched the painted view, a fresh primary drag narrowed the dock by 80 px. The exact same-frame stale revision and denied batches are in-memory evidence. Sway input timing alone cannot establish the egui batch boundary.
- In wheel, adjacent seat wheel and motion left the fitted canvas unchanged. The list gained hover and scrollbar highlights with no row displacement. After a fresh Geometry wheel and movement to the list 80 ms later, the canvas changed by 15735 pixels and the list was pixel-identical to its hovered state. A fresh foreign wheel moved the first visible row from Hall to Wheel-01 and left the canvas unchanged. The exact raw ordering and eight-frame tail are established by test 10.
- I inspected `clip-a` and `ownership-a` closeups of clipped jambs, backing wall, sloping run, step, checker and exterior walls. Partial faces continue to the image boundary. The literal survey and clean renderer tests establish depth, occlusion, edge-only behavior and extreme sparse bounds. Screenshots alone do not measure depth.

### Independent image measurements

I measured the right-hand gold door envelope for Front and Side and the light checker strip in the three-cell ramp for Top. Widths are fitted, then two successive -32 wheel inputs at the same off-center position. The largest edge residual is the difference between observed edges and scaling the prior edges around the cursor using the measured width ratio. Integer edge sampling affects this estimate. The second anchor after pan used +25 wheel steps. The pan was −27,+19 physical pixels. All visible left, top and right edges followed it exactly. The lower edge clipped in b Front, b Side and d Side. The last column compares all overlapping pixels after translating the prior picture by the drag. At 1.5 scale a fresh raster can move a boundary by a pixel. Exact metric invariance comes from the independent literal and renderer checks.

| Case | Cursor px | Landmark widths px | Largest edge residual px | Different pixels in translated overlap |
|---|---|---|---|---|
| a front | [1233, 254] | [34, 40, 46] | 0.75 | 0 / 84639 |
| a side | [1231, 259] | [38, 45, 53] | 0.80 | 0 / 84639 |
| a top | [1116, 232] | [31, 37, 43] | 1.00 | 0 / 84639 |
| b front | [1210, 291] | [51, 65, 81] | 2.46 | 696 / 111492 |
| b side | [1206, 298] | [57, 73, 91] | 1.71 | 422 / 111492 |
| b top | [1023, 247] | [27, 34, 44] | 0.41 | 1185 / 111492 |
| c front | [1319, 266] | [34, 40, 46] | 0.75 | 0 / 92247 |
| c side | [1317, 271] | [38, 45, 53] | 0.80 | 0 / 92247 |
| c top | [1203, 245] | [33, 39, 46] | 1.00 | 0 / 92247 |
| d front | [1295, 303] | [51, 64, 82] | 1.25 | 931 / 123228 |
| d side | [1291, 310] | [57, 73, 92] | 0.86 | 422 / 123228 |
| d top | [1110, 261] | [29, 38, 48] | 1.05 | 1475 / 123228 |

| Run | Size × scale | PNGs | Exit / time | Actions SHA-256 | Final project SHA-256 |
|---|---|---:|---|---|---|
| before-a | 1280x720 × 1.0 | 8 | 0 / 9.5s | `cebaccfd1603913b685349274728b52ef1f8d3ffcd46fa2601f046b69f4d9287` | `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819` |
| after-a | 1280x720 × 1.0 | 48 | 0 / 36.5s | `7ab1ab23a4c281a3066f71f2f78d4492e2c51439bdd8022762c2c3c7151313b1` | `ae879915b474a68202425a8b861af69e405552dbce99f8ea43d930a5ee6b9cf3` |
| before-b | 1280x720 × 1.5 | 8 | 0 / 10.0s | `43c09e141a2530993cb0ed3f1e7622b43e1f19d3b42bbf38e339319b560beb11` | `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819` |
| after-b | 1280x720 × 1.5 | 34 | 0 / 32.5s | `3e2f46597be6f348f199fb7b53b346c5c7d3544246b313a278d0a1eaa80c865c` | `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819` |
| before-c | 1366x768 × 1.0 | 8 | 0 / 9.0s | `61fc1fd44b610cd69bee5fbf197a547135d6711b751ae565bdfb840f216d8150` | `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819` |
| after-c | 1366x768 × 1.0 | 58 | 0 / 33.5s | `64a8d402395b633b1a59aa3e5108e785aa7b02b6156dbef8d9ca72e8f5811dd7` | `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819` |
| before-d | 1366x768 × 1.5 | 8 | 0 / 10.0s | `768449e76d76b5d9c3d72ee2f29aa2c765d804a834011511b365ec6ee7dcdb6e` | `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819` |
| after-d | 1366x768 × 1.5 | 58 | 0 / 41.0s | `66c3c70202360f689b47375d50a8f81e22389d2758f141680b679a659b84087e` | `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819` |
| recover-a | 1280x720 × 1.0 | 63 | 0 / 24.0s | `650d0a07c7f4eceb3b525ca7f356d0cf937deead0449316fdc3a797823cd74c4` | `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819` |
| wheel | 1280x720 × 1.0 | 5 | 0 / 7.0s | `536152751e8973256938dadad4744345fc9616dac69a44c1af17131a8d931fc4` | `734d9b172fd1911747478ee9d5d08e01fb8fd959619cbae627e8e7acccd584f3` |
| ownership-a | 1280x720 × 1.0 | 23 | 0 / 19.0s | `37230126dce35e686c3c7a3a6bfefa0c0edfeeb1238e57cfc67a9a9260cf4e14` | `ae879915b474a68202425a8b861af69e405552dbce99f8ea43d930a5ee6b9cf3` |
| clip-a | 1280x720 × 1.0 | 10 | 0 / 14.5s | `1178e6569af60bdabd2b056e6dd8fac85b8ba40ea52b270025395ca8e8d8df2e` | `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819` |
| recover-b | 1280x720 × 1.5 | 28 | 0 / 14.5s | `2c82306dc7cc6d4fa3f03483d7c1f46ad89b59911a719fd0db87aac4501f469a` | `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819` |
| smoke | 1280x720 × 1 | 5 | 0 / 6.5s | `e1b5c18760f6804a5f257b5c9a84c37bc79cd2920177183f454530d30fe0bdd9` | `cdb37094ebb5b1268e57656db9ec27fdf8cdc0914ad5235c9eb64d0d0065dcd4` |

The last native command was the unmodified guarded `tools/native-check.py desktop/target/release/bdrpg-editor PROJECT smoke` with the original synthetic fixture. It passed at 4-zoom, exit 0, reason null. One floor added and saved. The painted tile measured 26 px, 26 px after middle pan (+45,+30), then 32 px after Ctrl+wheel −40. No later native actions.

## Private evidence hashes

Every native PNG, trace, result file, model snapshot and final project is listed below and in `resume-native.sha256` (428 files, 364 native screenshots, SHA-256 `9bd4e0ff92211cbf16e48173c5900301c761e495998542e61cf15926420c31a3`). The full guarded commands, stage exits and timing are in `progress.txt` and `resume-progress.txt`. The earlier reports remain sealed. The owner display and physical touchpad (#28) are outside the scope. No Bend, broader #394 rerun, GitHub writes, merge or handoff.

```text
f00b0ec90252ac53b46f9949f609e726db36f01a945532a22b1a69a0009bfc0b  before-a/0-start.png
cebaccfd1603913b685349274728b52ef1f8d3ffcd46fa2601f046b69f4d9287  before-a/actions.jsonl
207847ba81638678355efab00bdefadce24f730768bf3143dbc1277baf153a4f  before-a/cycled.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-a/final.json
207847ba81638678355efab00bdefadce24f730768bf3143dbc1277baf153a4f  before-a/front.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-a/initial.json
150dbe3389ea91727c4df26b019663c69326f9ca75ec5d654e6ce8f9ea21b7b5  before-a/narrow.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-a/project/project.json
cd7abfb2af33665096da9818f10b4ef9e37aa57a7fa1bd0c363aa59acfe70975  before-a/result.json
aace381f223986cf538376f983c1a114b0f8a52c2a118b1979df8e72de79d76a  before-a/short.png
1c2623cb4e24a4d035517c526b24ad66f836d100d36b05c6ef4f38b200e12c0f  before-a/side.png
f00b0ec90252ac53b46f9949f609e726db36f01a945532a22b1a69a0009bfc0b  before-a/stopped.png
38c49821ba9d74346c4e969a4a76efcf6f8ebc5346b8737e317c7c534a1fa41e  before-a/top.png
f00b0ec90252ac53b46f9949f609e726db36f01a945532a22b1a69a0009bfc0b  after-a/0-start.png
7ab1ab23a4c281a3066f71f2f78d4492e2c51439bdd8022762c2c3c7151313b1  after-a/actions.jsonl
f99a1500d09ed1856bd62ae16b86d6a1426acdd321879085f4e770d645f56365  after-a/after-play.png
f00b0ec90252ac53b46f9949f609e726db36f01a945532a22b1a69a0009bfc0b  after-a/back.png
cb8436b880b71c436ed98c56e04a0ec0da5e813940dd0d535d912e02f4f01e5b  after-a/blur.png
64f68ce65df50ff1759075d5b42fa1d2b512e563e3b5671c9ef46d19d6776452  after-a/cross.png
12ddc4d8e6ca9b842f87a1717f9ff83a4345ac9d48e2d0f42c5c2de4bc67b570  after-a/cycled.png
82a57ab831dbd76329d19cdccf1178f213314ffbba317200f061cfd512558d14  after-a/deck.png
08d585adc7b2d14bf823c7e3859deb28867c7ce0e94802c2c71084698044cc51  after-a/divider-hover.png
98a80ba09396567c83d931b0d1135ff54902428fd1db4377cf210bd897f57d5b  after-a/edit-before.png
05b421d6b34ec5e4f3a1dbb5d5f31f719bc69bd6167643b131e18a3e47069955  after-a/edit.png
4710f245c23017786018f27d6e18963c02aced687ceb8023ca9dd8e5f13a2907  after-a/empty.png
ae879915b474a68202425a8b861af69e405552dbce99f8ea43d930a5ee6b9cf3  after-a/final.json
cb8436b880b71c436ed98c56e04a0ec0da5e813940dd0d535d912e02f4f01e5b  after-a/front-fit.png
751bbfcebb46b045684df87166e52671caf5e0a37a8332ce454447cf7139c41c  after-a/front-other.png
27ac257961ee72cbb8f945b42005b31c68506c7e354bcddda15a710511ba8bd6  after-a/front-pan.png
cea24ec7446fb26d0b748716afddd623d18a29056a2a3707e84f076ab0c351a0  after-a/front-z1.png
df034340b1a566084351d30966f2145fac6c4c0e001e8a43bc800d8405da6b2e  after-a/front-z2.png
cb8436b880b71c436ed98c56e04a0ec0da5e813940dd0d535d912e02f4f01e5b  after-a/front.png
98a80ba09396567c83d931b0d1135ff54902428fd1db4377cf210bd897f57d5b  after-a/hall.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-a/initial.json
5b8c2dc76c131abbfec87d0343df40cf00bb2a48908938b7d5df366e6123f74d  after-a/loft.png
e41ba96a35c0c0dde177b4c9048418bbb4d3c2794814ed9f3f103b7cc1b098be  after-a/manual-front.png
56721c56672f7974a0c1e25fe5f03ca8e395a2e308477d1b0dd7ccbf7ba1514c  after-a/manual.png
4a3ca8d782009dd414da7dce4db5babe3a1026d848f0a98bc31da1e83eacb2b1  after-a/narrow.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-a/navigation.json
6af0be89a243d50765e736edfd1db4a82db2fbe4071cda33ca43a0e01f19f453  after-a/paint.json
e22a9ea8cd1f708fee7392a9e1759c9f9a42af3f59788161fb86962dc3487537  after-a/pause.png
52b147dace59ef73fef5e77a257fed191d5bf6455fee5edbb37fd7f6373e904c  after-a/play.png
ae879915b474a68202425a8b861af69e405552dbce99f8ea43d930a5ee6b9cf3  after-a/project/project.json
c7e47bd19c4e5ce5ca625286d54bfdc19aa98a120eaa2e634bb6e65329acbb0e  after-a/redo.png
64f68ce65df50ff1759075d5b42fa1d2b512e563e3b5671c9ef46d19d6776452  after-a/released.png
cb8436b880b71c436ed98c56e04a0ec0da5e813940dd0d535d912e02f4f01e5b  after-a/reopen.png
16a49de46b9831b40c8266d533cc44d5666fad1564f7c7d70b98978ed06278d9  after-a/result.json
4897d0dde21c855751ed459c90ace6d1e11e7c6259d025b6e366ece165d599bb  after-a/short-hover.png
8e4f3063e402e29df981ed71a36a6d49aabdf1eda8c06dc291e4c338e6f0c202  after-a/short.png
b0ccd13e1f576240f69ddda15cb363d51846be57939099bd60c8407421480344  after-a/side-fit.png
b0ccd13e1f576240f69ddda15cb363d51846be57939099bd60c8407421480344  after-a/side-other.png
b201168d558ec09b2d3bb79a1dd6a9e6f50ca825885ce0860b5ca176e71699b7  after-a/side-pan.png
4d61e081a41c300c8ceaa790334d9eafcd44a00df18675cd984d9c16aaf30df1  after-a/side-z1.png
5e3ac6aa92075b852d4ac3252e3b049704b649d0022bc0dba72fe29e2635ac6e  after-a/side-z2.png
708b7cbc0fec9c855ce68b0b0207a75752dbcf1c91642ead8f5f1377bcfdd8fb  after-a/side.png
28ae324805c1fd094ff32ebcec665b4a44ab2e16398f3cad51a7f9f09983212c  after-a/space.png
3d275c4bb215fb628c97245fcd5bd4d209f037c9f856d912cfdbbf91cb61f024  after-a/step.png
1fbac9e48f69db9f03046f155815792992e7e3392332b3a67f70bb01f37c8402  after-a/stop.png
f00b0ec90252ac53b46f9949f609e726db36f01a945532a22b1a69a0009bfc0b  after-a/stopped.png
c16afab06d8d8a8bb21d0d7a83450417d941ac56bde2d47467beca4f72321395  after-a/tab.png
b1d483a4f31b88fb1825f98712919b75f0a62e6aa65892d121fadc7b6dda61aa  after-a/top-fit.png
b1d483a4f31b88fb1825f98712919b75f0a62e6aa65892d121fadc7b6dda61aa  after-a/top-other.png
92825fe272422e28b78c07b6acfcf1b016cf643299089043e145a0f506512b5c  after-a/top-pan.png
39b90e4a92fe6bb0ca8cab4e545ab8a531f70913b2c6d14a795e8b247b136a4d  after-a/top-z1.png
7c9845df2abb60a9d205375e8c7b31fea511cb4a1e8175cfcdf326107c8cd3d2  after-a/top-z2.png
c1ba96a1f7a6f5bce803bde892ad8eac793033bd9356d86e5b26eaa744dfaa46  after-a/top.png
ae879915b474a68202425a8b861af69e405552dbce99f8ea43d930a5ee6b9cf3  after-a/undo-saved.json
fc82c1c1b7bbca4ca760f4c39ac4a47e84db7b56cbf644800155225ad0828633  after-a/undo.png
fc82c1c1b7bbca4ca760f4c39ac4a47e84db7b56cbf644800155225ad0828633  after-a/undo2.png
d13ac7ef58d6209e7859bfc1086cae3fc1b9b97009802b04fbaf93f968bf4114  before-b/0-start.png
43c09e141a2530993cb0ed3f1e7622b43e1f19d3b42bbf38e339319b560beb11  before-b/actions.jsonl
1725ef5f52bbd88f455c4be86f3464ea8ce4f63b6c965bad656874cf4f717954  before-b/cycled.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-b/final.json
1725ef5f52bbd88f455c4be86f3464ea8ce4f63b6c965bad656874cf4f717954  before-b/front.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-b/initial.json
408692765cafbf2651d6a76521e44d38ab5a304786416a60fd4c70790638afe3  before-b/narrow.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-b/project/project.json
5fba6826b0cb821a32cfd397d57d9bd2178f99eafaf8e906f0daddddc2fc3c58  before-b/result.json
f438e0592e9de27d448c5b5236490e98e866e5ce64feecba7f33d6a925191d3c  before-b/short.png
086510f210ffc5ed539098919a72dafd1ba9b5d09f8bb7a9cc59127194f53a28  before-b/side.png
4cba2cac348cdf5aeb06c131b43b79570d65ce0600c4d7b69337ea5b6a7d3812  before-b/stopped.png
2b7d64c0f5b4146f61a00ff83fab9d9b4e64df25014391d6d66c2cd2b2fb6891  before-b/top.png
4cba2cac348cdf5aeb06c131b43b79570d65ce0600c4d7b69337ea5b6a7d3812  after-b/0-start.png
3e2f46597be6f348f199fb7b53b346c5c7d3544246b313a278d0a1eaa80c865c  after-b/actions.jsonl
2b55bd72015b5ca53025dcf01454a8271be83ecfda0e103807467923cdffcdf0  after-b/back.png
6e20aa830113fdf75742041641e056236f98df7210b6054ea4f84ed7e70943ed  after-b/blur.png
a95a2313bdce26c52710ac151ab007cd0741e2a35ac9d882ecd94e6cd414ba46  after-b/cross.png
d77a2cf82cfe5ac5df6e9011c39ba8d7d8184d2a236d1678146fd6842013efd0  after-b/cycled.png
aa9080a87d9ee2bd1629a5abf78eb6d9137573e1689b4a11dd9a14a2edc3af34  after-b/divider-hover.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-b/final.json
6e20aa830113fdf75742041641e056236f98df7210b6054ea4f84ed7e70943ed  after-b/front-fit.png
44c008f770f6e64b596e937c12ffb30a1bc29185aefc2f78c888dbe712f08ffe  after-b/front-other.png
fa6059785a486e33dd2ef98aeac8cb3d162e70e2be067ab05becf118cd2604de  after-b/front-pan.png
2303cbd130521b7ca953fc945178c1f1de9bda23b25ddab480b9a92f8fe2c8e3  after-b/front-z1.png
e6ee7eaa8518778ad1c80facb2dc2bcae6739b0e7313e1a2b1b217fa0e148370  after-b/front-z2.png
6e20aa830113fdf75742041641e056236f98df7210b6054ea4f84ed7e70943ed  after-b/front.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-b/initial.json
962c3a56b7206c1daedeade706f7185f725168f7cfd3bede302f08919aaa53ae  after-b/manual-front.png
d77a2cf82cfe5ac5df6e9011c39ba8d7d8184d2a236d1678146fd6842013efd0  after-b/manual.png
7d3c2c54275d81084cbfd8b56ad923e5d4fa87c44986f3550da4f981331633e7  after-b/narrow.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-b/navigation.json
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-b/project/project.json
a95a2313bdce26c52710ac151ab007cd0741e2a35ac9d882ecd94e6cd414ba46  after-b/released.png
6e20aa830113fdf75742041641e056236f98df7210b6054ea4f84ed7e70943ed  after-b/reopen.png
d9b79f85dbc2d0141be8073dd30d77844e1d8dae283c84cd96cea0f7505e16d2  after-b/result.json
e01faa2fc3df5180e740dcd868de67382b9611af7560bd39ddaf47f8b10fbb91  after-b/short-hover.png
3458e6653425cf0745b86173e0e876bec633330e8bbee608cbffe7c850046d86  after-b/short.png
c9f8406ef0731e7ead6d69896e7f60d6af4988b95ad96e7ffe4436aeb4e807fc  after-b/side-fit.png
03d03df596107653fc3ec40bfee4669b43568f94a29af95aa04f35c53734245c  after-b/side-other.png
73b52771131101bb21f0371473a7806bda5a4fdb8b28758d958a31e702b8046c  after-b/side-pan.png
e1c7609f9368043f27abe9fda21de529465a789286055b4e5ef52dfad19412da  after-b/side-z1.png
987558f47afb358da89373501787ea960d0225a0cd45472d95c0fca0399e23a7  after-b/side-z2.png
c9f8406ef0731e7ead6d69896e7f60d6af4988b95ad96e7ffe4436aeb4e807fc  after-b/side.png
ffdb29bad7567366c80db505fd2bc3dc84d1f58eaf54ef197884ca7e76c115e1  after-b/space.png
4cba2cac348cdf5aeb06c131b43b79570d65ce0600c4d7b69337ea5b6a7d3812  after-b/stopped.png
6f65a1f9a32e8e2eefce279903d3073c095f26b2250448a42479835d7c323278  after-b/tab.png
747649d495834ba183d94abb610de899e98548e029bb473900745ce201c2d17c  after-b/top-fit.png
4523baa263ec378200b6f855718567307462ab22cbd56ed5f08b2de66d24a664  after-b/top-other.png
43d39aa07d9ff38a60caf46e0ffa5330fc37726d23ec1ab11054e20957f2e99b  after-b/top-pan.png
9e10cc8c8468c3db5ec5a39e4a3badbc543f187d55dfb024aa48c7a6c675db7b  after-b/top-z1.png
cb5aebc355b0ac3fdf0ee1e1933aa77fd38b956f9730297a82fa2cbafcf9b959  after-b/top-z2.png
747649d495834ba183d94abb610de899e98548e029bb473900745ce201c2d17c  after-b/top.png
7739fb2b69429a0afdb2d3d7f6248844fa8040d68cf6cbe7efa97cfedb3d3acc  before-c/0-start.png
61fc1fd44b610cd69bee5fbf197a547135d6711b751ae565bdfb840f216d8150  before-c/actions.jsonl
e41c7e0c7391766384a95c019a17803e526874b021fd67de39ed7a24a0e753a4  before-c/cycled.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-c/final.json
e41c7e0c7391766384a95c019a17803e526874b021fd67de39ed7a24a0e753a4  before-c/front.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-c/initial.json
efcf5740c3a3121492cbe9718148f370dfe2a4b38e1b7ba0c8c531a5d69b27bb  before-c/narrow.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-c/project/project.json
6b0449380c30e488b2104a5fc9e3a3f82d793da4b6cd236cef358a07ecb4236e  before-c/result.json
7eed46df6290a267bc03ee1f86d39551703a72bf06da6dc127f589cc88e644b1  before-c/short.png
7272772e1b4ef099bd9357ee192eae769b2bd117d0b4e049b60030e7e290d51d  before-c/side.png
7739fb2b69429a0afdb2d3d7f6248844fa8040d68cf6cbe7efa97cfedb3d3acc  before-c/stopped.png
8d480d5540f6662c8bf68c02d034e3430d8b9aba1ecffb682ab3e41eafec0f40  before-c/top.png
7739fb2b69429a0afdb2d3d7f6248844fa8040d68cf6cbe7efa97cfedb3d3acc  after-c/0-start.png
64a8d402395b633b1a59aa3e5108e785aa7b02b6156dbef8d9ca72e8f5811dd7  after-c/actions.jsonl
7739fb2b69429a0afdb2d3d7f6248844fa8040d68cf6cbe7efa97cfedb3d3acc  after-c/back.png
adf734e99ef4683b1cb84a104ac17167e0daf58df68568aef29df673972be4ec  after-c/blur.png
223986a3c8cfc6d0735354c9941943d546cf79a06c27071605de09ef959d3bad  after-c/cross.png
adf734e99ef4683b1cb84a104ac17167e0daf58df68568aef29df673972be4ec  after-c/cycled.png
c2fc4f886cabc59d274d45f1954061a1ea3aa15dfb6887f3baf3da456caaffd3  after-c/divider-hover.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-c/final.json
7d4406dae93dff34598ba1c6bd660a6da824ee655c7054216b7ac05eb089f3ed  after-c/focus00.png
7a6bdda788a890d12e8c71e7f927ff9aa073e95dd1df5d783063936c59fcb4bb  after-c/focus01.png
1a08ecb601d0e0ffb6df8f52a10eac6022a88d21749bde1b4a384d8fcc9a2d71  after-c/focus02.png
b65c38fdddc05671cb281345f5dc165c24411e8b0ab34f038f8059ba4e4385d9  after-c/focus03.png
70202f6a23a58e4bd8b728e015040abe35ba0d011c00119974b1a3f673f4cd93  after-c/focus04.png
2d4714811c793e703a510162bbaf6ff11dc72d017f55212d47aff5d974bde4f7  after-c/focus05.png
362981d0be11cde4762134dbb8adaedf888b2d6f31ae6f9a96b0a5cb03e32f9d  after-c/focus06.png
b0d9c4ffba820d9ab9e9085b93c14e4f33b96c04a8cd4ebbcc16e2616f989dd2  after-c/focus07.png
bc76bf04f0640495c4ec62972df7c4a54f076554f7d7715bfaf447348bcc2828  after-c/focus08.png
b4b6862f0418b8fd60de04f560746f8617f3206f671f74da243874efa1c0d8df  after-c/focus09.png
be4cd7a02d83685d3823d7ebc28410fcc1f3f0cf08dd5e3d520166fa1ed14739  after-c/focus10.png
9c673b939ac3eb0da5be9840f343a266d444930a24cc16438532f5af57890c6f  after-c/focus11.png
b1a9e284c66c34121b19ae7d32a96e7a8eac0d4f82a7486138e00ec7533105ca  after-c/focus12.png
6480e256729381336b050f1cf6e7d26e6a4341bb7601575d6f2ab6b862bc0c06  after-c/focus13.png
38c885643f82bb0bff2541dc7a8035d5af20508ce186e08b3b57feb20ba8257a  after-c/focus14.png
158353c465ab38da2ae2a7c29bdd28c18fb573f1781ccb6665d8a7ca0d02b3d4  after-c/focus15.png
5f736993c65575ef52c2469ffd7100d3ab3c8ab3a6e8b80ea3b8215ad7109662  after-c/focus16.png
4e770bfe84e35408d8aae5a6ac982dfad9dc14c87091bedb9a248f30757abd40  after-c/focus17.png
2d4bab1c46052d7e0010a570e3575cd2007f49e5231c2b85c1bc7cde7c93165f  after-c/focus18.png
9c673b939ac3eb0da5be9840f343a266d444930a24cc16438532f5af57890c6f  after-c/focus19.png
2fab8c5ed90236e349c3c33a3dff6d9d02beaa29a5048dc7d37e66deec4903db  after-c/focus20.png
c8578644a7658aba513401b56aad08b09fb272401714bdd2efe422af8699d970  after-c/focus21.png
e9d1d8f154f32e739d4860071f799e40632e2cc62deb74703c5f476f8a2f2c30  after-c/focus22.png
d51e27cb6f24959b167aaf4619168d533ddea8a83a36d32b20ba53af60d4a67f  after-c/focus23.png
adf734e99ef4683b1cb84a104ac17167e0daf58df68568aef29df673972be4ec  after-c/front-fit.png
562f892705d90e114aa8131d881d0e3f20cc876e4e03bf01f7697e451c767d82  after-c/front-other.png
7d8962bc6ab29e31f3b3626b4ac0e31d9972ecddf3e006999c970c2a31890914  after-c/front-pan.png
4ff862ec710ddaa94312fc8fececaeaaee59d98f18d4f525b7d54001b27b4261  after-c/front-z1.png
2cacdecc059dca50064c764e9b97fd434180b38d468f13918453383915884048  after-c/front-z2.png
adf734e99ef4683b1cb84a104ac17167e0daf58df68568aef29df673972be4ec  after-c/front.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-c/initial.json
231e5d47952253f81555aa3cb5b79154068c0592d05932b3f8627049e1e46687  after-c/manual-front.png
9c673b939ac3eb0da5be9840f343a266d444930a24cc16438532f5af57890c6f  after-c/manual.png
2530dca4a938dfae29c27cd779d3a8ab83825a7a243109376365295b07c74419  after-c/narrow.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-c/navigation.json
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-c/project/project.json
223986a3c8cfc6d0735354c9941943d546cf79a06c27071605de09ef959d3bad  after-c/released.png
adf734e99ef4683b1cb84a104ac17167e0daf58df68568aef29df673972be4ec  after-c/reopen.png
e3e712734041f922d0014f06714cd2bee696b18b39886f6bfffcb51be07419d9  after-c/result.json
d4d6a97351f37cec4d2d82b7cd97d7d6e2c96547c118e46a5d9233999a5faef1  after-c/short-hover.png
80f026884e9e65c9f791496b21b7bd7b669b77ea7cc05578dc2cf25bafff3d4a  after-c/short.png
b38d566c76395c12d55c791c58401ead1663f0a26ced4cf25de6e2bf59ca35c2  after-c/side-fit.png
6c24fcbb7dee0da39676cd5d183339e7b1ffe78ce96e885a860144adf2374ce7  after-c/side-other.png
175005a336fcc349b8006138d0b4ae5de4f6e806fdc216fc45c16555677cc445  after-c/side-pan.png
318a0bf982de62361fde53cf8c490fece0e83d9b587b2a19674982097442522f  after-c/side-z1.png
95897bb2d52a87da7acb960b191bf6a402bd1d41ab004872fbb456b1266e4742  after-c/side-z2.png
b38d566c76395c12d55c791c58401ead1663f0a26ced4cf25de6e2bf59ca35c2  after-c/side.png
156cd9346cf18d49051b068c6d303d55897455d90b084ce4009c10d3a7e1157a  after-c/space.png
7739fb2b69429a0afdb2d3d7f6248844fa8040d68cf6cbe7efa97cfedb3d3acc  after-c/stopped.png
d51e27cb6f24959b167aaf4619168d533ddea8a83a36d32b20ba53af60d4a67f  after-c/tab.png
156cd9346cf18d49051b068c6d303d55897455d90b084ce4009c10d3a7e1157a  after-c/top-fit.png
d16e4f90f374f8b6255ed674549783978f72ddac1d0fd0b6cf5786b7263ca5b9  after-c/top-other.png
8529140711197bdd91a9ab500bbcd6c657305d3460ec3ff0712391ae8e0042d0  after-c/top-pan.png
ccee7985c6e303d151e3cee459957a6e475c37778f14d981b901eb191f9b08d2  after-c/top-z1.png
900bff3df9d17b8391544c8f0752dd4fffafb6165cbb1607667124fb16ef287c  after-c/top-z2.png
156cd9346cf18d49051b068c6d303d55897455d90b084ce4009c10d3a7e1157a  after-c/top.png
3cfde3fab05c5994510dfe07c1c3cf4381d8a883924a02e84a8c71c35a4a027f  before-d/0-start.png
768449e76d76b5d9c3d72ee2f29aa2c765d804a834011511b365ec6ee7dcdb6e  before-d/actions.jsonl
49afd4a7ba328bac8efe767ed418dbbb3d4f580ac73a4a64ffb641793fda7f35  before-d/cycled.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-d/final.json
49afd4a7ba328bac8efe767ed418dbbb3d4f580ac73a4a64ffb641793fda7f35  before-d/front.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-d/initial.json
437249807ee5cb6c1dd765715cbd3f047d628430f24adc157dcdcfb7fb4a9e3c  before-d/narrow.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  before-d/project/project.json
9cf90fdd640b366229ecd50771697ce984f28a5dece1cfa2c01bf550f09cf452  before-d/result.json
947f61953dcc225f6ed449cce9836265a2fbb9ddf98ed40f2a9706df72477fbb  before-d/short.png
5c75d954115e4b2ba066dfc7692ce65b18396a61f152393ffbc2fcf62b07af0d  before-d/side.png
3cfde3fab05c5994510dfe07c1c3cf4381d8a883924a02e84a8c71c35a4a027f  before-d/stopped.png
1a92907eed1799b6d0417215b09c5a26991c37543c9ffba92c3cd34f8b21a549  before-d/top.png
3cfde3fab05c5994510dfe07c1c3cf4381d8a883924a02e84a8c71c35a4a027f  after-d/0-start.png
66c3c70202360f689b47375d50a8f81e22389d2758f141680b679a659b84087e  after-d/actions.jsonl
3cfde3fab05c5994510dfe07c1c3cf4381d8a883924a02e84a8c71c35a4a027f  after-d/back.png
3a351caaf7aa30b7030c2c62d0d6bbb6aa37c103108fe1b8abdf65ac18aa5b6f  after-d/blur.png
40f0d9c77bcc94bcafb63545a1fb58e9193712df13e8c61eddf67d59dffd7a51  after-d/cross.png
3a351caaf7aa30b7030c2c62d0d6bbb6aa37c103108fe1b8abdf65ac18aa5b6f  after-d/cycled.png
1d06b1cc82573697bc99ad948ef6a84413771a63767d29c02b5495deba17d8e9  after-d/divider-hover.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-d/final.json
f2b8205c0d3eb6640706f7c8f53aa6c921422f246fc3ffb8b6a2dcaa50c129cf  after-d/focus00.png
89f8a98238593851a7933ea9d8323694a98bcb9a578d22bb6bcbf00791ba8a2f  after-d/focus01.png
a8e7326d0224fc33b627f054dc64633916057f19da6cefb622ca218f252dc767  after-d/focus02.png
78f74da14445d9b28cdda8fdb9f4de705f94b9d66c359da8bce25f203c5ff57e  after-d/focus03.png
566a46adb373a9e8cc5c13bea5f2c1c1ce48369c62721246a00ffb6c4fcbb3fd  after-d/focus04.png
08866b8f8c024eeee223af50c43601c7968506d80040824d135d33cd8c5671e5  after-d/focus05.png
c90f617171ef517e26366eba1f7df80388c525745fa4a93c0edc8586cc42fb4a  after-d/focus06.png
84ae572102e2377954f70d2fee2c1501484e627f7fd3aadda171bb9bf902aa94  after-d/focus07.png
536e6ca7d7519fb7087a535d9950e9b4f21231f9590c86b533bc2cb03db157c9  after-d/focus08.png
cfe56417951921da7cd68efebed4874a4d6f2f8ce697955b938978c2326e93af  after-d/focus09.png
ecc6757f5b1e7c6813d544f24295aac834bac9673256815109f62633ee202090  after-d/focus10.png
ce9d8a4a6412b91067a8381afbb1a7bf57676c2814083fa4c9947043c1e7b875  after-d/focus11.png
9a9f2d6ac42b1ded419ad67d83d2318868349c3bbe7a11aedd90afbf1fb617a8  after-d/focus12.png
4398d6bca275550579969883e174c7e5e1ba0e2e74cf9186af7a08c2e0182f6f  after-d/focus13.png
6d32067621d7be5e2487c318387a59be28440d6d8b8103e56a52a077def8303a  after-d/focus14.png
a701e08024f8975346135f3c04155c4b58b067058e48f146a45a31e6db1f1521  after-d/focus15.png
52b2d266cbb200b4f26f7ef7455c0dc8d2dc92897c8634267cb02a9fe3e137c5  after-d/focus16.png
e63fa81f66c4c8978c4f27be98e747af1350e524d3cc946b20f9025101f60de9  after-d/focus17.png
b59b2cfbd46a973e6f3ad53ccd33e1a6b972c1149b2dbe2e0ea25cd60b02bc72  after-d/focus18.png
ce9d8a4a6412b91067a8381afbb1a7bf57676c2814083fa4c9947043c1e7b875  after-d/focus19.png
bec04bd271b32df82912e000f5f7d0b68070176d4fb067f4cb0046b10c12f2c7  after-d/focus20.png
2cd02c5fd7f447c8b8148a99399865870d746d36fdccd91a23e5db23e88ceaa0  after-d/focus21.png
2dfde95ad418e2ca068b9dc503ffc109352f1edef8ff231a94d2291875486440  after-d/focus22.png
34be36d633dade2f2f2218aa646ff810b78fbec01fad26b09ae16c7fe430cb11  after-d/focus23.png
3a351caaf7aa30b7030c2c62d0d6bbb6aa37c103108fe1b8abdf65ac18aa5b6f  after-d/front-fit.png
b74b1c5024e69149d82893ab77a632531d5322cb0c11f2c05ef2a4379b2e5680  after-d/front-other.png
11129d6d83fbacdc7e0f6306f0555e4cd7e836d95cd1da0d24c552fc3f9b03ce  after-d/front-pan.png
859a4d18c898a165d7b52c73fc67449fa414cbd5456df90a261553ec996ebf85  after-d/front-z1.png
eaa1c130e3bac2e7830b17aa71ccbfaa1fd1e716aaceed166e9e333d5cdb9d0a  after-d/front-z2.png
3a351caaf7aa30b7030c2c62d0d6bbb6aa37c103108fe1b8abdf65ac18aa5b6f  after-d/front.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-d/initial.json
6944c830448291cce7eb80d8d3323912364e384d0172f4f633dbe21c0b1ad7b3  after-d/manual-front.png
ce9d8a4a6412b91067a8381afbb1a7bf57676c2814083fa4c9947043c1e7b875  after-d/manual.png
a8d9db29412227c9427a3be13a1d15b2bcaa241c9a0e100dbc7c586b79e93ca4  after-d/narrow.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-d/navigation.json
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  after-d/project/project.json
40f0d9c77bcc94bcafb63545a1fb58e9193712df13e8c61eddf67d59dffd7a51  after-d/released.png
3a351caaf7aa30b7030c2c62d0d6bbb6aa37c103108fe1b8abdf65ac18aa5b6f  after-d/reopen.png
acd9ce0e63889def0f7cafc485b943316860a5dd7966fb2f36a39f5264d76877  after-d/result.json
1c0cff981e005f9a3ea895d7e336d3f158e45938d788a5d90b8a5e7874594ce7  after-d/short-hover.png
926f35e463f1f5565ae2a4216d5725920bd87d1611333f572c97e3aa87b58070  after-d/short.png
a8ad47edab5341850fa5acf2efb394f24b7499dbd2ec214683e4253d0c4085b4  after-d/side-fit.png
d6b19eb615a50501cc32e4a088032a9cd94b1f44b9eb85e27a93348c1bddc094  after-d/side-other.png
a7e4dfa9c4c8dec4378ab306a0f3a678e8900f5a45768ed8e461aa8924a5d9c0  after-d/side-pan.png
047d6e23bd1eeb929812ec776177e1fcaeb6457ef75ec274bf93e3a77af4f4c4  after-d/side-z1.png
be466defedc2bcdc7525154a17db54a947b68a692bd720a3fd42bde5be1abc41  after-d/side-z2.png
a8ad47edab5341850fa5acf2efb394f24b7499dbd2ec214683e4253d0c4085b4  after-d/side.png
a1ead4bf6ff7242ec094666fc75650036c55e297aaa31e2e367d3e922b474b92  after-d/space.png
3cfde3fab05c5994510dfe07c1c3cf4381d8a883924a02e84a8c71c35a4a027f  after-d/stopped.png
34be36d633dade2f2f2218aa646ff810b78fbec01fad26b09ae16c7fe430cb11  after-d/tab.png
a1ead4bf6ff7242ec094666fc75650036c55e297aaa31e2e367d3e922b474b92  after-d/top-fit.png
4feef8a7f71e1b295ac3e754aaaf741924eb6b29945d540d77aae72fb7ac2dc2  after-d/top-other.png
1c4e8bf81cd34a009a66c4a4b9f5bbefffbabc7e43a5232df30703add8f3174d  after-d/top-pan.png
b03570ab77aff526e7833f9b5027eaaa3e09f9206e56c3f8cca99268fe21087c  after-d/top-z1.png
b05bec424f3ba375a14ae3bac8b9efb7055fdecccc11150af5b050e84d560b2d  after-d/top-z2.png
a1ead4bf6ff7242ec094666fc75650036c55e297aaa31e2e367d3e922b474b92  after-d/top.png
f00b0ec90252ac53b46f9949f609e726db36f01a945532a22b1a69a0009bfc0b  recover-a/0-start.png
650d0a07c7f4eceb3b525ca7f356d0cf937deead0449316fdc3a797823cd74c4  recover-a/actions.jsonl
8381e081e06b4a6c90d02b1c2af5b86a198313ab2dd8f2bba4a71fdd268e2bd4  recover-a/deck.png
ed308154a77ff8135907c376e0b282fa6c5a89a652bcb468243ff3647806d1b4  recover-a/empty.png
c1ba96a1f7a6f5bce803bde892ad8eac793033bd9356d86e5b26eaa744dfaa46  recover-a/enter-restored.png
b3a3495b4f2b6aa7ac4e184d9796c0beee11028cb25ad32045e0a620c99b447d  recover-a/enter-tab00.png
f75d1fb6d6ed39247227d713dceb75e3d0abcd3a92680890c70f97c3d9d48272  recover-a/enter-tab01.png
962ec416e96d9a03c9c47e45c1b6c409e468763a40d5b30f0c8b0eddb8a32e30  recover-a/enter-tab02.png
23d8156966480eb607be7ae7c3214220ae76db7a36cc8b028a597ed388ff0679  recover-a/enter-tab03.png
3c1b733c4128d8c7f53bb348dc0cac12b81271134fc2729092aaf7d5bb68b6d1  recover-a/enter-tab04.png
553a336476ee0b1ee806fcf04bc16decfb403e491929a12c9df9872c148bdd39  recover-a/enter-tab05.png
f2b87a3a6352f2e58b6b41f9210144c2b5f5caddabae8e3a44a69014da9f2864  recover-a/enter-tab06.png
0e96cc01e6b450c0bd0de821143ae7107884bc89e3e88ec3a81ab987d2b509a4  recover-a/enter-tab07.png
de55aabb4c94a3c443699ed4a468d924746ae8420a8a64aa1b30ca8980186e03  recover-a/enter-tab08.png
5a923f8ad3d04f139b8d10dcb73ca7b88d37b375fbc2fe495bbc08138d1c7df2  recover-a/enter-tab09.png
ce383cae9fb7d815bab8107f8745678f1c12fdba17c0763836ee2a2c54f3e1ee  recover-a/enter-tab10.png
d9134d138eb197cbd8048bb8480356bacd13562732a2d4f2ead37f615bb411d6  recover-a/enter-tab11.png
e9cecde58d01ed3a1fd0cac6efbb8e4066cbd7d94e7fdbf95e0849b0f1a39e4a  recover-a/enter-tab12.png
45bb6b9902c1cc55a4a78db2a656d239f104733524ccfc1501916976b90b323b  recover-a/enter-tab13.png
eeffe07894c153ba06276130de7187f083519b003737ca361994289e7ecba2fe  recover-a/enter-tab14.png
e03021295c13ea795ead1b694e04f8bd4239e68121fca42256a6d1a24edc7117  recover-a/enter-tab15.png
b817f6eb9abefc715bc148330338a86f971230db88bbe2db32cc214214855194  recover-a/enter-tab16.png
11accff53d8a1ecdc4307ef8a3b4cc9b1f1d5c975199cb47905a7d681baa688d  recover-a/enter-tab17.png
b7cedb97b7323fe22e4624218edf010c25926d0ef25fec2d54125664654fb0e9  recover-a/enter-tab18.png
d9134d138eb197cbd8048bb8480356bacd13562732a2d4f2ead37f615bb411d6  recover-a/enter-tab19.png
d6860099e80e5d7f1a850b1a3a2b606e5549f0e876ec13d89c5f5012c31a8fbd  recover-a/enter-tab20.png
d91e8e23d3b9c1b9884c309df3f774acaa09315e0bdba6dcdd50c188dd5b87c4  recover-a/enter-tab21.png
574a10b71df83c959db41df1af004e7359c2659f6fc9a1e5804137b595ba35bd  recover-a/enter-tab22.png
fbdacad9548c4e6db274cf2d628c8907071664049fd744c3977520b2df40fd7c  recover-a/enter-tab23.png
cb8436b880b71c436ed98c56e04a0ec0da5e813940dd0d535d912e02f4f01e5b  recover-a/front.png
1a56e23a20afe3e8c7b8b4aa2af447101c6680564ec013525ac4203cc87a3012  recover-a/hall.png
ae68680e764547d6dcdadc489711a569178d02384b54004178f7bec0e70ef920  recover-a/loft.png
c0f0850aff0f42130c0d8f7f2df380aec65e17d078acfc0f45992cc991165a35  recover-a/manual.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  recover-a/project/project.json
bae62951f4c80b261ab02837f0d7d950ad0888922ef508d41fefec4e43882dcc  recover-a/result.json
708b7cbc0fec9c855ce68b0b0207a75752dbcf1c91642ead8f5f1377bcfdd8fb  recover-a/side-fit.png
7ed5df7108f253765e4a6decfaa66a7e05df20f0702f9bec7c301bc02032454f  recover-a/side-manual.png
708b7cbc0fec9c855ce68b0b0207a75752dbcf1c91642ead8f5f1377bcfdd8fb  recover-a/side.png
c1ba96a1f7a6f5bce803bde892ad8eac793033bd9356d86e5b26eaa744dfaa46  recover-a/space-restored.png
b3a3495b4f2b6aa7ac4e184d9796c0beee11028cb25ad32045e0a620c99b447d  recover-a/space-tab00.png
f75d1fb6d6ed39247227d713dceb75e3d0abcd3a92680890c70f97c3d9d48272  recover-a/space-tab01.png
962ec416e96d9a03c9c47e45c1b6c409e468763a40d5b30f0c8b0eddb8a32e30  recover-a/space-tab02.png
23d8156966480eb607be7ae7c3214220ae76db7a36cc8b028a597ed388ff0679  recover-a/space-tab03.png
3c1b733c4128d8c7f53bb348dc0cac12b81271134fc2729092aaf7d5bb68b6d1  recover-a/space-tab04.png
553a336476ee0b1ee806fcf04bc16decfb403e491929a12c9df9872c148bdd39  recover-a/space-tab05.png
f2b87a3a6352f2e58b6b41f9210144c2b5f5caddabae8e3a44a69014da9f2864  recover-a/space-tab06.png
0e96cc01e6b450c0bd0de821143ae7107884bc89e3e88ec3a81ab987d2b509a4  recover-a/space-tab07.png
de55aabb4c94a3c443699ed4a468d924746ae8420a8a64aa1b30ca8980186e03  recover-a/space-tab08.png
5a923f8ad3d04f139b8d10dcb73ca7b88d37b375fbc2fe495bbc08138d1c7df2  recover-a/space-tab09.png
ce383cae9fb7d815bab8107f8745678f1c12fdba17c0763836ee2a2c54f3e1ee  recover-a/space-tab10.png
d9134d138eb197cbd8048bb8480356bacd13562732a2d4f2ead37f615bb411d6  recover-a/space-tab11.png
e9cecde58d01ed3a1fd0cac6efbb8e4066cbd7d94e7fdbf95e0849b0f1a39e4a  recover-a/space-tab12.png
45bb6b9902c1cc55a4a78db2a656d239f104733524ccfc1501916976b90b323b  recover-a/space-tab13.png
eeffe07894c153ba06276130de7187f083519b003737ca361994289e7ecba2fe  recover-a/space-tab14.png
e03021295c13ea795ead1b694e04f8bd4239e68121fca42256a6d1a24edc7117  recover-a/space-tab15.png
b817f6eb9abefc715bc148330338a86f971230db88bbe2db32cc214214855194  recover-a/space-tab16.png
11accff53d8a1ecdc4307ef8a3b4cc9b1f1d5c975199cb47905a7d681baa688d  recover-a/space-tab17.png
b7cedb97b7323fe22e4624218edf010c25926d0ef25fec2d54125664654fb0e9  recover-a/space-tab18.png
d9134d138eb197cbd8048bb8480356bacd13562732a2d4f2ead37f615bb411d6  recover-a/space-tab19.png
d6860099e80e5d7f1a850b1a3a2b606e5549f0e876ec13d89c5f5012c31a8fbd  recover-a/space-tab20.png
d91e8e23d3b9c1b9884c309df3f774acaa09315e0bdba6dcdd50c188dd5b87c4  recover-a/space-tab21.png
574a10b71df83c959db41df1af004e7359c2659f6fc9a1e5804137b595ba35bd  recover-a/space-tab22.png
fbdacad9548c4e6db274cf2d628c8907071664049fd744c3977520b2df40fd7c  recover-a/space-tab23.png
c1ba96a1f7a6f5bce803bde892ad8eac793033bd9356d86e5b26eaa744dfaa46  recover-a/top-fit.png
d9134d138eb197cbd8048bb8480356bacd13562732a2d4f2ead37f615bb411d6  recover-a/top-manual.png
c1ba96a1f7a6f5bce803bde892ad8eac793033bd9356d86e5b26eaa744dfaa46  recover-a/top.png
e4ad0218a7ed7acbafd0c0447d2806d6af65aa0ae01a6c14f094a5645eed152e  wheel/0-start.png
536152751e8973256938dadad4744345fc9616dac69a44c1af17131a8d931fc4  wheel/actions.jsonl
fdbee07cdf7b0a10c773691614f44465278fc887326888470f5344de43a6572b  wheel/before.png
6a6357b8bd79d774ac61cbb08515458829d4609702a1e29d410c4ec79b710152  wheel/foreign.png
f6af291a509f176c00fa77aad6e646a5124c204f5a790023fccd902cc4487cb6  wheel/mixed.png
734d9b172fd1911747478ee9d5d08e01fb8fd959619cbae627e8e7acccd584f3  wheel/project/project.json
e0a244a9a6a54b252e2ead71731debacf9e4cc400065a016d9cbb058c8ebd5be  wheel/result.json
62d72ccc4f4f932b91caa5f91e102b2dc56935586d6e5ba093bba63e8a1b24f4  wheel/tail.png
f00b0ec90252ac53b46f9949f609e726db36f01a945532a22b1a69a0009bfc0b  ownership-a/0-start.png
37230126dce35e686c3c7a3a6bfefa0c0edfeeb1238e57cfc67a9a9260cf4e14  ownership-a/actions.jsonl
142ec3f4933fd1fb1b8851d268cd6408a3246b55130e2c0546447694fa98e80c  ownership-a/clipboard.png
b01d9b05b01367626b4cf48401fb8f7ad761c4303d6542f7119da4b89547aa09  ownership-a/door-cut.png
b691b680f15a26ab5899a1f7804c292191aede44b1568d89372e89cb00244bcd  ownership-a/door.png
b3a293488040075e2302dbb79b7e2850b6c2a18d6b26f2cea84442b202ecf1f6  ownership-a/enter.png
cb8436b880b71c436ed98c56e04a0ec0da5e813940dd0d535d912e02f4f01e5b  ownership-a/fit.png
46e9e2e90650f819ba3cda99a639db7314a1e1cc41ff6c1a57f2cb5d706e122c  ownership-a/focus.png
4dbfab8aee5275ce81dac0aae8a07f228590f99c88531776c616ca5e17e40f01  ownership-a/fresh-primary.png
1fb6b04e8dec9099922408d021804a2f91c34d1cd465b51d12bbf0da94e6c948  ownership-a/paint.png
0840ce644714aea0ae8dfbc2e9fd01b72a2f979f11d8b5db267948f11e0515e7  ownership-a/paste-held.png
92affd7914185d0595b96a518b07c8b7e07b26a51eaa3089a43f9a8b316037d3  ownership-a/paste-released.png
0840ce644714aea0ae8dfbc2e9fd01b72a2f979f11d8b5db267948f11e0515e7  ownership-a/paste-wheel.png
0840ce644714aea0ae8dfbc2e9fd01b72a2f979f11d8b5db267948f11e0515e7  ownership-a/paste.png
ae879915b474a68202425a8b861af69e405552dbce99f8ea43d930a5ee6b9cf3  ownership-a/project/project.json
911e9cc8b61ce92f6f88d2ee51597b8701dcb9cabf5bbf2d7ba6662796ace917  ownership-a/ramp.png
8c6ffc3b4bac02aa2acc86545b1b24eec2501e06702f7d5eba3ae93b0c0148d2  ownership-a/redo.png
2a5335c37a951da8c06f3deae4a19dcaa42d17c2514ee049401d7368d6404654  ownership-a/result.json
d48699b3638e6c003690700353c7e3778c24df27917c48c516ac8c86f082d5c0  ownership-a/saved.png
eb9b41d49dca6dbf380bd886d9b68cad83d500c8a8d889cfe1f16a76a906c0f6  ownership-a/side-door.png
c72d4ae6872c6c2f19680aab9caac0bc272a85fdc211d5967f2e5411eb93087c  ownership-a/step.png
38b7ebeeb70c3009c0ded7159bb089eb538a80c1d1edc5c6217a3e7e707267d2  ownership-a/top-cut.png
df1a4e81d7cf74968d618985e7bd8c19317248bf1f87f78176ec5f435ca4c42d  ownership-a/top-ramp.png
3b5f88a40d23c13d3862bdede910d51e5004dfc18abbf8fe195d0da5797d0b7f  ownership-a/undo-held.png
f971f3ccf751b9a663bca63e1307f75575931bba14fdeed27567d35961c249db  ownership-a/undo-release.png
f971f3ccf751b9a663bca63e1307f75575931bba14fdeed27567d35961c249db  ownership-a/undo.png
f00b0ec90252ac53b46f9949f609e726db36f01a945532a22b1a69a0009bfc0b  clip-a/0-start.png
1178e6569af60bdabd2b056e6dd8fac85b8ba40ea52b270025395ca8e8d8df2e  clip-a/actions.jsonl
c2176dc108f15db515f5ab0ccaacf018f1fba447b5ecba1923e32cb1a9ab09c5  clip-a/door-left.png
38a02fd1f961ca1b8bd52f7ba78b0ad265be0915a65f6070ef37e1a7d5e1d8a8  clip-a/door-right.png
6b5204255cb3617a9421ec8f6a06075bf91b79bc8f839557a80a4c77ec06b17a  clip-a/door.png
c1ba96a1f7a6f5bce803bde892ad8eac793033bd9356d86e5b26eaa744dfaa46  clip-a/fit.png
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  clip-a/project/project.json
97fff9694ca89e2fcd8cfb2a8d6a1077335ca309fb504bb66f7306f39e3b9d7e  clip-a/ramp-top.png
80a48f558308073b0ea841c7c1cfea23931543cc4589e0780739966755eec3d2  clip-a/result.json
b899d13c5be232b5b99e28c2aa6a95f9ee88fa1b5075f64aeddd482e584115b2  clip-a/step-bottom.png
2eb86305bf16433fc4a564a82a57fad93aaeafc48108b1df31459eb77a42b8f0  clip-a/step-left.png
4b589082cd5458a26e4ec21ec7dadeaeb61aed290c4caf72f68b9c78bd06aa89  clip-a/top-cut.png
2eff5f2d9f67a0965b9bfb0e85b82a4ff70737e5035755ab20c7b484597a31d8  clip-a/top-ramp.png
4cba2cac348cdf5aeb06c131b43b79570d65ce0600c4d7b69337ea5b6a7d3812  recover-b/0-start.png
2c82306dc7cc6d4fa3f03483d7c1f46ad89b59911a719fd0db87aac4501f469a  recover-b/actions.jsonl
79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819  recover-b/project/project.json
77808e95b867d59697e7f1ca7a6e7a8f2ed13228197ca7f8ae9847b7fe69b3da  recover-b/result.json
747649d495834ba183d94abb610de899e98548e029bb473900745ce201c2d17c  recover-b/space-restored.png
f9f21096e3774d369ced76c709cf2bb037ef73c83e35b2dcf64f49d0b84f68e5  recover-b/space-tab00.png
dd4eb455a5bb37d4c8bcd236476e072087f6ef570fd79f1a06da23477364d235  recover-b/space-tab01.png
0e8328794e29164e1717e448285bf056c35a704fd759a1f0502c3f6477fab53b  recover-b/space-tab02.png
909f559cc865579429b8f3665d53f28b796cb067174b0412d071a3b0e9bfe949  recover-b/space-tab03.png
1b3259ceaa283bd3d1f54c135543586e3e90d20eac3d237b51db0cbc25319d0c  recover-b/space-tab04.png
89f09f36a2d80f627841ac135506ca2cc9860e0965258bc1a41e0eddfa915eda  recover-b/space-tab05.png
8ff8cf3c35b06848a95b5a60a25d2c73ad8502b40cc84857428a37d0936a2f43  recover-b/space-tab06.png
07c4b6a47c26d2d47cb30aed261b14f2702351a27130be611df8256124d600f3  recover-b/space-tab07.png
960892527e9c921f6e3b4a1c74e014bcd10946c0460e2a7ea1c61615ca6f1e2f  recover-b/space-tab08.png
61ce1ddf81dabb63850590d726a665cc08a4b50155b8a942fca7c3c9259b7ae2  recover-b/space-tab09.png
814d809f11a57ae15c3e87fe1442904e55791c73e8128d091fabab8ea8a1e1ac  recover-b/space-tab10.png
addc8f6f079f5ca2bf07f9015119cc938c44a48940acdbfc16aab3c5ea8a6a4a  recover-b/space-tab11.png
1f6114599ac34722edfb48879d70eca3f649d74c393982a98575b8f7a98df666  recover-b/space-tab12.png
032b210c95f1a49050775e1487329f03eeca1b116012572fa9591a9a1df0aa53  recover-b/space-tab13.png
7bc0ca1eab61801fb015baadf0a713c153f9ead99e3ce0c6254ec1db47e372e7  recover-b/space-tab14.png
c6810b4c4154ad1e47d3b7b063956e39feef8ececabfbc959ac533c9bc815cc6  recover-b/space-tab15.png
bcd93ae7cfa8cfdd2b5dde26a85a4c90c32b03a9acc643092386607eed6c5564  recover-b/space-tab16.png
d8276b0266db47b5cda2145d82d354d456c40a6dbaebcbe10062a7779261ab56  recover-b/space-tab17.png
b6e51aaddcd7087346de063dc1cf36d969fbf22db55e5d4aba8e51958fa9935f  recover-b/space-tab18.png
addc8f6f079f5ca2bf07f9015119cc938c44a48940acdbfc16aab3c5ea8a6a4a  recover-b/space-tab19.png
af8f59cebd9223bfafef7c7aa7666250dd3a44d87776abd7ff6145f46633f0ef  recover-b/space-tab20.png
dbd9b69d36db05fd3f712e406f8efa93f080ae5cc8963d2c499349a391d81f10  recover-b/space-tab21.png
74466b810206229b08592ee7885e29ffef47c8b41cb1df0d9a844b6e3990e9f5  recover-b/space-tab22.png
607856a297f6f73ccfecab797524d006031c189268f4ac9a513a43daed5b6c1c  recover-b/space-tab23.png
addc8f6f079f5ca2bf07f9015119cc938c44a48940acdbfc16aab3c5ea8a6a4a  recover-b/top-manual.png
747649d495834ba183d94abb610de899e98548e029bb473900745ce201c2d17c  recover-b/top.png
956ccd5d5c5710ff7b8c68fcf8d5242166ac9a433aef04f7fee0955c3d1642f4  smoke/0-start.png
956ccd5d5c5710ff7b8c68fcf8d5242166ac9a433aef04f7fee0955c3d1642f4  smoke/1-empty.png
318b513738401a97262f55eef5d916757c7238d86dce0f656b59f0c4620cbc14  smoke/1-paint.png
16c048843b997cf904499d95aed2211b9fa119acb1d1f0fecc133301902e584c  smoke/3-pan.png
d0de7066b6ce26afb7111a1448201e8b86bbb4460a37280f4a0004824927ec96  smoke/4-zoom.png
e1b5c18760f6804a5f257b5c9a84c37bc79cd2920177183f454530d30fe0bdd9  smoke/actions.jsonl
cdb37094ebb5b1268e57656db9ec27fdf8cdc0914ad5235c9eb64d0d0065dcd4  smoke/project/project.json
b8b9dbeb9dcff7601b07d00c7a49e7865b3a5880256cf446c646e2ac700340ee  smoke/result.json
```

**PASS WITH FOLLOW-UPS**
