# #131 Ctrl brush shortcuts: review summary

PR [#287](https://github.com/TrainerX493/BDRPG/pull/287). Owner decision (2026-12-21, on the issue's triage question): Door, Opening and Clear add Shift, so Open, Copy and Clear Select area keep Ctrl+O, Ctrl+C and Ctrl+D.

| Round | Reviewed | Verdict | Report |
|---|---|---|---|
| R1 | `dd21d49..a7541d4` | CHANGES REQUIRED (1 High, 1 Medium, 2 Low, 1 Suggestion) | [comment](https://github.com/TrainerX493/BDRPG/pull/287#issuecomment-7925405920), [answer](https://github.com/TrainerX493/BDRPG/pull/287#issuecomment-7925611835) |
| R1b | `a7541d4..4d7f09f` | PASS WITH FOLLOW-UPS (3 Low, 3 Suggestions) | [comment](https://github.com/TrainerX493/BDRPG/pull/287#issuecomment-7926147775) |

**Fixed after R1 (`b87556f`):** the plain-letter update now runs once: each save writes `shortcuts.format` beside the file, and a file with it is read as saved (R1-1). Save shortcuts is offered after a load that changed bindings (R1-2). A brush that steps aside tries Ctrl keys first and is reported as "Brushes moved" (R1-3). The notice says Cmd on macOS (R1-4). UI.md and the test plan note that Ctrl still held from a brush shortcut locks a drag's axis (R1-5).

**Fixed after R1b (Low, no further round needed):** a test drives the dialog's Save button after a load change (N1). A failed marker write keeps the saved keys, names `shortcuts.format` and leaves Save offered; until it succeeds the session reads the file as this build wrote it (N2). The evidence README points to the R1b reviewer's own-letter run and `binaries.sha256` checks again (N3). A save clears the load notice from the status line (N4). UI.md says a brush kept on its letter by a clash stays there after a save until it gets a new key (N6), and the `load_changed` comment covers clashes.

**Not changed:**
- N5 (Suggestion): the marker means "saved by a build with Ctrl brush keys" by its presence alone. A newer format's marker should also skip this update, so its content isn't compared. A marker beside a file copied in from an older setup leaves that file's plain letters alone; nothing is discarded.
- R1-5's axis lock itself is unchanged; only documented.

**Not reinspected:** the R1b follow-ups (Low and Suggestions only, per the owner's rule that Low fixes need no further round).

**Unavailable:** macOS, scale 1.5, the light theme and the owner's desktop.

**Checkpoint:** branch `i131-ctrl-brush-shortcuts`; evidence in `docs/reviews/evidence/2026-12-21-i131-ctrl-brushes/` and on `z-stack-evidence` under `pr-287/`.
