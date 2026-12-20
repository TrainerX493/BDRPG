# Full-width Portal selection (#162)

[#241] gives Tile Space 23 two valid one-way Portal links on one authored
map. The expected links come from the authored transition records and floor
positions, not from the engine's lookup result.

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
`cfc204f7db023ba0fb6397fef1a2df083afa3a4a`. The positive test is unchanged
from that run.

That receipt does not cover missing IDs, all Portal layouts, editor
behavior, or a Bend proof.

## Missing full-width ID follow-up

This game-kernel test extends selection coverage under [Master Directive
§9][environment]. In a separate authored map, the only Portal is 19, from
Tile Space 23 to Tile Space 7. The request for 4,294,967,315 shares the
stored ID's low 32 bits but has no authored transition. Rust returned
`MissingLink` with the complete Transition ID and kept the player at 23.
Requesting 19 on the same Preview then succeeded and committed Tile Space
7. The asserted centres, (−7, 0, 1) m before the move and (1, 1, 9) m
after it, come from the authored cells, the 2 m cell width and the 0.25 m
elevation levels.

The author and a fresh independent reviewer each ran only
`missing_full_width_portal_id_preserves_preview_position` with Rust
and Cargo 1.100.1, locked and offline. Both runs reported **1 passed,
0 failed, 1 filtered out** (exit 0). They used base
`57676ee49b2cc1ff0f8b00b76ccd8c115caf9a66` and exact staged tree
`1e1677ae6872f28f4a862b3c0531876758cb8ab4`. Test file SHA-256:
`0032c1151bb25737333e604f984dd541d9e84a10b71e4b73364cb5380a405a70`.
This note does not change the tested source.

In a separate disposable control, the reviewer replaced only the missing
request with the stored Portal ID and left the expected error unchanged.
The result was `Ok(())`, and the test failed at the exact `MissingLink`
assertion. This establishes that the assertion distinguishes this failed
lookup from a successful Portal request. The control did not mutate
production lookup code or simulate a truncating implementation.

These are finite checks on one authored map, not evidence of editor input,
permission policy, other missing-link conditions or a Bend proof.

[#237]: https://github.com/TrainerX493/BDRPG/pull/237
[#241]: https://github.com/TrainerX493/BDRPG/pull/241
[environment]: ../MASTER-DEVELOPMENT-DIRECTIVE.md#9-environmental-interactions
