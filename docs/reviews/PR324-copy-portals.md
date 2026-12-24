# Copying floors carries the portals between them (PR 324)

[PR #324](https://github.com/TrainerX493/BDRPG/pull/324), part of the editor plan in #28, lets Copy take each portal whose two floors are both selected. Astra / Dots Codex wrote the change and its first tests (`fe848a9` to `cc12fa7`). Claude Code took the branch over on 2026-12-24, merged master in (`69ab9b5`) and ran the native Linux checks.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R3](https://github.com/TrainerX493/BDRPG/pull/324#issuecomment-7966178635), by Codex, source only | `cc12fa7` | REVIEW INCOMPLETE: no findings left, but no editor evidence |
| [R1](https://github.com/TrainerX493/BDRPG/pull/324#issuecomment-8015131974), after the takeover | `44d8197` | PASS WITH FOLLOW-UPS: two Low, three suggestions |

**Fixed after R1, not reinspected (`ca60898`):** a test checks a portal's direction after one turn or one mirror alone (R1-1), and another that equal copies compare equal whatever their portal IDs (R1-3). Two comments now say that heights are measured from the lowest copied item and what a copy leaves out (R1-2). Paste no longer has a problem that could never happen; an `expect` states why (R1-4). All checks and captures were rerun at `1cc3e11`, and the pictures are identical.

**Left as it is:** the green paste preview doesn't draw portals (R1-5). That is outside this change, and one Undo takes a paste back. Cut still carries no portals, as before.

Method, results and scripts: [evidence](evidence/2026-12-24-pr324-copy-portals/README.md). Not covered: pasting on another map, mirroring and other heights in the real window (model tests cover them), the light theme, a real GPU, macOS and the owner's desktop.
