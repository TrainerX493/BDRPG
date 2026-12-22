# #278 browser-scope shadow report review

[Issue #278](https://github.com/TrainerX493/BDRPG/issues/278), [PR #318](https://github.com/TrainerX493/BDRPG/pull/318). A separate workflow predicts whether a pull request's Verify run needs its browser tests. Nothing is skipped, and `verify.yml` is unchanged. [Rules and dependency map](../development/BROWSER-SCOPE.md), [evidence](evidence/2026-12-22-i278-browser-scope/).

| Round | Commit | Verdict | Findings |
|---|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/318#issuecomment-7964902752) | `2a0bb6d` | Changes required | 2 Medium: a branch could approve its own allowlist on a push; the report hid two Chromium installs that failed before a retry. 4 Low, 2 suggestions. |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/318#issuecomment-7965590679) | `458ba8d` | Changes required | R1's Mediums fixed as reported. 1 Medium: a pull request could approve its own allowlist too. 3 Low, 1 suggestion. |
| [R1c](https://github.com/TrainerX493/BDRPG/pull/318#issuecomment-7966313572) | `ef8fdec` | Pass with follow-ups | R1b's Medium fixed. 2 Low, 2 suggestions. |

**Fixes.** The allowlist and map are read from the master commit under the pull request, and every push runs. The report reads every attempt of a run. Every watched file and word has a test. All Low findings and suggestions are fixed, with none deferred. The R1c fixes are tested but, being Low, were not reinspected.

**Left open on purpose.** A merged step that reads `docs/` without naming a document can't be seen by the map; the page says to look for it in review. A pull request that edits the script is judged by its own copy, which must change before #279 skips anything. No live pull request can say `would skip` until this is on master, so #278 stays open for those results.
