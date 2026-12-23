# Inspect and frame custom surfaces from Diagnostics (PR 319)

[PR #319](https://github.com/TrainerX493/BDRPG/pull/319), for the P4 milestone of #28, lets you select a custom surface that a Diagnostics row names, see its own outline, bounds and elevation, and frame it. It is read-only. Astra / Dots Codex wrote the change (`946d345`, `06c183c`). Claude Code merged `master 7d35ab7` in (`a661980`), added a test of the real menu, reworded UI.md and ran the native Linux checks.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/319#issuecomment-7985349910) | `fcb0ac3` | PASS WITH FOLLOW-UPS: one Medium, one Low |
| R1b | | |

**Fixed after R1 (`523d200`):** nothing tested the case where the blocked path is in view and only the surface isn't, though the evidence said so (R1-1, Medium). A test now covers it from both ends, with three more breakages and a native capture of a 40-cell surface. Find's hint said "objects" and now says "Outliner rows" (R1-2).

**Update:** `db22aec` merged `master 1795284`, which changes only tools and docs. Its new `tools/native-check.py` passes on this branch.

Method, results and scripts: [evidence](evidence/2026-12-23-pr319-custom-surfaces/README.md). Not covered: the light theme, a real GPU, macOS and the owner's desktop.
