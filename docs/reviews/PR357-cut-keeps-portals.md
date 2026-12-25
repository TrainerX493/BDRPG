# Cut carries portals as Copy does (PR 357)

[PR #357](https://github.com/TrainerX493/BDRPG/pull/357), part of the editor plan in #28, follows [#324](PR324-copy-portals.md), which taught Copy to carry portals and left Cut as it was. Cut now uses the same clipboard. Claude Code wrote it.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/357#issuecomment-8051740434) | `2fe49d4` | PASS WITH FOLLOW-UPS: one Low, one suggestion |
| [R2](https://github.com/TrainerX493/BDRPG/pull/357#issuecomment-8051823564), by Codex, source and evidence only | `8fccc8b` | PASS WITH FOLLOW-UPS: one Low, on the wording of the docs |

**Fixed after R1 (checked by R2) and after R2 (not reinspected):** tests now check that a cut still asks about everything else it would lose (R1-1), that a portal from a floor to itself comes along and that a cut forgets the last copy's turn (R1-2). After R2, UI.md and T19 say that a cut removes what its copy doesn't carry from the floors it takes (R2-1). No product code changed.

**Decided here:** Cut asks first only about what it would lose, so it no longer asks about a portal that comes along. Delete still asks about every portal. R1 found that this fits [UI.md](../UI.md).

**Left as it is:** a portal with one end outside the cut is lost, as a copy leaves it behind, and the status line says so. The green paste preview doesn't draw portals.

Method, results and scripts: [evidence](evidence/2026-12-25-cut-keeps-portals/README.md). Not covered: cutting to another map, turning or mirroring a cut and other heights in the real window (model tests cover them), the light theme, a real GPU, macOS and the owner's desktop.
