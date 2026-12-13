# Save status on long map names

[PR #79](https://github.com/TrainerX493/BDRPG/pull/79) changes only the bottom bar. It keeps Saved or Unsaved and the read-only elevation warning visible.

| Review | Candidate | Result |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/79#issuecomment-7681734452) | `6a1bf58` | Pass. 432 layouts, 106 hover checks, 72 save/reopen checks. Changes stayed within the status bar in all six native pairs. |

No unresolved findings. At the minimum supported width with a 20-digit ID, the lowest possible elevation and a long refusal all at once, playability and refusal previews can shrink to “No…” and “Coul…”. Hover for details. A tooltip taller than the screen can still clip.

[Replay and timings](evidence/2026-12-13-status-readability/). Local checkpoint: `checkpoint/status-readability`.
