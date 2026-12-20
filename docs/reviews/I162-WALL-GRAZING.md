# #162: Walk, standing and return at an authored wall face

The [kernel fixture](../../tests/traversal.rs) authors two flat 2 m tiles
with generated walls disabled and one 500 mm Wall on B's south edge, not
on the shared edge. Relative to the north edge, the inner Wall face is
2,000 − 250 = 1,750 mm south; the 1,500 mm body centered at 1,000 mm
reaches 1,000 + 750 = 1,750 mm south. Exact contact without penetration
should allow A → B, separate standing at the authored center of B, and
B → A on the original Preview. The fixture checks the same observations
after shifting the authored geometry two cells east and three south.

On base `691514c85697cefb2bdc45e9620319b94dbfefdc`, staged runtime tree
`d7e8f3b1f18cfd125c132d2cf9507f3eca1875c8`, the author and a fresh
independent reviewer each ran only
`an_authored_side_wall_allows_grazing_arrival_standing_and_return`: one
passed, zero failed, and 30 were filtered in each run. A separate focused
scratch control treated authored Wall contact during horizontal movement
as blocked, without changing standing or Wall geometry. It failed at
the intended first outbound assertion: expected Walk, observed
`Blocked(AuthoredBoundary(…))`. The control is not part of the patch.

This is a finite ordinary Rust game-kernel observation, not a check of
[#99](https://github.com/TrainerX493/BDRPG/issues/99)'s CustomSurface case,
an editor/native observation, a production behavior change, a proof, or
a general correspondence result.
