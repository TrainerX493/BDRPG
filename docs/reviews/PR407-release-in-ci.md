# The release build and native checks on GitHub

[PR #407](https://github.com/TrainerX493/BDRPG/pull/407), for [#391](https://github.com/TrainerX493/BDRPG/issues/391). Owner decision: "Let GitHub do it" (2026-12-30).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/407#issuecomment-8215077934) | `11c599db` | PASS WITH FOLLOW-UPS, one Low and three suggestions |

R1 ran the job's commands on a clean target, and planted three release-only faults of its own: the wheel ignored, a file picker instead of a folder picker, and no pointer plugin. The job's steps caught each one, and two of them only in the native check.

- **R1-1 (Low), the Lead's bullet could be read as waiving the run by hand.** It now says that the Lead still runs every desktop check once by hand on a Second Lead's editor PR.
- **R1-2 (suggestion), a failing native check didn't print `result.json`.** It does now.
- **R1-3 (suggestion), the save fault had no patch.** Added.
- **R1-4 (suggestion), the PR body's cold time differed from the evidence.** It gives both runs now.

The first run on master after the merge still has to show that it saves the new cache.
