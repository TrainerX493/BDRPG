# #162: Strict overlap with an authored side Wall blocks a Walk

The [kernel fixture](../../tests/traversal.rs) is the blocked counterpart
to [#256's exact-touch fixture](I162-WALL-GRAZING.md). Two adjacent flat
2,000 mm tiles have no generated walls. The 600 mm authored Wall is
centered on B's south edge, not the shared edge. Its inner face is
2,000 − 300 = 1,700 mm south of the north edge. The 1,500 mm body
centered at z = 1,000 mm extends to z = 1,750 mm, overlapping the face
by 50 mm. A remains clear: its east footprint edge is x = 1,750 mm,
short of the Wall's x = 2,000 mm start. The 500 mm Wall in #256 instead
puts the inner face at z = 1,750 mm, allowing exact touch.

On base `72fdc6ab03718df1ebea9f7ff9bdec420cb11a2b`, staged runtime tree
`6537f7e00c54e29053b0a27d4effc76532695158`, the author and a fresh
independent reviewer each ran only
`an_authored_side_wall_blocks_strict_overlap_without_moving_the_player`:
one passed, zero failed, 31 filtered in each run. The logical Walk existed,
both the traversal verdict and the actual request named the exact authored
Wall as the blocker, and the Preview retained A, whose standing-center
readback remained (1, 0, 1) m. A separate scratch control ignored the authored
Wall during movement while preserving compiled geometry and admitted A.
It failed as intended at the first expected Blocked verdict by returning
Walk instead. The control is not part of the patch.

This bounded Rust kernel observation does not measure continuous entry,
observe a separately stored pose, establish general geometry or native
editor behavior, change production code, or prove W600.
