# #162 Portal clearance at two ordinary flat landings

This focused Rust test checks one bounded game-kernel behavior under
[Master §6](../MASTER-DEVELOPMENT-DIRECTIVE.md#6-navigation-and-movement).
The [flat Portal traversal test](../../tests/traversal.rs) checks the
compiled low-landing obstruction but does not follow that refused link.
The [graded-seam test](../../tests/graded_seams.rs) follows a Portal into
a promoted landing, with a custom roof; it does not retry by taking a
different Portal in that Preview. The [Portal-ID fixture](I162-PORTAL-LINK-IDENTITY.md)
takes a different fresh Preview for each of two clear links. This
fixture checks the order of two requests on one unchanged flat map.

| Tile Space | Authored cell (x, z, level) | Centre (m, x/y/z) |
|---|---|---|
| 29, Start | (-3, 2, 0) | (-5, 0, 5) |
| 8, low landing | (0, 4, 4) | (1, 1, 9) |
| 113, overhead slab | (0, 4, 11) | (1, 2.75, 9) |
| 72, clear landing | (4, -3, 4) | (9, 1, -5) |

The 2 m squares and 0.25 m elevation levels determine the centres.
The 0.5 m body footprint fits inside each square. Standing on 8
would put the head at 2.80 m; slab 113 sits at y = 2.75 m across the
same square, giving only 1.75 m of headroom for a 1.80 m body. The
clear landing is at the same elevation as 8 but has no overhead slab.
There are no walls or additional linked tiles.

Both directed Portal links must exist: 14 from 29 to 8, and 35 from
29 to 72. Portal 14 must return the exact obstruction for authored
floor 113 and leave the player at 29. The same Preview then follows
Portal 35 and commits 72 at the authored centre. Both requests use
the same compiled map; the test neither restarts Preview nor changes
the fixture between requests.

## Focused Rust verification

The author and a separate reviewer each ran the [focused integration
test](../../tests/portal_flat_landing.rs) with Rust 1.100.1 on
2026-12-20 UTC. Both exact runs used base
`57676ee49b2cc1ff0f8b00b76ccd8c115caf9a66` and staged tree
`11a56c1f24732555e0278c8082e0008f8dc5e995`. Each observed the
blocked Portal naming floor 113 with the player unchanged at 29, then
the clear Portal committing 72 at the authored centre on the same
Preview.

| R1b check | Result | Log SHA-256 |
|---|---|---|
| Author | 1 passed; Cargo exit 0 | `c1b7c30c43b922db7265c4a52ca504d8f4dbabaa59aa24e2a5a47eaec43cc967` |
| Independent repeat | 1 passed; Cargo exit 0 | `e96de23db7bd452a5add87b2b11a5e6395911bb8116b34ff0e2a876c80e02f25` |
| Independent observation control | Rejected substituted floor 8 at the intended assertion; Cargo exit 101 | `0b4deaa7d2fb94e9a3e9a9ee12ec119c21ed1dd62cb25b4d782a9602821ad6e1` |

In a disposable test copy and separate build target, the independent
control first required the real refusal naming floor 113 and the
player still at Start 29. It then substituted floor 8 in the observed
obstruction. The intended exact-ID assertion rejected it while
expecting floor 113. This checks the assertion; no production code
was changed or mutated.

## Limits

This verifies the current Rust Preview on one ordinary flat,
endpoint-occupancy fixture. It does not rank multiple obstructions,
exercise a swept route through a Portal, or establish native editor
behavior, general model-to-Rust correspondence, or a Bend proof.
