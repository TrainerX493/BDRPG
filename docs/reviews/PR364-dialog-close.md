# Closing the window during a dialog

[PR #364](https://github.com/TrainerX493/BDRPG/pull/364) addresses [#223](https://github.com/TrainerX493/BDRPG/issues/223).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1, Astra 6.3 medium](https://github.com/TrainerX493/BDRPG/pull/364#issuecomment-8096048173) | `9335f476` | PASS |
| [Second Lead](https://github.com/TrainerX493/BDRPG/pull/364#issuecomment-8097623685) | `2a4a1b3b` | CHANGES REQUIRED, one Medium and two Low |
| [R1b, Astra 6.3 medium](https://github.com/TrainerX493/BDRPG/pull/364#issuecomment-8099681434) | `bd051658` | PASS |
| [Second Lead R1b](https://github.com/TrainerX493/BDRPG/pull/364#issuecomment-8100000548) | `bd051658` | PASS WITH FOLLOW-UPS, one Low |

The Second Lead found that a deferred close could skip the choice to stay after an unconfirmed Save As. The warning now offers Quit or Stay. The editor stops handling input once it commits to quit. The [replay instructions](evidence/2026-12-26-i223-close/README.md) include the original probes and identify the picker launcher. Both reviewers confirmed all three fixes at `bd051658`. The Low follow-up adds documentation and a test for the New and Open warning choices. No editor behavior changed after that checkpoint.

The [native traces](evidence/2026-12-26-i223-close/) record the private Sway runs at 1280×720 and scale 1. The [capture hashes](evidence/2026-12-26-i223-close/hashes.txt) match across repeated closes during recovery, the isolated portal request, Delete and shortcut editing. The [Stay check](evidence/2026-12-26-i223-close/stay.txt) used an injected sync failure. The [paired Save As captures](https://github.com/TrainerX493/BDRPG/tree/db956d81be67fa0dc3dd4cf66f779ee677873afc/branch-fix-223-dialog-close) show the original and corrected behavior.
