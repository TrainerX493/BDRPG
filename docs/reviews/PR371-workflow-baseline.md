# Workflow decision baseline · #367

| Review | Commit | Verdict |
|---|---|---|
| [Pilot scoring](https://github.com/TrainerX493/BDRPG/pull/371#issuecomment-8104796573) | `e75e744c` and the recorded answers | Usable pilot with follow-ups |
| [R1](https://github.com/TrainerX493/BDRPG/pull/371#issuecomment-8104921522) | `057fc316` | PASS WITH FOLLOW-UPS |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/371#issuecomment-8105009241) | `c5caeee8` | PASS |
| [R2](https://github.com/TrainerX493/BDRPG/pull/371#issuecomment-8108834184) | `47ef2069` | PASS WITH FOLLOW-UPS |

R1b confirmed that both v1 prompt references follow the assigned revision (R1-1, Medium). The replay instructions exclude review reports and explain why the original lookup history cannot be verified (R1-2, Low).

R2 graded all twelve [v2 answers](../development/evals/workflow-v2/baseline-answers.md). The [results](../development/evals/workflow-v2/baseline.md) preserve both failed gates and identify the missing W12 success condition (R2-01, Low). Changing that question after scoring would invalidate the freeze. Any future version should require a passing review that confirms no relevant cases were missed.

No findings await reinspection. Checkpoint `checkpoint/i367-workflow-baseline` at `7e583972` includes the score table verified against R2.
