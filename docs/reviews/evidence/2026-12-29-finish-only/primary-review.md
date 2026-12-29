**PASS — PR #389, issue #334.** No owner decision or correction is needed. I found **0 Critical, 0 High, 0 Medium, 0 Low findings and 0 suggestions**. All required checks passed. All 13 new tests caught a compiled regression at an intended assertion.

I reviewed the owner’s exact-elevation option A for Russell’s delegated primary review, with the Second Lead managing the PR. I ran the review independently, without subagents. The changes keep Finish only in the editor session, reuse the existing cardinal-side gestures and reciprocal-neighbor rule, and commit a single explicit `SetFinish` per changed pair. I found no release blocker in the model, input handling, toolbar, persistence, or Preview behavior. [Owner decision](https://github.com/TrainerX493/BDRPG/issues/334#issuecomment-8175342484) · [PR #389](https://github.com/TrainerX493/BDRPG/pull/389)

## Revisions and evidence

| Revision | Commit | Tree |
|---|---|---|
| Reviewed head | `f7b7866a92fd077ee574c5138a5aa59690548ab6` | `d552eebf78df8374eb6169190735937c07f16cb8` |
| Current master | `005b4cf9f46a5f7132a005a1939452ed368b5b4e` | `6162faabed9340046981c916df262e2a5a616833` |
| GitHub merge trial | `0a0fb1a94e50767bae321ae9aee9954897c6733b` | `d552eebf78df8374eb6169190735937c07f16cb8` |

I checked `refs/heads/master`, `refs/pull/389/head` and `refs/pull/389/merge` at the start, before release and native work, before the tours, and before the final native check. The trial’s parents were master then head. All three detached checkouts were clean. Final refs (`receipts/refs-standard.log`) · Trial parents (`receipts/trial-last-rev.log`)

The retained raw evidence (see the durable archive index) contains the command and guard receipts (`receipts/progress.txt`), test names and intended failures (`receipts/controls.json`), and SHA-256 manifest (`ORIGINAL-SHA256SUMS`). `sha256sum -c --quiet SHA256SUMS` exited 0 for all 1,447 entries, including 565 PNGs. Manifest SHA-256 is `b833fad845f67f53f513294fe4a702d009e18b7dd4ca3b2cb019382d6e142193`.

## Verification

**Independent local runs.** Rust `1.100.1` (`20ddd0171`), Linux x86-64, four jobs, locked offline builds and tests, one Cargo command at a time. Cargo ran under `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 --`. The normal release helper applied its own guard. Free space went from 23 GiB to 19 GiB. I used private reflinks of registry dependencies only, checked for symlinks and shared hardlinks, and rebuilt the local packages. Each control had its own target. I removed those targets after recording the results.

| Check | Result |
|---|---|
| Root `cargo fmt --all -- --check` and desktop `cargo fmt -- --check` | Both exit 0 |
| `cargo check --locked --offline -p bdrpg --all-targets` and the same for `editor-model` | Both exit 0 |
| Desktop `cargo check --locked --offline --all-targets`, default and `--features remote` | Both exit 0 |
| `cargo test --locked --offline -p editor-model --test session` | 71 passed, including all 8 new tests. Log (`receipts/model-tests.log`) |
| `i124_paint_replacement`, `ordinary_elevation_routes`, `shared_finishes` | 10, 5 and 7 passed. Replacement (`receipts/replacement.log`) · Routes and finishes (`receipts/routes.log`) |
| Desktop `cargo test --locked --offline finish_only` | All 5 passed. Log (`receipts/desktop-tests.log`) |
| Desktop focused regressions covering ordered numeric input, exact heights and bands, Auto Wall, toolbar alignment, right-button ownership, palette and radial sectors | 59 passed. Names and results (`receipts/desktop-related2.log`) |
| `tools/build-desktop.sh` on trial and base | Both exit 0, normal release. Trial (`receipts/trial-release.log`) · Base (`receipts/base-release.log`) |
| `tools/verify-desktop.sh` on trial | Exit 0. 630 release tests, 12 batched-input cases, isolated portal cases and both expected portal mutation failures. Log (`receipts/verify-desktop.log`) |

Release binary SHA-256 values were `463483ef4ad5832e6ade19fc73e7fe57bc583946bc7f948c5aa1a3ca85a45e65` for the trial and `27d8f74e6b1b25535676d9646a8ad045f401aac21ddc4017fdfdb0ca843e2a5c` for master.

**Hosted CI.** I verified the actual checkout SHA after `git log -1 --format=%H`, job and step conclusions, pinned toolchain, commands, profiles, features and named test results in all four logs. Both Verify jobs completed `tools/verify.sh`, including host and `wasm32-unknown-unknown` workspace Clippy, debug and release workspace tests with warnings denied, all eight new model tests in both profiles, and three Chromium tests each. Both Desktop jobs completed formatting, default and remote all-target Clippy, default debug build, and debug tests with incremental compilation and debug info off. Each passed 630 default and 636 remote tests, including all five new tests in both configurations. [Head Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52457397364/job/162277832183) · [Trial Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52457403070/job/162277852990) · [Head Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/52457397324/job/162277832108) · [Trial Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/52457403088/job/162277852741) · Audit (`receipts/ci-audit.txt`)

## Independent probes and controls

The model probe exercised all four cardinal directions with two ID and insertion orders, signed heights, an inclusive `.70` rise, an unrelated Ramp, a Door, a Wall, nondefault dimensions and a fixed Start. It compared complete `MapRecords`, explicit pair IDs, allocation counters, directed links, permissions, reversed routes, undo/redo and reopened records. Separate cases covered reciprocal ambiguity, `.71`, level intent, a walled pair, an editable endpoint opposite a read-only floor and a roof obstruction. Probe (`receipts/oracle.rs`) · Results (`receipts/oracle2.log`)

The raw Bevy window-event probe covered both starting modes at the signed half-band boundary. Stationary Space plus release surrendered focus and committed the original stroke once. A moved drag accepted the toggle and canceled the stroke with revision 0. Secondary-button ownership canceled a held edge stroke, and a fresh press authored the expected pair. Probe (`receipts/raw2.rs`) · Results (`receipts/raw2.log`)

Each row below passed on the clean head and failed after compilation with exit 101 in the indicated disposable copy. Line numbers refer to `crates/editor-model/tests/session.rs` and `desktop/src/workspace/tests/finish_only.rs` respectively.

| Test | Injected regression | Intended failure |
|---|---|---|
| Model 1 | Repaint all incident pairs | 264, unrelated east Ramp became Step |
| Model 2 | Fall back to a nearby height | 347, `.14` incorrectly offered a change |
| Model 3 | Ignore level pairs | 395, absent explicit Step could not be authored |
| Model 4 | Ignore authored sides | 498, Door Ramp rejected |
| Model 5 | Ignore Ctrl axis lock | 572, off-axis edge replaced the intended edge |
| Model 6 | Include an interior rectangle side | 645, fourth edge appeared |
| Model 7 | Collapse horizontal Draw Size | 686, one edge instead of two |
| Model 8 | Suppress Fill while the option is set | 735, ordinary Fill failed to erase |
| Desktop 1 | Show the checkbox on Fill | 93, incorrect tool scope |
| Desktop 2 | Fall back to committed height after invalid input | 137, a stroke started |
| Desktop 3 | Use committed height for hover | 237, zero highlighted edges instead of one |
| Desktop 4 | Remove the same-pass press block | 312, replacement stroke survived the accepted toggle |
| Desktop 5 | Suppress focus surrender on Space plus click | 397, checkbox retained focus |

Six additional compiled controls caught one-way uniqueness, an expanded `.71` threshold, equal-finish repaint, lost wall intent, rejection of an editable anchor opposite a read-only floor, and lost roof-obstructed intent. The accepted-toggle control isolated the replacement-press guard. The session and canvas both cancel strokes, so that control alone cannot establish which cancellation path ran. The independent session probe also checked direct cancellation. Patches, logs and hashes (`ORIGINAL-SHA256SUMS`)

## Native editor and Preview

Private headless Sway delivered pointer and keyboard input to the release editors. The matched runs used dark theme, `--view 0.5,0.5,56`, map 1, initial UI elevation `.03`, Freehand size 1, Intel Iris Xe, Vulkan, Mesa `26.3.1-arch1.3` and Sway `gles2`. All eight primary runs passed. The checkbox and labels fit, and the map stayed aligned at every size. The base outlined a cell. The trial highlighted one edge from both endpoints.

| Physical size | Scale | Base | Trial |
|---|---:|---|---|
| 1280×720 | 1.0 | [Hover](https://github.com/TrainerX493/BDRPG/raw/462e2e2cf0931cbb467bd7509871c3953f6b4e32/pr-389/before/1280x720-scale1.png) | [Hover](https://github.com/TrainerX493/BDRPG/raw/462e2e2cf0931cbb467bd7509871c3953f6b4e32/pr-389/after/1280x720-scale1.png) |
| 1280×720 | 1.5 | [Hover](https://github.com/TrainerX493/BDRPG/raw/462e2e2cf0931cbb467bd7509871c3953f6b4e32/pr-389/before/1280x720-scale1-5.png) | [Hover](https://github.com/TrainerX493/BDRPG/raw/462e2e2cf0931cbb467bd7509871c3953f6b4e32/pr-389/after/1280x720-scale1-5.png) |
| 1366×768 | 1.0 | [Hover](https://github.com/TrainerX493/BDRPG/raw/462e2e2cf0931cbb467bd7509871c3953f6b4e32/pr-389/before/1366x768-scale1.png) | [Hover](https://github.com/TrainerX493/BDRPG/raw/462e2e2cf0931cbb467bd7509871c3953f6b4e32/pr-389/after/1366x768-scale1.png) |
| 1366×768 | 1.5 | [Hover](https://github.com/TrainerX493/BDRPG/raw/462e2e2cf0931cbb467bd7509871c3953f6b4e32/pr-389/before/1366x768-scale1-5.png) | [Hover](https://github.com/TrainerX493/BDRPG/raw/462e2e2cf0931cbb467bd7509871c3953f6b4e32/pr-389/after/1366x768-scale1-5.png) |

The 85 actual saves produced five distinct normalized documents. Only array ordering was normalized. Ordinary Floor changed both #10–#11 and #10–#12 to Ramp. Finish only changed #10–#12 alone from either `.03` or `.44`. The `.20` click retained the exact Ramp bytes and the next Undo reverted the prior stroke. One Undo and Redo restored each finish. Disabling the option restored ordinary Floor behavior. The separate base `.20` run moved #10 from 3 to 20 ticks with its ID intact. Exact diffs (`receipts/diffs.txt`) · Saved hashes (`receipts/normalized.json`) · Input trace (`receipts/trial-3/actions.jsonl`)

Map 2 skipped the missing anchor, missing neighbor, ambiguous stack and `.71` rise. The north sentinel changed alone, and a repeat left Undo available for the real edit. A fresh process opened the actual saved Ramp bytes, reset both checkboxes, resaved byte-identically and restored Step from the upper end. Floor IDs and levels, Start, allocations, unrelated finishes, Wall #1 and Door #2, and the 3250/2250 mm dimensions survived all finish-only edits. Unsupported targets (`receipts/unsupported/result.json`) · Reopen (`receipts/reopen/result.json`)

**Scripted Preview.** Six `--tour` runs used actual saved bytes, seed 334, 1366×768 at scale 1. Each passed all 64 frame, sidecar, PNG CRC and trace checks. All four directed moves on `10 → 11 → 10 → 12 → 10` returned `walk`, permission true, `moved`, and no obstruction. Both reverse paths matched within 1 µm. The right Step had two vertical intervals at x = 1.75 m. Ramp had eight diagonal intervals and zero vertical intervals. The restored Step and reopened Ramp traces matched their respective originals byte-for-byte. The independent compiled-map check also verified the unrelated Door links and the blocked #100↔#102 links under #103. Route summary (`receipts/route-summary.json`) · Trial Ramp trace (`receipts/tour-trial-ramp/take/trace.jsonl`) · Compiled links and verdicts (`receipts/links-trial-ramp.log`)

The standard `tools/native-check.py` ran last on the trial. Paint, save, pan and zoom passed with exit 0, `step=4-zoom`, `reason=null`. Result (`receipts/standard/result.json`)

## Review limitations and reruns

I retained the initial probe failures and corrected two missing fixture directories, a mistaken assumption that the actor could stand on #102, and a Cargo filter syntax error. The corrected runs passed. I excluded the first Fill mutant’s `unwrap` failure and counted the replacement mutant’s explicit assertion instead. No native run was interrupted. The review used scripted Preview traversal and real compositor input for editor gestures. Owner hardware, interactive Play, and Bend replay were outside scope.

The raw hover captures include a private path in the status strip. The managing agent should crop that strip identically on both sides before publication. I made no product edits, commits, pushes, PR comments, handoff or merge.

**PASS**
