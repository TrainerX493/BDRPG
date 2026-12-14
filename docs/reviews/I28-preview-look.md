# Look left and right in Preview

[PR #107](https://github.com/TrainerX493/BDRPG/pull/107) implements the limited camera turn in [Master §§10–11](../MASTER-DEVELOPMENT-DIRECTIVE.md#11-exploration-preview-and-debugging). The [workspace issue](https://github.com/TrainerX493/BDRPG/issues/28) stays open.

| Review | Candidate | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/107#issuecomment-7699193009) | `ecee5f1007261c4054e51d5602a2e1a8220d0e34` | Changes required. M1: a captured drag outside the window could keep the camera turned until release. |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/107#issuecomment-7711640819) | `f8d81a18fa7108a0133a4527b96e2eff09417902` | Pass with follow-ups. M1 resolved. L1: a new drag can be ignored when the previous one leaves the window and ends in the same frame. |

[Correction](https://github.com/TrainerX493/BDRPG/pull/107#issuecomment-7711488106): `c178658` tests every motion against the window’s logical bounds. The fresh reviewer reproduced both failures on the first revision. All seven independent checks passed on the correction in debug and release. The in-window label still allows a drag.

[Low follow-up](https://github.com/TrainerX493/BDRPG/pull/107#issuecomment-7711642022): if exit, return, release and a new press arrive in one batch, the view stays forward until the next press. A release in the preceding frame works. Keep this conservative cancellation for now: it can drop a new look but does not resume the canceled drag, activate a control or affect movement or saved data. Include both event groupings in the next change to this handling.

[Lantern Abbey replay](evidence/2026-12-14-i28-preview-look/) · [Captured exit](evidence/2026-12-14-i28-preview-look/R1.md) · [Fresh tests](evidence/2026-12-14-i28-preview-look/R1b.md)

Only review records and the independent probe were added after R1b. Checkpoint: `checkpoint/i28-preview-look`.
