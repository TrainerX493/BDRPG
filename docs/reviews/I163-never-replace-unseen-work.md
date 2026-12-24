# Never replace unseen work (issue 163, PR 355)

[PR #355](https://github.com/TrainerX493/BDRPG/pull/355) adds the Bend law [UW1](../../verification/unseen-work-163/laws/UW1.md) about saving, its proof, and tests that compare the real save code with its model. The two Save As gaps found on the way were fixed first, in [#352](I163-save-as-asks-again.md). [#163](https://github.com/TrainerX493/BDRPG/issues/163) stays open. Claude Code wrote it.

**The owner signed both laws on 2026-12-24** ([comment](https://github.com/TrainerX493/BDRPG/pull/355#issuecomment-8048800245)), with the hashes of `statements.bend`, `subject.bend` and Bend 2.0.41's `base.bend`. None of them has changed since `6464728`, the commit that R1c reviewed.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/355#issuecomment-8036041506) | `f649f81` | CHANGES REQUIRED: three Medium, four Low |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/355#issuecomment-8039631046) | `32fe9b2` | CHANGES REQUIRED: one High, three Medium, one Low |
| [R1c](https://github.com/TrainerX493/BDRPG/pull/355#issuecomment-8041847094) | `6464728` | PASS WITH FOLLOW-UPS: two Low, five suggestions. The laws and their definitions can stay as they are |
| [R1d](https://github.com/TrainerX493/BDRPG/pull/355#issuecomment-8048162998) | `be21279` to `0cf0823`: tests, pins and pages | PASS WITH FOLLOW-UPS: five Low, four suggestions |
| [SL1](https://github.com/TrainerX493/BDRPG/pull/355#issuecomment-8049007798), by Codex | `ca902a1`, source only | PASS WITH FOLLOW-UPS: five Low, one clarification |

**What the rounds changed:**

- **R1:** the first law allowed ways of saving that UW1's plain words rule out, and UW1 promised more than the laws in a few places. The law was tightened. Each wrong way of saving that the review named is now one of the package's [checks](../../verification/unseen-work-163/README.md#checks).
- **After R1, `607f9b9`:** a save where nothing was found also looks in the locked folder itself, so a folder swapped away and back can't hide a file. That is the only change to how BDRPG saves.
- **R1b:** the High was a stray file among the pinned ones, so `tools/verify.sh` failed on a clean checkout. Both laws still allowed a refused Save to open the changed file by itself and then replace it, and a Save As to use the open project's own folder. Both are closed, with seven more of the same kind that a wider search found.
- **R1c:** two sentences of UW1 were wrong in an edge case. They are corrected, and UW1 is shorter and starts with a summary.
- **Before R1d:** tests in which the system refuses single steps of a real save, a test for a last look that comes too early, and hashes that tie the page and `histories.txt` to the files.
- **R1d, `0d7579e` to `90e3cf5`:** no test had the sync of the folder fail, or noticed a save that first moves the old file aside. Now two do. UW1's table left out that a failed save changes no project file and that New replaces nothing. That and three hard sentences are corrected.
- **Fixed after SL1:**
  - Two places still called UW1 unsigned (L1).
  - Short summaries left out the last instant, the empty project after New, and that a healthy save needs an unchanged place and no other save under way (L2).
  - The pages said that the comparison sees every folder (L3) and that its hooks exist only in test builds (L4).
  - The history test crashed a save in a fork of itself while its other threads ran, and waited for it without a limit (L5). Now an editor that crashes in a save runs in a process started for it, which the test kills at the same steps as before. If that process doesn't answer for a minute, the test fails and names the history.
  - UW1 now says that the laws take a new file's own identity as given.

R1d and SL1 found only Low, so their fixes had no reinspection. Two suggestions were left out: three more wrong ways of saving for the checks (R1c), which the laws already refuse, and a test for a new file whose permissions can't be set (R1d), which loses no project. Nothing else is deferred.

At `90e3cf5`, from a clean checkout: all proofs check, `tools/verify.sh` and Clippy pass, the 38 wrong ways of saving and 71 weakened definitions are refused, and 34 faults and 47 mutations of the save code are caught. The commits after it record the signature and the reviews, and fix what SL1 found.

Methods and results: [the package](../../verification/unseen-work-163/README.md#checks), [faults in the save code](evidence/2026-12-24-i163-unseen-work-law/README.md) and [mutations](evidence/2026-12-24-i163-save-as-asks-again/README.md#mutations). Not covered: the Rust code by the proof itself, disk faults, power loss, a real macOS or Windows, and network file systems.
