# Auto Wall held-stroke interruption · #383

[PR #384](https://github.com/TrainerX493/BDRPG/pull/384) fixes [#383](https://github.com/TrainerX493/BDRPG/issues/383).

| Review | Author head | Current-master trial | Verdict |
|---|---|---|---|
| [R1 independent source (Max)](https://github.com/TrainerX493/BDRPG/pull/384#issuecomment-8136711977) | `292083f3799d372ed0183305c819b5bd0470c363` | Source only | PASS, zero findings |
| [Independent targeted execution (xhigh)](https://github.com/TrainerX493/BDRPG/pull/384#issuecomment-8136757049) | `292083f3799d372ed0183305c819b5bd0470c363` | Head only | PASS, 78 distinct tests |
| [R1 independent full primary (xhigh)](https://github.com/TrainerX493/BDRPG/pull/384#issuecomment-8137186335) | `292083f3799d372ed0183305c819b5bd0470c363` | `4bb29baef8d13b33a086bcaea7559905c91cb8fa` | PASS, C/H/M/L 0 |

The accepted Auto Wall setting change cancels a pending stroke before the existing exterior-wall edit and blocks new map presses in that pass. The independent full reviewer confirmed the exact primary source and actual clean trial (parents `5036d6f1aefe94d89c854373721807df0f683a5b` and `292083f3799d372ed0183305c819b5bd0470c363`, identical product tree). No corrections, deferrals or reinspection remained.

Both default/remote type checks and Clippy passed. Targeted execution ran the six-case regression at 1× and 1.5× plus 77 existing tests. The full primary independently verified the clean test and both compiled behavioral controls: restoring original behavior failed the held-stroke assertion, removing only the pass guard failed the release-plus-new-press assertion. Normal guarded release and `tools/verify-desktop.sh` passed 546 release tests, all 12 input cases, isolated portal checks and both expected portal mutation failures. Matching [Verify/Browser](https://github.com/TrainerX493/BDRPG/actions/runs/52209211353/job/161448858505) and [Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/52209211328/job/161448858363) checked out that trial; all 36 Verify steps and 3 Chromium tests passed, Desktop passed 546 default and 552 remote tests.

Native private headless Sway before/after on the same 1280×720 scale-1 synthetic fixture reproduced the unwanted two floors and two Undo steps on master. The trial saved only Auto Wall (four original floors, revision 1), one Undo reverted it, Redo restored it, and fresh paint added exactly floor 41; Undo retired its ID. Standard paint, pan and zoom ran last and passed. [Reproduction, traces and checksums](evidence/2026-12-27-auto-wall-stroke/README.md) and [pinned before/after images](https://github.com/TrainerX493/BDRPG/tree/374fdeb38844a0f4998c7915131a91c073508c96/pr-384) preserve the actual binary, fixture and capture hashes. Pan/zoom captures containing a local path remain private. Physical hardware and the owner's desktop were outside scope. No Bend proof/replay was needed or run.

Checkpoint: `checkpoint/i383-auto-wall-stroke` records the reviewed stable change and evidence. The reviewer tested the product revision/trial before this evidence-only documentation addition, not a new product build from the final documentation commit.
