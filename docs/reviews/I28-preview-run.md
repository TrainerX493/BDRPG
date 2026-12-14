# Running in Preview

[PR #106](https://github.com/TrainerX493/BDRPG/pull/106) covers the dedicated Run input in [Master §6](../MASTER-DEVELOPMENT-DIRECTIVE.md#6-navigation-and-movement) and [§11](../MASTER-DEVELOPMENT-DIRECTIVE.md#11-exploration-preview-and-debugging). The [workspace issue](https://github.com/TrainerX493/BDRPG/issues/28) stays open.

| Round | Candidate | Result |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/106#issuecomment-7697736779) | `db3725e55819840ffeb8d36436c0dcbda40e7b62` | Changes required. M1: Run continued through a Linux Super press. L1: a Shift handoff without a gap or an unidentified physical Shift stopped a valid hold. |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/106#issuecomment-7698116211) | `1b1bb37241027cd04085aae9119e4d792213d363` | Pass. Both findings resolved, no new findings. |

[Correction](https://github.com/TrainerX493/BDRPG/pull/106#issuecomment-7697974437): `f7ee5ec` carries the last uninterrupted key across frames in the native adapter. The desktop tests now exercise that adapter and the editor UI with synthetic input. The new reviewer reproduced both failures on the first revision. All seven original and five additional probes passed on the correction. No deferrals.

[Replay both reviews](evidence/2026-12-14-i28-preview-run/R1.md) · [Lantern Abbey steps and checks](evidence/2026-12-14-i28-preview-run/) · [First captures](https://github.com/TrainerX493/BDRPG/tree/36db9d0cabca237e1d5f3e2d6cbcd18f579b42ff/branch-p3-i28-preview-run) · [Updated captures](https://github.com/TrainerX493/BDRPG/tree/4eda9ffd7351db23062ae37f131be447d48ba3f9/pr-106)

Only this summary and independent evidence were added after reinspection. Checkpoint: `checkpoint/i28-preview-run`.
