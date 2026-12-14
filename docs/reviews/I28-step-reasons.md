# Blocked steps in live Preview

[PR #104](https://github.com/TrainerX493/BDRPG/pull/104) covers the blocked-step hint in [Master §11](../MASTER-DEVELOPMENT-DIRECTIVE.md#11-exploration-preview-and-debugging). The [workspace plan](https://github.com/TrainerX493/BDRPG/issues/28) remains open. [Repeat the walk](evidence/2026-12-14-i28-step-reasons/) · [Pinned captures](https://github.com/TrainerX493/BDRPG/tree/94d4769f1c237bcd6eecb4fb0ba3614065fcae68/branch-p3-i28-step-reasons)

| Review | Candidate | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/104#issuecomment-7696300573) | `74acc72d87eebfaf9f0fbbd3f216eeb581eb31df` on `a665e94` | Pass. No findings. |

The reviewer checked 12,800 attempts against the base, including cases where the actual obstruction and nominal door differed. The full reasons and remapped controls fit together on hover in eight headless UI configurations. Native pairs differed only in the hint line. [Probe and instructions](evidence/2026-12-14-i28-step-reasons/R1.md)

No fixes, deferrals or outstanding reinspection. Only this record and the probe were added after review. Local checkpoint: `checkpoint/i28-step-reasons`.
