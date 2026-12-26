# #162 height of the body on ramps and steps

[ARCHITECTURE](../ARCHITECTURE.md) says that a body standing on or crossing a ramp uses "the highest point on the supporting surfaces under the flat footprint", side entries and joins to flat ground included. Until now that was checked on hand-picked fixtures. [The test](../../tests/ordinary_highest_support.rs) checks it on 8,000 generated layouts (fixed seed). In 7,442 of them the two middle floors join, 4,415 of those walks touch a ramp and 1,780 are refused. The rest rise more than 0.7 and must have no link. This comes after #345 removed stairs and left ordinary steps and ramps as the only climbs.

## What it compares

Each layout is a pair of neighboring Tile Spaces and the six around them, with generated heights, Smooth uphill choices, walk direction, position (also negative and near the elevation limits), cell size, body width, elevation increment and step allowance. The expected answers come from those inputs alone:

- which tiles get a ramp, from the authored rule
- the resting height at both centers
- the height along the walk, both ways. Split the walk at the route's own corners and wherever a floor edge or center passes under the body. In each piece the highest support is convex and the route is straight. A convex curve that meets a line near both ends and in the middle follows it everywhere between, so three samples cover each piece except the outer millionth at either end. Corners and vertical lifts have no samples of their own. A wrong lift shows in the pieces beside it or in the verdict.
- the verdict and the tile the player ends on. In open space the only refusal is a rise beside a ramp above `step_mm`. ARCHITECTURE sets that limit; blaming the higher floor is the kernel's present behavior, pinned here. Plain steps are limited only by the 0.7 link rule.

The test also requires enough walks of each kind: ramps, plain steps, allowed and refused rises, and walks where one floor overtakes the other while the body is on both. The last kind needs a body wider than half a Tile Space.

No disagreement was found, so production code is unchanged.

Since 2026-12-25 ([#360](https://github.com/TrainerX493/BDRPG/pull/360)) there is no limit at `step_mm`. The test now expects every one of these walks to be open.

## Each part catches its fault

Each change below was made alone, and the test failed:

| Change | Fails at |
| --- | --- |
| Rising or falling ramp measured under the body's center instead of its edge | end heights |
| A ramp across the walk does not raise the body, or only one of its sides does | end heights |
| Step allowance made exclusive | verdict |
| The lower floor blamed for a refusal | verdict |
| A floor that overtakes the other is ignored (release build; a debug build stops in the route builder's own assertion) | height along the walk |
| Only an overtake late in a piece is drawn wrong | height along the walk |
| A plain step lifts too late | height along the walk |
| Standing height ignores the ramp | standing clearance |
| A rise of exactly one in one gets no ramp | the list of ramps |

## Limits

Generated evidence on finite inputs, not a proof. Stacked floors, custom surfaces, walls, doors and roofs are left out here and keep their own tests. Heights are read back in meters and compared within 0.00001 mm. The refusal limit is compared exactly, but the generated rises don't land within a fraction of 0.1 mm above it on purpose.

## Reviews

| Round | Reviewed | Verdict |
| --- | --- | --- |
| R1 | `8cba037a` | [CHANGES REQUIRED](https://github.com/TrainerX493/BDRPG/pull/347#issuecomment-8014081565): one Medium. The three samples sat too far from the ends of each piece, so a late overtake could be wrong unseen. Two Low, one suggestion. The reviewer's own 1.28 million layouts found no disagreement with the kernel. |
| R1b | `db7981b3` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/347#issuecomment-8014244591): R1 corrected. One Low on wording and one suggestion, both taken: samples moved closer to the ends, and half of the wide layouts are reflected too, by their heights and not every Smooth uphill choice. Low fixes need no further round. |
| Second Lead | `5933feb2` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/347#issuecomment-8014501496), source and existing records only: two Low on wording, both taken. |
