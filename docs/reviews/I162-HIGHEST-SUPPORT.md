# #162 height of the body on ramps and steps

[ARCHITECTURE](../ARCHITECTURE.md) says that a body standing on or crossing a ramp uses "the highest point on the supporting surfaces under the flat footprint", side entries and joins to flat ground included. Until now that was checked on hand-picked fixtures. [The test](../../tests/ordinary_highest_support.rs) checks it on 8,000 generated layouts (fixed seed), after #345 removed stairs and left ordinary steps and ramps as the only climbs.

## What it compares

Each layout is a pair of neighboring Tile Spaces and the six around them, with generated heights, Smooth uphill choices, walk direction, position (also negative and near the elevation limits), cell size, body width, elevation increment and step allowance. The expected answers come from those inputs alone:

- which tiles get a ramp, from the authored rule
- the resting height at both centers
- the height along the whole walk, both ways. Between the places where a floor edge or center passes under the body, the highest support is convex and the route is straight. Agreement at three points inside such a piece is therefore agreement on all of it.
- the verdict and the tile the player ends on. In open space the only refusal is a rise beside a ramp above `step_mm`, blamed on the higher floor. Plain steps are limited only by the 0.7 link rule.

The test also requires enough walks of each kind: ramps, plain steps, allowed and refused rises, and walks where one floor overtakes the other while the body is on both. The last kind needs a body wider than half a Tile Space.

No disagreement was found, so production code is unchanged.

## Each part catches its fault

Each change below was made alone in a scratch build, and the test failed:

| Change | Fails at |
| --- | --- |
| Rising or falling ramp measured under the body's center instead of its edge | end heights |
| A ramp across the walk does not raise the body, or only one of its sides does | end heights |
| Step allowance made exclusive | verdict |
| The lower floor blamed for a refusal | verdict |
| A floor that overtakes the other is ignored | the route builder's own assertion |
| A plain step lifts too late | height along the walk |
| Standing height ignores the ramp | standing height |

## Limits

Generated evidence on finite inputs, not a proof. Stacked floors, custom surfaces, walls, doors and roofs are left out here and keep their own tests. Route points are read back in meters and compared within 0.001 mm. The refusal limit is compared exactly.

## Reviews

| Round | Reviewed | Verdict |
| --- | --- | --- |
