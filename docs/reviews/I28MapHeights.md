# Map View · Floor heights

[PR #77](https://github.com/TrainerX493/BDRPG/pull/77) covers the 2D floor display in [#28](https://github.com/TrainerX493/BDRPG/issues/28), not the entire editor plan.

| Review | Candidate | Result |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/77#issuecomment-7681202229) | `b1afd6c` | Pass. All 11,934 sampled cells and 176 ties matched. Both modes preserved navigation and saved bytes. Seven deliberate regressions failed as expected. |

[Reproduce T17](evidence/2026-12-13-i28-map-heights/). No open findings. The existing frame stall when a stroke commits remains. Local checkpoint: `checkpoint/i28-map-floor-heights`.
