# #436 / PR #437 — bounded transaction replay evidence (partial)

**REVIEW INCOMPLETE — not integration-ready.** Fresh exact source R1b passed [review](https://github.com/TrainerX493/BDRPG/pull/437#issuecomment-8249101784). This receipt records completed execution only, before the independent verification process returned a safety restriction. No retry or replacement was attempted.

- Source head bc48a25c6a1dd6e48146c4e6e4a17ec58de0b517, base 2cd97bae54cdd2e1cafd86f1f070d4def3b61003, actual merge trial 93236a64badb3c1f1d5b9bf92dc14c427b95985b, tree 3b1338fa47e4d1ac4147e2ba843790ff464e9dee; clean checkout for positive controls. Local x86_64 Linux, pinned Rust 1.100.1, four Cargo jobs, locked/offline, systemd MemoryMax6G and MemorySwapMax0; independent regular High reviewer. Disposable controls use separate worktrees and fresh targets.
- All four exact root Verify jobs green: [push debug](https://github.com/TrainerX493/BDRPG/actions/runs/52933167372/job/163880717640), [push release](https://github.com/TrainerX493/BDRPG/actions/runs/52933167372/job/163880717970), [trial debug](https://github.com/TrainerX493/BDRPG/actions/runs/52933174172/job/163880740904), [trial release](https://github.com/TrainerX493/BDRPG/actions/runs/52933174172/job/163880740466). Raw checkout SHAs checked, both profiles/events all 8 normal edit_batches tests pass (one deliberately ignored manual replay), full applicable root Verify, each Browser3. The unchanged proof-source checks ran; no Bend proof replay, desktop build or native GUI check applies to this root test/doc-only diff.
- Actual local exact-trial cargo fmt --all -- --check, cargo check --locked --offline -p bdrpg --test edit_batches, cargo test --locked --offline -p bdrpg --test edit_batches -- --nocapture all exit0. 8 pass, 0 failed, 1 explicitly ignored. All 8,000 seed161 generations completed, 2,378 accepted, 5,622 refused, 757 late-ID groups; 686 late-made,187 late-refused,178 late-again. Full prior coverage keys and floors still passed; no performance comparison claimed.

## Actual previously observed product fault

In a separate exact-trial disposable copy only, applied the one-line historical redo-kept-on-edit mutation (see redo-kept-on-edit.patch; originally recorded in docs/reviews/evidence/2026-12-25-i161-mixed-histories/breaks.json). The genuine ordinary generator compiled, failed test assertion as intended at seed161/case6, and reported:

    case 6: FailureIdentity { property: ChangedHistory, reference: Changed, discrepancy: History { actual: (1, true), expected: (1, false) } }
    actual (1, true)
    expected (1, false)
    edit batch shrink: 4 -> 1 edits, 8 replays, OneMinimal

The retained fixed 12-command bootstrap is identical; original concrete batch Paint(6), ClearBoundary(6, South), Paint(7), Open(3, North); reduced batch is solely Open(3, North). Same starting records, typed failure identity, admission and exact resolved effect (absolute Edge [2,0]–[3,0], elevation ticks70, BoundaryId(1) Opening authored) are retained. JSON files are the exact emitted original and reduced bytes, without editing. Independently compared all fields except batch and exact retained step equality. This is one-minimal under the tested deletion/check policy, not a shortest global or bootstrap-reduction claim.

| Executed replay on exact input | Exit / recorded observation |
| --- | --- |
| Mutant + original | 0, SameFailure actual (1,true), expected (1,false) |
| Mutant + reduced | 0, SameFailure actual (1,true), expected (1,false) |
| Clean + original | 101, NoRepro |
| Clean + reduced | 101, NoRepro |
| Mutant + reduced with expected history identity altered | 101, OtherFailure (actual ChangedHistory identity unchanged) |
| Mutant + reduced with resolved BoundaryId effect changed | 101, Invalid (retained command target/effect changed) |
| Mutant + trace version2 | 101, unsupported trace version |

All were explicit ignored replay test invocations using BDRPG_EDIT_BATCH_REPLAY on the exact input file; the clean ordinary suite remains green. Nonzero replay exits are intended negative controls, not compilations failing.

## New direct regression controls

| Independent disposable mutation | Compiled? | Exact intended result |
| --- | --- | --- |
| codec-control.patch / bypass version check | yes | exit101, replay.rs:874 expected invalid version to be rejected |
| admission-control.patch / bypass retained batch admission comparison | yes | exit101, replay.rs:944, dropping initial Paint causes late admission change wrongly accepted |
| effect-control.patch / bypass resolved target/effect guard | yes | exit101, replay.rs:980, shifted implicit boundary ID unexpectedly yields NoRepro instead of Invalid |
| compare only partial failure identity | compilation interrupted; no test result | Not counted |
| single deletion-only reducer | not started | Not counted |
| budget/repeat gate control | not started | Not counted |
| Separate context-only side-location control | not started (additional scoped check) | Not counted |

Raw private verification logs and exact source/compiled artifact hashes were preserved locally; log and binary digests are in receipts.sha256. Only completed mutation patches and synthetic fixtures are published here, without host paths, unit/PID, private account details, or unexecuted results. The interrupted compilation was not a behavioral assertion and is not credited. Process verified terminal exit1; no competing Cargo/rustc running, no source changes or merge. Further independent intended-failure evidence remains required.
