# Preview keeps playing on focus loss, plays on Reload and resumes on a click (#328)

[PR #341](https://github.com/TrainerX493/BDRPG/pull/341) stops Preview pausing when the window loses focus, makes a successful Reload play, leaves the walk alone when a Reload is refused, and lets a plain click in the paused view resume.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/341#issuecomment-7976038579) | `7fc191c` | CHANGES REQUIRED: one Medium, three Low. [Answers](https://github.com/TrainerX493/BDRPG/pull/341#issuecomment-7976047337) |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/341#issuecomment-7976307655) | `a334e5b` | PASS WITH FOLLOW-UPS: one Low. [Answers](https://github.com/TrainerX493/BDRPG/pull/341#issuecomment-7976653559) |
| [R2](https://github.com/TrainerX493/BDRPG/pull/341#issuecomment-7976990942), after merging `master 5132b26` (#338) | `45b8f38` | PASS WITH FOLLOW-UPS: one Low |

**Fixed:** the input traces are published (R1-1). Tests cover a key marked as already down being forgotten when the window loses focus again, through winit's own focus event (R1-2, R1b-1), and a held Back nudge ending on focus loss itself (R2-1). The PR's images and links are repaired (R1-4, R1b-2). No round found a defect in the shipped code. After R2 only that one test line and this summary were added, so they were not reinspected.

**Deferred, R1-3 (Low):** Ctrl or Shift pressed in another window and still held on return isn't seen, so that Ctrl+click resumes. Bevy doesn't report it on Linux, and every shortcut on `master` has the same gap. Whether to file an issue is the owner's call.

**Reading of the issue:** a refused Reload "preserves the current walk" by leaving it playing or paused, as it was. It is in the [decision register](../DESIGN-DECISIONS.md).

Method, results and scripts: [evidence](evidence/2026-12-22-i328-preview-focus/README.md). Not covered: the light theme, macOS, Windows, a real GPU or keyboard, and a full window manager.
