# Does every save warn the same way about an unconfirmed disk sync?

[PR #271](https://github.com/TrainerX493/BDRPG/pull/271) covers [#225](https://github.com/TrainerX493/BDRPG/issues/225) (audit PA-I1), following the owner's decision of 2026-12-18 recorded in the issue: the warning shows in a dialog that offers the pending Quit, New or Open. [Native evidence](evidence/2026-12-21-i225-unsynced-warning/README.md)

| Round | Candidate | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/271#issuecomment-7902318279) | `e481c58` | Pass with follow-ups. Nothing Medium or higher; R1-1 and R1-2 Low, R1-3 to R1-5 suggestions. |

R1's Lows and R1-3 were fixed in `e58761d` without another review, as WORKFLOW allows ([answer](https://github.com/TrainerX493/BDRPG/pull/271#issuecomment-7902384327)). R1-1: after **Open project** or **Create project** the status bar leads with the warning again. R1-2: tests for Save As with nothing pending and for Keep a copy and save with a pending Quit, which catch R1's mutation that turned the dialog off for both. R1-3: `UI.md` says that staying after Create copy keeps the new copy open. Not reinspected: these fixes.

Not taken here: R1-4, the warning doesn't name a kept `project.unreadable-N.json` or `project.pre-v2.json` (it didn't before this PR either), and R1-5, a decision-register row for the 2026-12-18 decision, which is for the owner or lead.

Checks at `e58761d`: `cargo fmt --check`, Clippy `-D warnings` with and without `--features remote`, `cargo test --locked` 412 passed and `--features remote` 418 passed in `desktop/`. `tools/verify.sh` passed all steps at `e481c58`; the later commits change only the desktop crate and docs. The native runs were made at `4fe877e`, before the R1 fixes, which don't change what those runs show.
