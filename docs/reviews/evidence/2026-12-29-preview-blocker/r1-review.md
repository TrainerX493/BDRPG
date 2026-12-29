<details><summary>Independent regular Xhigh primary review brief (scope)</summary>

Review exact #392 product cd58a29a and current merge trial 2bc12b35 from 62f98187. Independent source and matching CI audit, guarded local desktop default/remote type checks, normal cold release, scoped release tests, verify-desktop, independent literal authored obstruction probes and all 15 intended failures using separate current-PR control targets; matched private Sway native actual input and captures; stock native smoke last. Stop on safety refusal, resource limit or finding, no author/integration actions. No Bend replay, model/persistence changes, or other tickets.

</details>

Raw reports retained privately; local absolute paths redacted only. The manager will leave the rejected cleanup target untouched. No integration while required evidence is missing.

**REVIEW INCOMPLETE — Cargo refused to clean the disposable probe target.** I stopped at the requested safety boundary. The manager needs to resolve the cleanup refusal before continuing the review. I made no retry or workaround.

> error: cannot clean `review-i155-cd58a29-probe/desktop/target`: missing or invalid `CACHEDIR.TAG` file  
> note: cleaning has been aborted to prevent accidental deletion of unrelated files

The independent probe had failed to compile because I compared an egui `Vec2` with a `Pos2` at `literal_probe.rs:100`. I corrected the scratch source to use `center.to_vec2()` before the cleanup refusal. **The corrected probe remains unexecuted.** The original probe worktree, its target, and the trial release target remain in place. Progress and stop receipt (`progress.txt`) · Probe compiler log (`probe.log`) · Corrected scratch source (`probe.rs`)

### Findings

- **R1c-01 · Low · `docs/UI.md:141`** — The Show paragraph says it opens Outliner. `show_blocker` creates or retains the Outliner state and reveals the target, while the Project column can stay collapsed. An existing Find filter can also hide the selected row. The wording may lead users to expect a visible row immediately. Clarify that Show selects the object in Outliner and Inspector, and that a collapsed column or filter can hide the row. The manager reports a wording fix prepared for the evidence commit. I reviewed the pinned source only. UI guide (`docs/UI.md:141`) · Selection and framing (`desktop/src/workspace.rs:880`)
- **Verification limitation · `desktop/src/dialogs/save_tests.rs:895`** — The full release verifier failed with the long scratch `TMPDIR` on `a_double_click_does_not_close_the_question_that_it_brings_up`. The isolated test reproduced the failure with that path and passed with the default temporary directory on the same binary. The dialog displays the folder path, and the test assumes a fixed click position falls outside it. Path-dependent layout is a plausible explanation. I confirmed the environment sensitivity, and the stock verifier subsequently passed. The dialog code is outside the #155 diff. Initial failure (`verify.log`) · Long path (`long-path.log`) · Default path (`short-path.log`)

I found no confirmed Critical, High, or Medium defect in the reviewed source. The typed obstruction, exact edge and boundary checks, floor lookup, map and revision guards, and separate inspection selection path support the intended behavior. The missing independent and native evidence prevents approval.

### Exact revision and completed checks

The live refs matched immediately before the cold build. The detached trial was clean, and its tree matched the product head.

| Item | Verified value |
|---|---|
| Base / master | `62f981871d05b71fc0e14fcea9c1c05e1dc4a4b9` |
| Product head | `cd58a29adb26d87c3d38e7f21173d848a4ebdafc` |
| Merge trial | `2bc12b35bda9fa6c8ab86c7361e5dc35c0f89ed2` |
| Trial parents | Base, then product head |
| Product and trial tree | `9094077d29d649c4bb120a34dac8e6d2348afd44` |
| Trial release binary | `6e9082cca79a06ce6df978c2e110e3118d057b671986befaaa41d328ca479f97` · 202,299,168 bytes |
| Base cold donor | `0cab547a307d28999c77eb65aa57d4b3f78f4a988f60be9179982f0c057d0eac` · 202,279,728 bytes |
| Native fixture | `56c792ffa1b4dfb5bf28d2da9ec9613ae3190caa738c38c64169f0fd66ad7494` |

The base donor matched its clean source tree, embedded commit, eight configuration hashes, five runtime library hashes, and 130 memory-guard samples. The trial build recorded `BDRPG_DIRTY=false` and the exact trial commit. Live refs (`refs.log`) · Trial binary (`binary.log`) · Base provenance (`base.log`)

**Hosted CI.** I checked the literal checkout SHA, Rust 1.100.1 pin, completed steps, and test results in all four supplied logs. Both Desktop jobs passed formatting, default and remote all-target Clippy, build, and unoptimized tests with **636 default and 642 remote**. All 15 inventoried tests passed in each configuration. Both Verify jobs completed host and Wasm Clippy, debug and release workspace tests, and three Chromium tests each. I credited those runs for the matching suite and lint checks. [Desktop push](https://github.com/TrainerX493/BDRPG/actions/runs/52500992594/job/162422582299) · [Desktop PR](https://github.com/TrainerX493/BDRPG/actions/runs/52500998446/job/162422601865) · [Verify push](https://github.com/TrainerX493/BDRPG/actions/runs/52500992582/job/162422582330) · [Verify PR](https://github.com/TrainerX493/BDRPG/actions/runs/52500998618/job/162422602569) · Local log checks and hashes (`ci-summary.txt`)

**Local execution.** Rust 1.100.1, four jobs, offline locked builds and tests, one Cargo slot, 6 GiB memory cap and zero swap. The cold `tools/build-desktop.sh` compiled 443 packages in 10m 53s. Free space stayed above 16 GiB during the build.

| Check | Result |
|---|---|
| Desktop formatting and `git diff --check` | Passed |
| Desktop all-target type checks, default and `remote` | Both passed |
| Targeted optimized release tests for Preview, inventory, selection, and input | 296 passed, including all 15 inventoried tests |
| Stock `tools/verify-desktop.sh` | 636 release tests passed, all 12 input mode/buffer combinations passed, isolated portal checks passed, both portal mutations failed their intended assertions |

Default check (`default.log`) · Remote check (`remote.log`) · Release build (`release.log`) · Targeted tests (`scope.log`) · Stock verifier (`verify-stock.log`)

The first targeted invocation passed multiple filters to Cargo and stopped at argument parsing. I moved them after `--` for the test harness. A scratch variable collision also caused one verifier launch to exit 127 before executing the script. The successful `verify-stock` receipt records the corrected command.

### Outstanding evidence

- **Independent probes and intended failures.** The probe used 4,426 privately reflinked third-party files from this trial’s release target. Cargo recompiled all three project crates. The probe stopped at the type error above. None of the ten planned controls ran, so **0 of 15 intended failures** have execution evidence. The pending controls cover boundary and floor identity, generic and custom refusals, stale revision, other map, picking, framing, paste, marquee, and misdirected clicks. Seed receipt (`probe-seed.log`) · Control definitions (`mutate.py`)
- **Native matrix and smoke.** No native window launched. All four matched size and scale pairs, blocker identities, narrow and shortest dock, stale and deleted targets, focus and gesture arbitration, keyboard activation, saved model and history comparisons, and the final paint/save/pan/zoom smoke remain outstanding. There are no native capture hashes or OS input receipts. Prepared private Sway steps (`walk.py`)

The raw evidence is private under the dedicated review directory (retained private review directory). The product and author checkouts received no edits. No publication, PR comment, commit, ownership change, or merge occurred.

**REVIEW INCOMPLETE**
