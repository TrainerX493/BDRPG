# Desktop build isolation · #365

| Round | Commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/366#issuecomment-8103839378) | `9f2dab16` | CHANGES REQUIRED |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/366#issuecomment-8103886017) | `9730356d` | PASS |

A linked release directory let iteration builds overwrite the verification binary. Both commands now reject links in the selected release tree. R1b confirmed the fix in both directions. No findings remain or were deferred.

Checkpoint `checkpoint/i365-desktop-builds` at `9730356d`.
