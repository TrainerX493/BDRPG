# Ramp walls in Preview (#291)

[PR #312](https://github.com/TrainerX493/BDRPG/pull/312) makes walls and door frames beside a ramp follow its angle in Preview. Collision, clearance, links and saved maps are unchanged.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/312#issuecomment-7947626074) | `4a2cd66` | PASS WITH FOLLOW-UPS: one Medium, two Low, one suggestion |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/312#issuecomment-7948963953) (new reviewer) | `dc84567` | PASS WITH FOLLOW-UPS: two Low, one suggestion |

**Fixed after R1** (`deec3d3`): a sloped wall top could poke through a ramp crossing above it (R1-1, Medium). Tests now cover a neighbor whose ramp runs the other way and the doorway limit (R1-2), and `UI.md` is right about walls beside steps (R1-3). The PR description mentions the dark triangle at Culvert Crossing's open ramp side, which this change does not affect (R1-4).

**Fixed after R1b** (`ef38d36`): the same poke-through beside a legacy stair flight (R1b-1), tests for which side of a roof covers the wall (R1b-2), and one height for a crossing ramp (R1b-3). These Low fixes were not reinspected; the author reran both reviewers' probes on them, with no pierced floors at default dimensions.

**Known limit, not fixed** (R1b-3): on maps with walls 0.75 m tall or lower, a ramp that starts below a wall's base and climbs past its top can still be cut by the sloped top. R1b saw none at 1 m or taller.

**Owner decision (2026-12-22):** a wall between a ramp and another floor at the same elevation keeps its full height above both. It is in the [decision register](../DESIGN-DECISIONS.md).

Method, traces and scripts: [evidence](evidence/2026-12-22-i291-walls-follow-grade/README.md). Not covered: scale 1.5, the light theme, a real GPU, macOS and the owner's desktop.
