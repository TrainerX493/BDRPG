# I95 proof · First contact

[PR #109](https://github.com/TrainerX493/BDRPG/pull/109) follows the [original research](I95.md) and [owner decision](https://github.com/TrainerX493/BDRPG/issues/95#issuecomment-7711508809). All seven approved inputs are unchanged.

| Review | Candidate | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/109#issuecomment-7712975307) | `eca10f0df097d86f8aa7d376e41ff62e7d4a6644` on `5f9f5ba336b61e53942af1d7ceed86a4ea2d59d6` | Pass. Verified the complete declaration, rebuilt the kernel and reran the controls, model comparisons and historical Rust probes. |

I reproduced the [reviewer’s 15 cases](evidence/2026-12-14-i95-contact-proof/README.md#independent-field-checks) and the direct kernel's rejection of a wrong leg, distance, rank and source. There were no findings, corrections or deferrals. After R1 only the review and its evidence were added.

The proof establishes Bend model equivalence. [#99](https://github.com/TrainerX493/BDRPG/issues/99) and the separate [wall/slab tie discrepancy](evidence/2026-12-14-i95-contact/kernel/first.txt) remain Rust limitations. Checkpoint: `checkpoint/i95-contact-proof`.
