# #382: input-method text on both sides of a click that opens a number field

[Issue #382](https://github.com/TrainerX493/BDRPG/issues/382) · [PR #467](https://github.com/TrainerX493/BDRPG/pull/467) · [owner's decision](https://github.com/TrainerX493/BDRPG/issues/382#issuecomment-8287913024), 2027-01-01

When one update holds input-method text, a click that opens Elevation or Wall height, and more text, the later text now goes to the opened field. The Second Lead wrote it. The Lead took the branch over at `ceea10e1`.

| Round | Revision | Verdict | Result |
| --- | --- | --- | --- |
| [Source reviews](https://github.com/TrainerX493/BDRPG/pull/467#issuecomment-8288874683) by the Second Lead's reviewers | `b0e1660a`, `e2fc32a4` | CHANGES REQUIRED, then PASS | A test call and two lint warnings, fixed |
| [R1](https://github.com/TrainerX493/BDRPG/pull/467#issuecomment-8293738903) | `ceea10e1` | CHANGES REQUIRED | One High: winit sends an empty Preedit before every Commit, so the rule refused every real input method. [Fixed](https://github.com/TrainerX493/BDRPG/pull/467#issuecomment-8293739105) in `ba18a73e` |
| [R2](https://github.com/TrainerX493/BDRPG/pull/467#issuecomment-8293908271) | `6a14699a` | PASS WITH FOLLOW-UPS | One Low (an extra empty Preedit after the text) and one suggestion, both [taken](https://github.com/TrainerX493/BDRPG/pull/467#issuecomment-8293908519) in `9ec12a7f` |

Nothing is deferred. Checked with a real input method on a private display only, not with an installed one such as fcitx5 or IBus. [Evidence](evidence/2027-01-01-i382-ime-opening/README.md). Checkpoint on merging: `checkpoint/i382-input-method`.
