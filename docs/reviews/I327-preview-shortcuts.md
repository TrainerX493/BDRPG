# Keys for the Preview controls (#327)

[PR #339](https://github.com/TrainerX493/BDRPG/pull/339) gives every Preview control a key you can change, shown on its button. Space plays, pauses and resumes, Shift+Space is **Play here**, and R or / reloads. **Stop**, **Teleport**, the lower camera, free-look and movement speed start without a key. **Edit → Shortcuts** has a Preview column for them.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/339#issuecomment-7975428681) | `c940267` | CHANGES REQUIRED: one Medium, three Low, one suggestion |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/339#issuecomment-7976037147) (new reviewer) | `5325377` | PASS WITH FOLLOW-UPS: two Low, three suggestions |

**Fixed after R1** (`21baf65`): keys did nothing while Shift was held to run (R1-1), a key pressed in the same update as another shortcut was dropped (R1-2), R turned a copy while Reload had to wait (R1-3), the documents credited the owner with choices the owner hadn't made (R1-4), and a file with no free key left was refused (R1-5).

**Fixed after R1b** (`900538f`): a Shift combination given to one control could run another (R1b-1), a control on 1 failed while running (R1b-2), and three wordings (R1b-3 to R1b-5).

**Update before merging:** `a99d43d` merged master with #338, which repeats held bumps. Two conflicts, in `held` in `desktop/src/shortcuts.rs` and in the decision register, were resolved by keeping both sides.

**Owner decision (2026-12-22):** the starting keys for Play, Pause, Resume, Play here and Reload, with Stop and Teleport blank but configurable. The other choices are listed as unconfirmed in the [decision register](../DESIGN-DECISIONS.md).

Method, results and scripts: [evidence](evidence/2026-12-22-i327-preview-shortcuts/README.md). Not covered: the light theme, macOS, a real keyboard layout where / needs Shift, a real GPU and the owner's desktop.
