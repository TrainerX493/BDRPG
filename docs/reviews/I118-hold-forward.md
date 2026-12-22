# #118 Hold Forward to keep walking: review summary

PR [#305](https://github.com/TrainerX493/BDRPG/pull/305). Owner decisions (2026-12-22): Shift switches between walking and running while Forward is held, once the step under way has finished; held against a wall, the collision nudge repeats at the timing of a step. The second replaces the issue's criterion that a blocked route stops without repeating **for confirmed wall bumps only**. Other refusals retain their initial feedback and stop the hold.

| Round | Reviewed | Verdict | Report |
|---|---|---|---|
| R1 | `f559bf6..849db4e` | PASS WITH FOLLOW-UPS (3 Low, 2 Suggestions) | [comment](https://github.com/TrainerX493/BDRPG/pull/305#issuecomment-7945181284) |

**Fixed after R1 (Low and Suggestions, no further round needed):** a test covers a dialog ending a hold (R1-1). UI.md says any other key or modifier ends it, when Shift can switch pace, and which nudges follow the speed; a test covers Run on Alt+Shift+Up (R1-2). The evidence README says the `turn` row comes from a capture (R1-3). Tests cover the "Restart Preview" refusal and the length of the modifier history (R1-4). The older Run line in the test plan expects the repeated nudge (R1-5). Only tests and docs changed.

**Not reinspected:** those follow-ups, per the owner's rule that Low fixes need no further round.

**Unavailable:** macOS, a real GPU and keyboard, scale 1.5, the light theme and the owner's desktop. 0.5× and 1.5× were checked through the native input adapter, not the running editor.

**Wall-only correction (review pending):** the existing positive wall identification now keeps the hold armed only for confirmed walls. Prepared, not yet executed, focused in-memory movement assertions distinguish authored and generated walls from a missing route, a door, and other non-wall refusals. New execution/review receipts and the required current-head native and Linux release checks remain separate; the older recordings identify their original build.

**Checkpoint:** branch `i118-hold-forward`; evidence in `docs/reviews/evidence/2026-12-22-i118-hold-forward/` and on `z-stack-evidence` under `branch-i118-hold-forward/`.
