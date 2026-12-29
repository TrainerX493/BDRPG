# PR #396 independent primary review of #395

Second Lead's owner-authorized editor lane. Fresh Codex Xhigh reviewer, no implementation role. Read-only Geometry navigation, clipping, input ownership and compatibility under Master §7, UI Inspect the geometry and Test Plan #395. No kernel, storage, Bend, proof, hardware or broader P3 claims.

Master `1202b69735161b305410baf28c04d9da60442207`, source `e52c3371deedec2dffca69f5cc768fccb6a29781`, GitHub merge trial `0add997f07f086eebf72d0ffd2946f438157e9d7` with those parents in that order, tree `a6bf4f4898b33a050b4a5d71596b327a4b890fc9`. Local detached worktree. Receipts in `~/.cache/bdrpg/review-i395-e52c3371-full`. Exact commands, durations, exits, disk, quota and clean/live references in progress.txt, per-check logs named there.

## Hosted checks

I checked completed job steps and actual actions/checkout output, Rust 1.100.1 x86_64 Linux. Push checked out source, PR checked out the trial. Both Desktop jobs passed fmt, default and remote all-target Clippy with warnings denied, default dev build and locked unoptimized tests. 658 default and 664 remote, zero failures or ignored. All 10 new and two strengthened names appeared exactly once and passed in each. Both Verify jobs completed tools/verify.sh and 3 Chromium tests. No duplicate local debug suites or Clippy.

- [desktop-push](https://github.com/TrainerX493/BDRPG/actions/runs/52577446775/job/162685272046) — `ci-desktop-push.log`
- [desktop-pr](https://github.com/TrainerX493/BDRPG/actions/runs/52577457939/job/162685310089) — `ci-desktop-pr.log`
- [verify-push](https://github.com/TrainerX493/BDRPG/actions/runs/52577446869/job/162685272519) — `ci-verify-push.log`
- [verify-pr](https://github.com/TrainerX493/BDRPG/actions/runs/52577457937/job/162685310102) — `ci-verify-pr.log`

I read the ten source and correction reports retained by comment number. The initial inventory fixture failure and R1b primary divider witness failure are superseded by the final exact tests. R1c's distinct prior-visible and current-permission checks protect denied/stale middle presses, including the frame of Undo. The wheel plugin extracts Geometry-associated and ambiguous input before egui smoothing, then checks frame, layer, rect and image key. Pinned Bevy routes pointer/button events separately from wheel, which lacks a position. Batched egui results alone cannot establish OS event timing.

## Local results

Offline locked Rust 1.100.1, four jobs, serial scopes with MemoryMax=6G and MemorySwapMax=0. Normal cold release in desktop/target. Type checks have their own output. No cross-PR cache. Commands and actual exits below.

- fmt exit=0 duration=1.0s minfree=14241017856 free=14241017856
- default exit=0 duration=84.5s minfree=13782941696 free=13782941696
- remote exit=0 duration=49.0s minfree=13671387136 free=13671387136
- release exit=0 duration=641.2s minfree=12806848512 free=12806848512
- verify exit=0 duration=83.0s minfree=12686143488 free=12686143488
- base stage exit=0
- probe-compile exit=0 duration=1.5s minfree=12686143488 free=12686143488
- probe exit=101 duration=0.5s minfree=12686143488 free=12686143488
- probe stage exit=1
- probe2-compile exit=0 duration=1.5s minfree=12667322368 free=12667322368
- probe2 exit=0 duration=0.5s minfree=12667322368 free=12667322368
- projection-checkout exit=0 duration=0.5s minfree=12643328000 free=12643328000
- controls stage exit=1
- projected-checkout exit=0 duration=0.5s minfree=12643328000 free=12610691072
- projected-init exit=0 duration=3.5s minfree=12610691072 free=12610691072
- projected-build exit=0 duration=50.0s minfree=12525158400 free=12525158400
- projected-03 exit=101 duration=0.5s minfree=12525158400 free=12525158400
- projected-04 exit=101 duration=0.5s minfree=12525158400 free=12525158400
- projected-05 exit=101 duration=0.5s minfree=12480008192 free=12480008192
- projected-06 exit=0 duration=0.5s minfree=12480008192 free=12480008192
- controls stage exit=1
- continue stage exit=1
- projected-01 exit=101 duration=0.5s minfree=12483428352 free=12483428352
- projected-02 exit=101 duration=0.5s minfree=12483428352 free=12483428352
- projected-09 exit=101 duration=0.5s minfree=12483428352 free=12483428352
- routing-checkout exit=0 duration=0.5s minfree=12483428352 free=12483428352
- routing-init exit=0 duration=3.5s minfree=12483428352 free=12483428352

Release f79c07accb65761fa99ed13e15319fc9714c113a6c7115e344e12d915083dce6 size=202433152 compiled=443 bytes and compile records as labeled. Embedded clean trial.

2026-12-29T18:06:10+00:00 stock release 12/12 named + ['test result: ok. 658 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.38s']
Stock verify-desktop.sh also ran the 12 batched pointer/modifier modes and isolated portal success, failure, cancellation and control cases.

2026-12-29T18:06:16+00:00 baseline validated c03094893d09de3c11d201a1580bfcc394285140 clean embedded original commit; 442 docs/reviews paths, runtime library hashes matched; e628e3d20d9140bca33810051a3291ad634f4f5e57b30fd267d752b5a349c7d8 fixture 79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819

2026-12-29T18:06:18+00:00 survey executable ebb9fa50a9f75204bda05ff41a1a3612c3cda8413cd3a0af159389725a976fba

The first probe used an incorrect ramp intercept at x=-2 instead of x=-1. It failed at the first depth check (probe.log). Corrected survey2.rs compiled against the trial release dependencies with copied scene sources and appended probe only. Literal signed checker, ramp depth, off-center anchor, shifted edges, cropped door jambs, lintel, backing wall and step, plus 247 samples per draw order and four outside edges. See probe2.log.

## Intended failures

2026-12-29T18:06:18+00:00 survey executable ebb9fa50a9f75204bda05ff41a1a3612c3cda8413cd3a0af159389725a976fba

2026-12-29T18:06:48+00:00 survey executable fc34b7870a28db57c1ec383ed313b46704123169bd6d742266de621ceb0ca90b

2026-12-29T18:07:13+00:00 projected patch 905e4a0daa3ba75902b18100eb3b9e4ef671d6d8f14209eb057138fd7ba2f8c9

2026-12-29T18:07:25+00:00 projected reflink 4426 registry files 2251370449 bytes, manifest d9a66d4aad03ba13622063c332070db89ea3c38b0fd0b100493d7f00cc043a3f

2026-12-29T18:08:17+00:00 projected executable <worktrees>/review-i395-e52c3371-projected/desktop/target/release/build/bdrpg-editor/6add74087266c546/out/bdrpg_editor-6add74087266c546 7d9b69eb3c47009b525aaf9de93b373b22ec1bd5ed6ef27d4e7547a5902660b7 116188016 bytes compiled 3

2026-12-29T18:09:12+00:00 routing patch db413feac2b4a7d3e7a779f0fcddf4877303ed6e469b145bd80435a8d8605818

| Test | Clean release | Control, exit and first failure |
|---|---|---|
| orthographic_clipped_faces_keep_actual_depth_and_ramp_checker_in_either_order | ok | projected-01 101 src/preview/scene/orthographic.rs:696:9 32.44444444444444 != 11.5 |
| orthographic_clipped_subpixel_edges_never_paint_an_offscreen_border | ok | projected-02 101 src/preview/scene/orthographic.rs:1161:21 assertion `left == right` failed |
| orthographic_manual_extreme_navigation_is_bounded_and_fit_restores_sparse_map | ok | projected-03 101 src/preview/scene/orthographic.rs:696:9 0.75 != 0.5 |
| orthographic_manual_view_clips_real_ramp_step_and_door_openings | ok | projected-04 101 src/preview/scene/orthographic.rs:696:9 0.5062500000000001 != 0.5648437500000001 |
| orthographic_pan_zoom_anchor_and_fit_use_metric_coordinates_in_all_views | ok | projected-05 101 src/preview/scene/orthographic.rs:696:9 38.40000000000009 != 153.60000000000002 |
| geometry_middle_press_cannot_resize_previous_or_final_hover_dividers | ok | pending |
| geometry_navigation_resets_on_owner_changes_but_refreshes_manual_camera | ok | pending |
| geometry_navigation_updates_actual_texture_about_cursor_and_keyboard_fit | ok | pending |
| geometry_navigation_wheel_and_middle_have_one_pane_owner | ok | projected-09 101 src/preview/panel/tests/geometry.rs:1152:13 assertion `left == right` failed |
| geometry_wheel_does_not_scroll_foreign_map_list_or_leave_smoothed_tail | ok | pending |
| geometry_controls_fit_the_narrow_short_dock_and_resize_the_texture | ok | pending |
| geometry_waits_for_paste_stroke_marquee_menu_and_text_owners | ok | pending |

The first patch preparation stopped on an ambiguous replacement before compilation. I narrowed it in a new specimen. I also misindexed the control names by putting the extended tests first. The projected-06 log is an incidental pass of the divider test against a renderer control. I corrected the index and used the original compiled binary for the three remaining projection-group cases. The first continuation stopped when a glob included nonexecutables. The corrected selection requires an executable and matching SHA.

## Native


Pending remaining gates. REVIEW INCOMPLETE
