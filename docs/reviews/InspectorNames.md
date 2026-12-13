# Inspector · Long names and Tile Spaces

[PR #78](https://github.com/TrainerX493/BDRPG/pull/78) changes the Inspector only. Floor still names the brush.

| Review | Candidate | Result |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/78#issuecomment-7681405881) | `5f8b3cb` | Pass with follow-ups. All 128 layouts and 256 hover checks passed. Narrow panels kept the full map ID and both counts visible. |

R1-L1 (Low): a tooltip taller than the screen can hide the last lines of an extreme name. At 1.5×, 1,200 consecutive W characters fit but 1,500 did not. A scrollable name viewer would be a separate interaction; the name remains intact. Existing fonts still lack some glyphs. The bottom status bar is separate from this change.

[Reproduce the comparison](evidence/2026-12-13-inspector-names/). No unresolved blockers. Local checkpoint: `checkpoint/inspector-map-names`.
