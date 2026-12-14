# Closed spaces between Preview stair treads

[PR #110](https://github.com/TrainerX493/BDRPG/pull/110) · [Culvert Crossing and Lantern Abbey checks](evidence/2026-12-14-i28-stair-risers/) · [Screenshots](https://github.com/TrainerX493/BDRPG/tree/bf9168ee254fb66d867ab8fdb89e75992124a17e/pr-110/)

Preview now draws each stair front between its two existing heights. It does not enclose the sides or change travel, collision, clearance, saved records or playback.

| Review | Candidate | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/110#issuecomment-7714951671) | `5aaeec25fba95a8db9ec14eec496e1492fb428c7` | Pass. No implementation defects. E1 (Low) corrected and rechecked. |

[Response](https://github.com/TrainerX493/BDRPG/pull/110#issuecomment-7714952640): The camera had not settled at frame 163, although the actor was already on #135. The corrected comparison uses frame 171, with matching views on the bridge. The extra visible faces increased the CPU cost of the view from the foot of the stairs. The [timings and limits](evidence/2026-12-14-i28-stair-risers/#checks) are for the renderer only.

Only the review record, replay instructions and test plan changed after review. Checkpoint: `checkpoint/i28-stair-risers`.
