# Which file is in doubt when a save keeps the old one? (#282)

[PR #350](https://github.com/TrainerX493/BDRPG/pull/350). Since #345 the warning after an unconfirmed save names the kept file, but it then said the system could not confirm "the file", which read as the kept one. It now says "the new file". Saving itself doesn't change. #345 also removed `project.pre-v2.json`, and a save that keeps a file never has a Quit, New or Open pending, so those parts of the issue no longer apply.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/350#issuecomment-8014579045) | `0447014` | PASS WITH FOLLOW-UPS: one Low, two suggestions |
| [Second Lead's source review](https://github.com/TrainerX493/BDRPG/pull/350#issuecomment-8014938162) | `e07bb65` | PASS WITH FOLLOW-UPS: one suggestion |

**Fixed after R1, not reinspected** (`7e0b292`, [answer](https://github.com/TrainerX493/BDRPG/pull/350#issuecomment-8014579381)): the first version put the doubt first, which cut the kept file's name in the status bar at 1366×768 (R1-1). The old order is back with "the new file". A test covers a sync error that the save reports itself (R1-2), and the evidence names its output folder (R1-3).

**Fixed after the source review:** `UI.md` says that hovering over a cut status message shows it whole.

**Left as it is:** no storage test fails if a kept copy that didn't sync were accepted (R1-2, second half). The behavior is right today; R1 checked it in the real editor. It's outside this issue.

[Evidence](evidence/2026-12-23-i282-kept-file-warning/README.md). Not covered: a disk that really fails, a real GPU, macOS, Windows and the owner's desktop.
