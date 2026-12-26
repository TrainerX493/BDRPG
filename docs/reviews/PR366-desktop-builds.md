# Desktop build isolation · #365

| Round | Commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/366#issuecomment-8103839378) | `9f2dab16` | CHANGES REQUIRED |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/366#issuecomment-8103886017) | `9730356d` | PASS |
| [Second Lead](https://github.com/TrainerX493/BDRPG/pull/366#issuecomment-8103986562) | `398c8978` | PASS WITH FOLLOW-UPS |

A linked release directory let iteration builds overwrite the verification binary. Both commands now reject links in the selected release tree. R1b confirmed the fix in both directions. D1 (Low) moved fixture and timing details to the capture guide without further review. D2 concerns the wider workflow and stays outside #365.

Checkpoint `checkpoint/i365-desktop-builds` at `9730356d`.
