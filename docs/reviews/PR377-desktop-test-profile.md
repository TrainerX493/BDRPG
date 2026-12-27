# Desktop test profile · #376

| Review | Revision | Verdict |
|---|---|---|
| [Implementation R1](https://github.com/TrainerX493/BDRPG/pull/377#issuecomment-8129539122) | `591989c7`, merge trial `435fee28` | PASS |

The reviewer reproduced the 30.58% reduction in median warm local test time and confirmed both test inventories. The [hosted jobs](evidence/2026-12-27-desktop-ci/hosted.csv) ran on different days. The trial saved 60.51 seconds of test execution but spent 76.75 seconds more compiling tests. The whole job took 39 seconds longer.

Both jobs restored the same pre-profile cache and skipped saving. [Study #379](https://github.com/TrainerX493/BDRPG/issues/379#issuecomment-8129029311) verified optimized artifact reuse and found that replacing the existing cache would cost more over the first four projected jobs. The key, fallback and save rules stay unchanged.

R1 confirmed the [earlier analysis correction](evidence/2026-12-27-desktop-test-profile/reinspection.md) and [cache report correction](https://github.com/TrainerX493/BDRPG/issues/379#issuecomment-8129066118). No findings remain or await reinspection. The [verification record](https://github.com/TrainerX493/BDRPG/pull/377#issuecomment-8129462242) covers checkpoint `checkpoint/i376-desktop-test-profile` at `591989c7`.
