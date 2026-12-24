# Stair flights retired, one project format (#286)

[PR #345](https://github.com/TrainerX493/BDRPG/pull/345) removes the authored stair record, its derived flight and everything that served only them, and saves every project in one format, version 2. Earlier projects no longer open and their files are never changed (owner decision, 2026-12-23, in the [decision register](../DESIGN-DECISIONS.md)).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/345#issuecomment-8006289762) | `83ae183` | PASS WITH FOLLOW-UPS: one Medium, five Low, one suggestion |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/345#issuecomment-8008288812) (new reviewer) | `0b6c771` | PASS WITH FOLLOW-UPS: two Low, two suggestions. R1's findings are fixed. |

**Fixed after R1** (`05f5428`): a save that makes its folder now syncs it into the parent folder and reports a failure (R1-1, Medium), and removes the empty folder if it fails (R1-4). Off Linux, Save compares the file after staging (R1-7). The docs say that a record may also be an array (R1-2) and that an earlier project with damaged JSON counts as unreadable, which a test pins (R1-3). Leftover stair wording is gone (R1-5), and the history measurements name their old workload (R1-6).

**Fixed after R1b, not reinspected** (`7ba8632`): two programs creating the same new project at once can no longer both succeed, with a test (R1b-1). The last old wording is gone from the UI guide, the test plan and ADR 0014 (R1b-2). The evidence was run again on that commit (R1b-4).

**Left as it is:** if syncing a new folder into its parent fails, Save warns once and the next Save doesn't try that folder again (R1b-3). It takes a disk error followed by a power loss, and earlier builds did the same.

**What stays the same:** maps without stairs, portals, openings, steps and ramps; the signed Bend statements, locks and historical evidence; the Browser Workshop. The model of diagnostic identity keeps its two stair labels, which Rust no longer reports.

Method, results and scripts: [evidence](evidence/2026-12-23-i286-retire-stairs/README.md). Not covered: a real GPU, macOS, Windows and the owner's desktop.
