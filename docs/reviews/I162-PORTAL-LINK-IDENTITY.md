# Full-width Portal selection (#162)

One authored map gives Tile Space 23 two valid one-way Portal links. The
expected links come from the authored transition records and floor positions,
not from the engine's lookup result.

| Requested Portal ID | Authored destination | Expected committed tile | Landing centre (m, x/y/z) |
| ---: | ---: | ---: | --- |
| 19 | 7 | 7 | (1, 1, 9) |
| 4,294,967,315 | 61 | 61 | (9, 2, −7) |

The two IDs share their low 32 bits. Keeping only those bits would make the
choices indistinguishable. A single Portal could show successful arrival
even if the lookup always chose the only available route. [#237] tested a
separate Portal-to-Walk handoff on one route.

The test checks both exact compiled keys with their directed endpoints and
Portal kind. Two separate in-memory Previews start at Tile Space 23 on the
same unchanged compiled map. Both links have the Portal traversal verdict,
and each request commits the intended tile. The expected centres follow
from the authored cells, 2 m cell width, and 0.25 m elevation levels.

## Verification and limits

The author ran [the focused test](../../tests/portal_link_identity.rs) with
Rust 1.100.1, locked and offline:
**1 passed, 0 failed**. Tested author baseline:
`c357cf4623a8bf54e5868478b2fede35518ea1c9`. Exact test-only tree:
`cfc204f7db023ba0fb6397fef1a2df083afa3a4a`. The source test is unchanged
from that run.

This is a finite positive Rust game-kernel check. It does not cover missing
IDs, all Portal layouts, editor behavior, or a Bend proof.

[#237]: https://github.com/TrainerX493/BDRPG/pull/237
