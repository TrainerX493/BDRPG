# Gaps beside ramps and below doorframes (#313)

[PR #344](https://github.com/TrainerX493/BDRPG/pull/344) closes three places where the 3D Preview showed its dark background: beside a ramp that is higher than the floor next to it (Culvert Crossing), beside one that is lower (Strata), and below a door on a step. They get the teal face that the front of a step has. This is drawing only: links, walk verdicts, collision, the Map View and saved files don't change.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/344#issuecomment-8000367763) | `4049240` | PASS WITH FOLLOW-UPS: four Low |

**Fixed after R1:** a step at either end of a ramp had no front where the climb is too high for the body, and now it has one (R1-1). The tests now notice each of the seven changes that R1 found they missed (R1-3). The guide and the architecture page say exactly which gaps are closed (R1-4).

**Questions for the owner:**

- The faces are teal, like step fronts. Wall gray would blend in, but look like a wall.
- Nothing is drawn below a painted Wall on the higher floor, or at an Opening, so the background still shows there (R1-2). Closing those too would be a separate, small change.

Method, results and scripts: [evidence](evidence/2026-12-23-i313-preview-gaps/README.md). Not covered: a real GPU, macOS and the owner's desktop.
