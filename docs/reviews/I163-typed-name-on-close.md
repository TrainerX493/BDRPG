# A map name still being typed when the window closes (issue 163, PR 420)

[PR #420](https://github.com/TrainerX493/BDRPG/pull/420) enters a map name that is still being typed before Quit, New or Open decides whether to ask about unsaved changes. Before, closing the window in a saved project lost the name without a question. The check of the unsaved mark for the second law about saving found it, and [#163](https://github.com/TrainerX493/BDRPG/issues/163) stays open for that law. Claude Code wrote it (`3391670d` and `9121d72e`).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/420#issuecomment-8236979498) | `5218d37a` (code `3391670d`) | PASS WITH FOLLOW-UPS: two Low, one suggestion |
| [SL1](https://github.com/TrainerX493/BDRPG/pull/420#issuecomment-8238613289), by Codex | `470bc17a`, source only | PASS WITH FOLLOW-UPS: one Low, one suggestion |

**Fixed after R1, in `9121d72e` and `51dbe14b`:**

- **L1 (Low):** a last letter, a quick burst or a paste within about one frame of the close was still lost, because the name field reads its keys after the close is seen. The close now waits one frame while a name is being typed. On a real window, 81 closes 0 to 20 ms after the last input all kept the whole name.
- **L2 (Low):** the evidence said that this takes a slow frame. It now has the new result and what can still be lost.
- **S1:** the test for opening another project tries New as well as Open.

**Fixed after SL1:**

- **L1 (Low):** `just-before.py` ended as passed even when a name was lost. Now it fails unless all 81 tries keep the name, and it fails on the version before the wait. The evidence says that the other two scripts only record.
- **S1:** the PR's text gives the number of desktop tests with today's master, 707, and 713 with `remote`.

Both rounds found only Low, so the fixes had no reinspection. **Left as it is:** text that an input method hasn't handed to the editor yet when the window closes is lost. No real input method was tried.

Methods and results: [the evidence](evidence/2026-12-30-i163-typed-name-on-close/README.md).
