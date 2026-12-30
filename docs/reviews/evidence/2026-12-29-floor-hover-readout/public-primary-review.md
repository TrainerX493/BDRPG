# Independent primary review of PR #400 / issue #399 · R1c

**PASS.** No unresolved findings. Second Lead manages the editor lane. I reviewed the seven changed paths and ran the independent local checks as the fresh ordinary Codex Xhigh reviewer. Scope is Master §7, UI Floor and Finish only, TEST-PLAN #399 and adjacent T8, T12, T17, #124 and #334 behavior. The parent #331 stays open. Physical monitor, Hyprland and touchpad pinch remain owner-only. Private headless Sway exercised compositor input on Intel Iris Xe, Mesa 26.3.1, gles2 with Vulkan editor. No owner input requested.

- Base `45b9885387ba8a7f66d1e86ef9f545e8f6acc76f`
- Head `e8226328e0e34ac64f5e4166a56583fdeb282064`
- Detached, clean actual merge trial `2cd4e2f816606f53095fd1a9d96423ad463ee9f2`, parents base then head, tree `cb4530cf732dcd96b4251fa1c81da53d8a5186cd` also the head tree. Live GitHub refs matched before execution, at every guarded stage and after the final smoke.
- Binary patch SHA-256 `d294c550bd048646ce27997c308e36a21d6b31e3611f1e4451ba523a220821cf` identical to the previously reviewed e02457496 against 79ec069. The 32-path incoming #387 patch matches on both sides of the merge, SHA-256 `01c602d2fd86b589ad78919ad82d99467ed8670d86fcca908b63e1b14cc4fbb5`. Only tests, proof, documentation and Verify changed there. I read the new Delete/Cut cancellation regression. It checks No, Escape and outside click across two maps, selection, clipboard, revision and a real retained Redo. No separate proof or model run. No changes to the author branch, publication, other ticket work or cleanup.

## Source judgment

The painter uses the existing exact Floor target and the same ranked visible column as Inspect. It distinguishes a unique move, a whole-stroke refusal, an ambiguous stack, and an independently visible floor. For Finish only it tries the exact editable cell and the opposite face, then uses the model's reciprocal unique neighbor. The label reports compiled Ramp in either direction, inactive authored Ramp, level, Step or the missing/ambiguous outcome. Stroke preview supplies the whole-click verdict. The existing map response and painter clip govern the hint. I found no ownership, model or persistence change.

**F1 Low closed.** In canvas.rs:1535–1647 the same ordinary highlight rectangle feeds placement and drawing. The Finish-only path unions both faces, all preview edges, their incident cells and the outside stroke. Selection returns its actual padded caption rectangles. The placement code tries the sides and available gaps before falling back or suppressing an unplaceable hint. The routed tests check actual backgrounds and highlights. The earlier wide-footprint overlap is reproducible with the placement-only control and clears in the current render. No remaining defect found. The routed absence helper covers the exercised normal prefixes. I checked actual refusal and empty transitions separately.

## Hosted checks

I fetched the live jobs, verified event, head, explicit checkout log, completed steps, toolchain and command scope against the workflows, and matched the raw log digests to the supplied jobs.json. PR jobs used the trial and push jobs used the head. Desktop ran Rust 1.100.1 on x86_64 Linux, dev build, fmt, both all-target Clippy commands with warnings denied, debug tests with incremental and dev debug info off. Each passed 670 default and 676 remote, zero failed or ignored, all 13 assigned names and the additional cancellation test once in each configuration. Verify ran tools/verify.sh, the MH1 source-pin section with 20 OK lines, map_work::every_map_keeps_what_the_model_says in debug and release, and three Chromium tests per run. No local duplicate of those hosted tests. The extra audit initially looked for a full path prefix absent from the relative-name output. I checked the actual section and exact manifests instead.

- [desktop pull_request · run 52635904473 / job 162885462771](https://github.com/TrainerX493/BDRPG/actions/runs/52635904473/job/162885462771) · `295ba22fb807ca81208829874e3c4f7fb986504b20939e3c093cc50d9e8f1f72`
- [desktop push · run 52635899920 / job 162885448493](https://github.com/TrainerX493/BDRPG/actions/runs/52635899920/job/162885448493) · `da47b5ca6b4e33ff57395e598bce028026c8b538c7a2ff062c786e268be8dea9`
- [verify pull_request · run 52635904556 / job 162885463123](https://github.com/TrainerX493/BDRPG/actions/runs/52635904556/job/162885463123) · `d2897cc2fcef791528c306d2187b07b2788deb950a5799493022cfd8bf2f3de3`
- [verify push · run 52635899918 / job 162885447969](https://github.com/TrainerX493/BDRPG/actions/runs/52635899918/job/162885447969) · `49902f30228f5adb72167749d5b6c62783a1fb2986f818c38791299058b7dbdb`

## Local execution

I independently checked the registered old detached R1b worktree, marker, private target, absent symlinks, pin, options, manifest/config identity, 648 cached registry packages and original logs. I verified the original report and five positive log SHA-256 values in place. Reflink-only copies in historical-r1b are receipts only. The original 202445880-byte editor inode 33135229 with two links became copy 33170793 with one link. The 116295784-byte test inode 33135389 became 33170794, both single links. Source and copy hashes matched before checkout and archived hashes matched again after execution.

- Old editor `f1a1aa1d836d3cc72ac851b6bce90db020326f81e16283da6601f3896c356811`
- Old test `43b2e1aab0429f57633a2d913ec7f4aadf587ca0b9c43ca41d0ff00c4cc5eed6`
- Current editor 202458280 bytes `509171136959a9e611725b4b1eaaf3e5569ee6b4f2adceb7f83e09a59d104852`
- Current release test 116326608 bytes `2bbf061c2c0415e1762445f98aae195cc3083994c2d64daf2bd6eec8ae32f9a8`

After git switch --detach to the trial, the normal same-PR warm release recompiled bdrpg-editor. I verified build.rs output BDRPG_COMMIT and BDRPG_DIRTY=false and the embedded trial. No credit transferred from the earlier release or types. Pinned rustc 1.100.1 (20ddd0171) x86_64-unknown-linux-gnu, LLVM 23.1.5, desktop lock SHA-256 53c3399424b46e2dd389e542f3a71de5d7973530d0dcd2411a839644aa90299e. Offline, locked builds, four jobs, one Cargo slot at a time, systemd MemoryMax 6442450944 and MemorySwapMax 0. Stock verify-desktop passed 670 release tests with all 13 names and the cancellation case, 12 raw-input combinations and isolated portal including intended failure and cancel assertions. Both standalone all-target checks passed separately.

- -- --check · `cwd=desktop systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- rustup run 1.100.1 cargo fmt -- --check`
- exit=0 seconds=18.724 min/statfs=[8051159040, 9069326336] end=8051159040/9069326336 scope=run-p3091748-i3086895.scope log=ad26e20f0dee7d6aa9f327b475074fc6cbba5fa7340807363b598dbcd7b6a52a · `cwd=. tools/build-desktop.sh`
- exit=0 seconds=81.610 min/statfs=[7947456512, 8965623808] end=7947456512/8965623808 scope=run-p3092079-i3097810.scope log=0c62faa80cf5687714833eb91587b5f7b053fd8326d33b2e0a85949cdf4798a3 · `cwd=. systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- rustup run 1.100.1 tools/verify-desktop.sh`
- exit=0 seconds=1.636 min/statfs=[7947456512, 8965623808] end=7947456512/8965623808 scope=run-p3093818-i3098053.scope log=7defe833a62b431ed3820fa2abb5ca156f22d0c755d600893738e4572cdb9968 · `cwd=desktop systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- rustup run 1.100.1 cargo check --locked --offline --all-targets`
- exit=0 seconds=1.897 min/statfs=[7947558912, 8965726208] end=7947558912/8965726208 scope=run-p3093948-i3098083.scope log=f631e0897cea4a4153a1704e165573388c684ee62d12fe208967d0e50e903a39 · `cwd=desktop systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- rustup run 1.100.1 cargo check --locked --offline --all-targets --features remote`

The initial statfs was 9064673280 bytes and Btrfs estimated minimum 8046505984, below the historical 8062701568 snapshot. I checked live ordinary Plus allowance, process/slot, refs and both free-space readings before stages. I reserved 1280 MiB for a warm release including linker, temporary copies, objects and metadata, 896 MiB for stock, 640 MiB per type check, 320/720/576/768 MiB for each new control checkout/init/registry/compile and 128 MiB per named execution. Native reserves were 256 or 384 MiB. No assumed reclamation of preserved binaries, no cold duplicate or manual fingerprint changes. Sampled minima are observations, not guaranteed instantaneous peaks. Exact thresholds, commands, exit results, timing, hashes and samples are in progress.txt and the per-stage logs.

## Compiled controls

Five fresh registered detached trial specimens under separate registered disposable control worktrees {labels,missing,layout,caption,wide}. Each started clean with absent target. Each ran guarded cargo check --locked --offline -p bdrpg --lib --target-dir desktop/target, then received 4426 source-independent registry files (2251370449 logical bytes) from the current clean trial only. Checked lock membership, matching config, pin, regular files, size, mtime, hashes, distinct inodes and one link each. No local crates copied. All three local crates compiled on each guarded cargo test --release --locked --offline --no-run. Each assigned exact test ran alone against its specimen. Every accepted failure had exit 101, one failed test, 669 filtered, and the expected assertion. The clean counterpart was the current 670-test release run. No old labels specimen reused.

The first labels mutation prefixed “No connection” with “Unresolved” and the substring test passed. I preserved that exit 0 and separately removed the phrase in the fresh missing specimen. It failed specifically at pending.rs:1113 after the earlier draft and floor checks. The layout and caption edits shift assertion line numbers in the specimens. I checked the actual failed assertions and preserved the first runs when the audit expected a different line. No compilation or infrastructure failures counted.

| Test | Control | Assertion in specimen | Raw log SHA-256 |
|---|---|---|---|
| 1 `canvas::floor_hover::tests::exact_floor_readout_describes_actual_signed_directional_finishes_not_brush_intent` | labels | src/canvas/floor_hover.rs:366 | `540c47f6fdc6c19c851c6d18a8503cd1fc92325efce25d61cb89d6eec55a0bca` |
| 2 `canvas::floor_hover::tests::floor_readout_does_not_choose_between_stacked_connections_or_too_far_floors` | labels | src/canvas/floor_hover.rs:417 | `4e4c08de2dfbb2e9f478304c450983eb3737e9973960a17c9afbcd611adf04de` |
| 3 `canvas::floor_hover::tests::finish_only_readout_matches_exact_either_face_and_keeps_whole_stroke_change_verdict` | labels | src/canvas/floor_hover.rs:461 | `7d2bbf8a825ae62efa2970a7137bf10220f2d4e9a226fbdf8ea77fad2302ad7d` |
| 4 `canvas::floor_hover::tests::readout_layout_stays_near_each_edge_and_clear_of_target_when_space_exists` | layout | src/canvas/floor_hover.rs:520 | `90bf5181959abd98543bf6be68485a8788acfab49a1b1b795829c527b9accf19` |
| 5 `canvas::floor_hover::tests::routed_floor_hover_switches_and_clears_without_mutating_history_copy_or_input` | caption | src/canvas/floor_hover.rs:837 | `c36a7e1797e7d89e107f5055c51f60fd0732a0a84d7d4e0f768fe0836920a667` |
| 6 `canvas::floor_hover::tests::readout_layout_reserves_selection_caption_before_using_available_space` | caption | src/canvas/floor_hover.rs:554 | `216a5ecb49224e097edabf048edf4ef2cc328fb2baa5ce7e3d3b1ea0f68a808c` |
| 7 `canvas::floor_hover::tests::routed_floor_readout_reserves_the_entire_stock_wide_brush_highlight` | wide | src/canvas/floor_hover.rs:674 | `e4512f05df8ae5870c5b52d601452aacb1a4c9b381e42bb83f8c613a220554df` |
| 8 `canvas::floor_hover::tests::routed_finish_only_readout_reserves_all_stamped_edges_and_incident_cells` | wide | src/canvas/floor_hover.rs:747 | `50e9f7f96bd00c909103492c199831a6e36156cb6aae8010cf655f7a2608e3c9` |
| 9 `canvas::paint_hover_labels_exact_draft_replacement_but_keeps_other_tool_hints` | labels | src/canvas.rs:1983 | `61985d27bcd2ead32d8f0a0714930bd2e071a159a7de4e7d1fc390ec8051c86e` |
| 10 `canvas::paint_hover_says_when_the_whole_click_is_refused` | labels | src/canvas.rs:2034 | `3e0965f3d45833d733cd18b7eb251aa488ade81d5f9bcdffb6663b74c352d9a2` |
| 11 `workspace::tests::finish_only::finish_only_hover_follows_the_exact_pending_height_and_highlights_just_one_edge` | labels | src/workspace/tests/finish_only.rs:220 | `23b06d574048f83760c66b5f866da1b5653aabfb89a1ef71b8e942988fa34ba5` |
| 12 `workspace::tests::pending::a_stroke_that_could_move_two_floors_is_refused_from_hover_to_release` | labels | src/workspace/tests/pending.rs:1062 | `9dc1d65c2f1dfd1d08b36844a6082135b434e15704dc42b0531672ecafe9cddc` |
| 13 `workspace::tests::pending::same_band_hover_uses_the_exact_draft_without_an_edit` | missing | src/workspace/tests/pending.rs:1113 | `6de06fdc5c457826abffc74c9f93961860e0936f3c2b6e7e2fe4cc26e83fedbe` |

## Native

I rechecked the clean retained #398 release d68faca7d9469afabfe829b119c563f1f143f5ab, SHA-256 6e95b00d86dd8a6fd23a7dee591e1e9b618313ed27d7ef5796949c86af4f28db. Its 303 paths against current base are tests, docs, verification and tools/verify.sh only. Original binary and release-retry receipts, build recipe, lock and native harness matched baseline.json. Both executable stamps and five resolved runtime library hashes matched. The loader resolves /lib64 to /usr/lib64. Baseline was used solely for new interaction captures.

I independently reconstructed the old private fixture byte for byte from the published #334 project, source SHA-256 9d118fc000b919012f0be31d7e8ca1322f0f9ad12420c9e1e05a6bad41e65efe. All pairs used the same synthetic fixture, SHA-256 2aa9f07b50caa1fff7e974c30d691cff5b439bdff83043a44e2552f181941fd4. The initial calibration rejected my UI-formatted -0.13 CLI argument before opening. The CLI uses tenths, so -1.3 produced the intended -0.13 UI. Captures established each physical origin and 56 or 84 px cells. Both binaries used the same pairs.py steps, map 1, --view 0.5,0.5,56. All eight result.json files say passed, reason null. The outer wrapper exited 143 after one 1280×720 1.5× candidate native exit 0. I sealed its existing screenshots, event hashes, model saves and result separately without replay.

I inspected raw captures and matched the timed input streams by action and position. At #10 the west label showed -0.13 and Step to #11 at 0.17, east showed Ramp to #12 at 0.27. The other face showed exact #10 plus visible #12 in Finish only. Empty, leave and tool transitions cleared or replaced the label. Pending 0.13 showed replacement, level #32 to #33, inactive Ramp #30 to #31 and the stacked refusal where in view. In the 1280×720 1× Size 3 scene the stock outline spanned (480,298)–(648,466), and label ink spanned (594,476)–(880,487). At 1.5× the same label wrapped below the footprint in the 422 px pane. The actual selection summary remained readable and disjoint. Copy and paste preview used the selected floor. The routed clean test verifies clipboard contents, orientation, selection, retained revision and history internals.

The original paired route selected the Map List row only. I used a separate timed double-click on each row to verify map 2 and return, revision 0, #100 at 0.03 North Step to #104 at 0.13, then #10 again. The amb route showed reciprocal ambiguity on both faces, an over-limit east connection, no connection west and the 0.23/0.33 refusal. Edges used middle drags to bring #10 to each pane side. Narrow used a real divider drag down to about 410 px. The first wide stamp changed one edge because one finish already matched. The separate extra fixture added #36–38 at z=4 with .13/.43/.13 and two Steps, SHA-256 f1a8944379e27ab65fb4a4691cb4c0cab5f3ebc15061dc7f35c7156d12a4bc8a. Two actual outlines at x=592 and 648 and the label below them confirmed the multiple-edge case.

My narrow probe failed its expected new-floor assertion after I used the original pane coordinates. The saved model showed #31 moved to -0.13 at (4,0), consistent with the still-narrow dock. Kept the timeout and raw captures. The separate through run clicked (667,398) in the previous label area on the calibrated full pane and saved exactly one new #36 at (2,0), -0.13. No input interception observed.

Across all pairs the initial, hover-only, map-row and selected-hover saves were byte-identical to the fixture. A deliberate new floor at (0,1), 0.13 produced SHA-256 aea88c9465debe3f04eeecb958c449bed0c860ef0768e35397a35c84d643e197. Undo restored the original floor list with retained allocation, SHA-256 b1e8330eea318cc39a6ebce0e9cad75009172d3d2226d89086eb1a114c1b8b54. Further hover preserved those bytes and Redo reproduced the painted bytes. Reopen displayed #36 and its north Step to #10. The final native action was stock tools/native-check.py on the clean current release, paint/save, middle pan and Ctrl-wheel zoom. Status passed, step 4-zoom, reason null. No later native action.

Native manifests cover raw images, actions, model saves and results.

- amb.sha256 · `2243c98c7c1bb57d5651061793150ccb711a75806a3890d4c8765aea61c3c46a`
- base-1280x720-1.5.sha256 · `36026428b9343a0713827167a55aa31d093c02e4d1fb75c6960e02664fddfc51`
- base-1280x720-1.sha256 · `66ff4aea45689110f5262beb6cb0a55b587838e1059eb8d99f060e62b89eaa34`
- base-1366x768-1.5.sha256 · `48a645f1a25824df1acc7150cfe08e61edbf3227f15e8266e490a3cc8ceef0ff`
- base-1366x768-1.sha256 · `176fdb17a633650ce0aba66da9e0b2d66ce58c573ab552589455f6e431c560d3`
- cal2-1280x720-1.5.sha256 · `d4a61bd10d416e771790b3a91cab1516078c137ae20ae4c116427d472ef34b21`
- cal2-1280x720-1.sha256 · `56610354f9a4aa6318840c4dfa2dddfef4740078b85ab98b50f47e634a96e527`
- cal2-1366x768-1.5.sha256 · `87e849205f26be95c28f98414f81183166b0fd0d651059dff471cd00709de176`
- cal2-1366x768-1.sha256 · `9547e16758374b4331156c259f55235fadac20eafa022f86c8986e0a9bc2edd0`
- candidate-1280x720-1.5.sha256 · `337c952a6114155c17d667fe0093c3e3b7e9ae221dc9a2d88e57324091e9aa82`
- candidate-1280x720-1.sha256 · `4275f912eaf442d21d80197c14b06bfbe5d3f2bb6e1d06d3b148cc57842b8c35`
- candidate-1366x768-1.5.sha256 · `745b5d2ad550612f430b1874b05308ff49399839dbf07644ac0c012a705225c7`
- candidate-1366x768-1.sha256 · `7fc25089aa375f3befe84d1ee67698c0a0b1ccffba8c0e393de10fec010c7c83`
- edges.sha256 · `e3e4b0e43ba61894880915cad476cbbff14d70c75b2a29c1c6bc465188b83fcb`
- extra.sha256 · `28009e96665a6a962453dd5a638feaf06806b5aa03e32862928cb394793b506f`
- map.sha256 · `28c649294c5ae097c33a75fc867ff7a436f21b11f8704545a508f3af978c6350`
- narrow.sha256 · `b4cd56c3ce5ed141995e189a1a971329fbe53ce1ff9d108e0fff767008c0781d`
- reopen.sha256 · `57b690e31a5ba6317f89d23149c327e2d6cbc0cfab8f876754ba5ebc25dd0d9b`
- stock-smoke.sha256 · `0aaec5f2628409e41601b71313414c21a510169cc6223f84921888c110e2fdc7`
- through.sha256 · `eb2503ff15c85e23ff4aee090a5ab479304fa6fd64cfe35a48931cf1aa22f3ef`

Private evidence is in the retained R1c evidence directory. The raw screenshots and logs include local paths. The manager handles any publication. No cleanup performed. All required in-scope gates completed.

**PASS**

Raw primary report SHA-256: `f7bbd157ae38e66df5a35fe74c84da964c22b9ca1765a1e1c0c0f0123b03de9e`. Redacted only private output/worktree paths. The direct pinned fmt receipt was exit 0 / 0.632 s, SHA-256 `00702cea6186d5b89f7224d1c7570fced2c5de355c6d9ffc82ed392cc4635f2a` (the original report's abbreviated first command is retained as written). Native regular systemd unit exited normally with terminal turn.completed; no Cargo remains.

<details><summary>Independent reviewer brief</summary>

Complete the #399 independent actual review, exact current base 45b98853, head e8226328 and GitHub trial 2cd4e2f8. Verify exact hosted checks and prior source review. Preserve R1b historical binary/test artifact receipts by qualified distinct reflink; safely transition the existing same-PR private normal target to exact corrected trial and prove actual current affected recompilation and clean embedded revision. Pinned Rust 1.100.1/locked offline/4 jobs serialized 6GiB/no swap, forecast disk stages; no cross-PR cache or old specimen. Current release, stock, both standalone types, all 13 separately attributable compiled intended failures plus actual four matched native base/candidate pairs, supplemental required placement/ownership/model/history and final stock smoke. No product changes, proof work, publication or merge. Preserve all failures and report actual checks/limits.

</details>
