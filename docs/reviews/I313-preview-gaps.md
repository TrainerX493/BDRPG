# Gaps beside ramps and below doorframes (#313)

[PR #344](https://github.com/TrainerX493/BDRPG/pull/344) closes the places where the 3D Preview showed its dark background between two floors close enough to step between: beside a ramp that is higher than the floor next to it (Culvert Crossing) or lower (Strata), and below a door, a painted wall or an opening on a step. They get the teal face that the front of a step has. This is drawing only: links, walk verdicts, collision, the Map View and saved files don't change.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/344#issuecomment-8000367763) | `4049240` | PASS WITH FOLLOW-UPS: four Low |
| [R2](https://github.com/TrainerX493/BDRPG/pull/344#issuecomment-8006558030) | `f2ec2ef` | CHANGES REQUIRED: one High (a failing test), three Low |

**Fixed after R1:** a step at either end of a ramp had no front where the climb is too high for the body, and now it has one (R1-1). The tests now notice each of the seven changes that R1 found they missed (R1-3). The guide and the architecture page say exactly which gaps are closed (R1-4).

**Owner decision, after R1:** close the gaps below painted walls and at openings too (R1-2). Until then an opening on a step deliberately drew nothing.

**Fixed after R2:** an older test still expected no front behind a wall, so the test suite failed (R2-1). Steps under a balcony or with a blocked climb kept their gap (R2-2), and the rule for stacked floors missed one at the same elevation (R2-3). One rule from the floors alone, `Dungeon::closes_gap`, now decides for steps and ramps, which also removed the list of walled pairs. The missing tests are added (R2-4).

**Question for the owner:** the faces are teal, like step fronts. Wall gray would blend in, but look like a wall.

Method, results and scripts: [evidence](evidence/2026-12-23-i313-preview-gaps/README.md). Not covered: a real GPU, macOS and the owner's desktop.
