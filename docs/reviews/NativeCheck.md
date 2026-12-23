# One command for real-input editor checks

[PR #342](https://github.com/TrainerX493/BDRPG/pull/342) adds `tools/native-check.py`, which checks the editor with real pointer and key input on a private Sway, and points the workflow docs to it.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/342#issuecomment-7984891355) | `ce03cee9` | CHANGES REQUIRED: two High, two Medium, one Low |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/342#issuecomment-7985055656) (new reviewer) | `a8678175` | CHANGES REQUIRED: two High, one Medium |
| [R1c](https://github.com/TrainerX493/BDRPG/pull/342#issuecomment-7985317733) (new reviewer) | `aaad9918` | PASS WITH FOLLOW-UPS: one Low |

**Fixed after R1 (`a8678175`):** killing the script left Sway running (R1-1, High), and the zoom check passed when the view only panned (R1-2, High). The check failed on a project it had already painted (R1-3), programs started by custom steps saw the caller's display (R1-4), and bad options could end without a report (R1-5).

**Fixed after R1b (`82589c62`, `aaad9918`):** Sway could still survive a kill right after its launch (R1b-1, High), cleanup could take process IDs from the caller's environment (R1b-2, High), and the result was written before cleanup finished (R1b-3). One guard process now does all the cleanup.

**Fixed after R1c (`7a30f102`), not reinspected:** the fast test now covers a run killed during cleanup (R1c-1). Only the test changed.

Not covered: choosing the renderer on a machine without a GPU.
