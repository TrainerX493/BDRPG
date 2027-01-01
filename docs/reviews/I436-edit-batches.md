# I436 · Replay and reduce generated edit batches

[Issue #436](https://github.com/TrainerX493/BDRPG/issues/436) · [PR #437](https://github.com/TrainerX493/BDRPG/pull/437) · Master §§14, 16

| Round | Revision | Verdict |
|---|---|---|
| R1 | `2524655c` | [Changes required](https://github.com/TrainerX493/BDRPG/pull/437#issuecomment-8248984499) for retargeted edits and Clippy. |
| R1b | `bc48a25c` | [Source pass](https://github.com/TrainerX493/BDRPG/pull/437#issuecomment-8249101784) after both fixes. |
| Execution | `93236a64` | [Incomplete](https://github.com/TrainerX493/BDRPG/pull/437#issuecomment-8249314801) after three of six direct controls. |
| R1c | `bc48a25c` on `2cd97bae` | [PASS](https://github.com/TrainerX493/BDRPG/pull/437#issuecomment-8261223050) by GPT-6.3 Astra (high) on merge trial `93236a64`. |

The reducer now checks the resolved target and changed records of each surviving edit. It also counts both original replays against the budget. The paired-attempt test checks for an empty remainder. The reviewer confirmed both fixes and found no remaining issues or deferrals.

All 60 [coverage counters](evidence/2026-12-31-i436-replay/coverage.log) matched master across 8,000 cases. The [historical redo fault](https://github.com/TrainerX493/BDRPG/tree/a6d1a245a883ee026320f27cceff80010330def8/pr-437) reduced to one edit. Both examples reproduced only on the faulty build. The [remaining controls](evidence/2026-12-31-i436-replay/) caught changed failure identity, retargeting, missed group deletions and excess replays.

Checkpoint before merge · `bc48a25c` plus this review record and evidence.
