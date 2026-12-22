# #118 Hold Forward to keep walking: review summary

PR [#305](https://github.com/TrainerX493/BDRPG/pull/305). Owner decisions (2026-12-22): Shift switches between walking and running while Forward is held, once the step under way has finished; held against a wall, the collision nudge repeats at the timing of a step. The second replaces the issue's criterion that a blocked route stops without repeating **for confirmed wall bumps only**. Other refusals retain their initial feedback and stop the hold.

| Round | Reviewed | Verdict | Report |
|---|---|---|---|
| R1 | `f559bf6..849db4e` | PASS WITH FOLLOW-UPS (3 Low, 2 Suggestions) | [comment](https://github.com/TrainerX493/BDRPG/pull/305#issuecomment-7945181284) |
| R2 | Head `138670a41539224ef948c157c1bdd75d432f7f17`; base `94bec43d36a820d0350b43664aea9155e2a96576`; trial `7c7ea350c3754430a94f5a20ef68bbefa5131307` | REVIEW INCOMPLETE (source inspection passed; independent execution and corrected-behavior intended-failure evidence remain) | [comment](https://github.com/TrainerX493/BDRPG/pull/305#issuecomment-7966011884) |

**Fixed after R1 (Low and Suggestions, no further round needed):** a test covers a dialog ending a hold (R1-1). UI.md says any other key or modifier ends it, when Shift can switch pace, and which nudges follow the speed; a test covers Run on Alt+Shift+Up (R1-2). The evidence README says the `turn` row comes from a capture (R1-3). Tests cover the "Restart Preview" refusal and the length of the modifier history (R1-4). The older Run line in the test plan expects the repeated nudge (R1-5). Only tests and docs changed.

**Not reinspected:** those follow-ups, per the owner's rule that Low fixes need no further round.

**Unavailable:** macOS, a real GPU and keyboard, scale 1.5, the light theme and the owner's desktop. 0.5× and 1.5× were checked through the native input adapter, not the running editor.

**Wall-only correction (R2, exact head above):** the existing positive wall identification now keeps the hold armed only for confirmed walls. The author’s two focused in-memory movement checks passed on `138670a`; the [reported branch and PR checks](https://github.com/TrainerX493/BDRPG/pull/305#issuecomment-7963305288) also passed. The fresh reviewer independently read the hosted records and confirmed those two focused cases in both Desktop configurations (435 default and 441 remote tests passed). [Claude’s exact-head receipts](https://github.com/TrainerX493/BDRPG/pull/305#issuecomment-7964789275) establish Linux release verification and ordinary native painting, panning and zooming on `138670a`, including thirteen successive wall bumps; these were executed separately from the wall-only implementation. No additional native repeat is required by [R2](https://github.com/TrainerX493/BDRPG/pull/305#issuecomment-7966011884). The fresh reviewer inspected source and existing receipts but did not execute the focused movement checks or a corrected-behavior intended-failure control; both remain to finish this review, together with current-base CI. The fourteen historical mutation receipts and older recordings identify their original build and do not establish an intended failure of the wall-only correction.

**Checkpoint:** branch `i118-hold-forward`; evidence in `docs/reviews/evidence/2026-12-22-i118-hold-forward/` and on `z-stack-evidence` under `branch-i118-hold-forward/`.
