**PASS — BDRPG #329, PR #386.** No confirmed findings or outstanding review gates. The live refs, merge parents, product tree and both release binary hashes matched at the end of the review. The detached source checkout was clean.

| Revision | SHA |
|---|---|
| Reviewed head | `e36f118eb2cff81fa65ed2c50603a561a6ee7310` |
| Current master | `35529d274d14f47d0219c3b05956bdbf97dd29a4` |
| GitHub merge trial | `92196f963261cfbfe3acf29f0712be478b8b310e` |
| Shared head and trial tree | `05340c9a23ed06dfd1f140af204771d452b21d4d` |

**Independent checks.** Formatting, default and remote all-target checks and Clippy with `-D warnings` passed on Rust 1.100.1. All 238 focused tests passed. Each of the 30 affected tests failed on a relevant behavioral change in a separately rebuilt specimen. Removing only the field-ID isolation reproduced the original Layers defect at `workspace/tests/compare.rs:1164` with `Fixed(1)` instead of `Fixed(-1)`. The clean test and 12 additional adjacent-pass cancellations passed. Assertion matrix: `tests/matrix.json` · Stale-draft control: `tests/controls/stale-run.log`

The independent interval probe checked all 655,351 stored heights, including both extrema, plus 50,462,027 Follow and 21,626,583 Fixed comparisons. Stack ordering, full and adjacent visibility, colors, exact paint, ID retention, undo, redo and reopening passed. Both normal release builds succeeded. The trial passed `verify-desktop.sh`, including 608 release tests, input probes and the isolated folder-picker checks. Probe log: `tests/probe-run.log` · Release verification: `tests/verify-desktop.log`

**Native evidence.** All four size and scale combinations passed on private headless Sway with GLES2, Intel Iris Xe and Mesa 26.3.1. I inspected 56 matched screenshot pairs. The trial showed Band 0 at +0.50 and −0.49, Band 1 at +0.51 and +0.60, and Band −1 at −0.50 and −0.51. The read-only ±1.50/1.51 floors, signed sides, all-height colors and Frame map matched the expected groups. Both builds painted node 120 at exactly 63 ticks and preserved it through save, undo, redo and fresh reopen.

The native Layers check accepted valid integers on Enter and outside click, rejected `0.5`, and discarded pending edits on Layers and Escape. Fixed and Follow showed the expected reference IDs at exact ±0.01 offsets. The project stayed at revision 0. The final standard paint, pan and zoom check passed with `reason: null`. Paired captures and hashes: `native/pairs.json` · Native results: `native/results.json`

**Hosted CI.** I verified the actual checkout SHAs, toolchain, commands and successful steps in all four jobs. Both Desktop jobs passed 608 default and 614 remote debug tests. Both Verify jobs passed `tools/verify.sh` and all three Chromium tests. [Pull Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/52408232956/job/162113484382) · [Push Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/52408221419/job/162113446297) · [Pull Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52408232829/job/162113483779) · [Push Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52408221290/job/162113446062)

**Run history and limits.** Four native attempts stopped with exit 143 and no recorded cause. One shortened `.5` input failed because the existing parser requires a leading zero. I retained those results and completed the affected checks with valid input, grouping keystrokes before settling on both sides of the 1366×768 scale-1 pair. Exact adjacent-pass timing came from egui tests. Physical IME, touchpad and owner hardware were outside scope. No Bend replay, production edits or publication. Command log and evidence paths: `tests/progress.txt`
