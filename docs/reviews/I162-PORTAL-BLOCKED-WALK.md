# #162 Portal landing persists after an obstructed Walk

This focused Rust regression covers one ordinary cardinal game-kernel
composition under [Master §6](../MASTER-DEVELOPMENT-DIRECTIVE.md#6-navigation-and-movement).
The [previous Portal-to-Walk fixture](I162-PORTAL-WALK.md) checks two
successful commits; the [Portal-ID fixture](I162-PORTAL-LINK-IDENTITY.md)
checks selection between two present Portal IDs. Neither checks a
physically obstructed second move on the same Preview.

| Tile Space | Authored cell (x, z, level) | Foot centre (m, x/y/z) |
|---|---|---|
| 23, Start | (-2, 1, 0) | (-3, 0, 3) |
| 7, Portal landing | (3, -2, 4) | (7, 1, -3) |
| 61, attempted Walk destination | (4, -2, 4) | (9, 1, -3) |

The 2 m tiles and 0.25 m elevation levels give those centres before
compilation. One directed Portal (19) leads from 23 to 7. Tile Spaces
7 and 61 share their x = 8 m edge. Authored Wall 43 is centred on the
far east face of 61 at x = 10 m, not on their shared edge. Its 0.8 m
thickness puts its inner face at x = 9.6 m. The 1.6 m wide body reaches
x = 7.8 m at 7 and x = 9.8 m at 61. At 61 the body and the 3 m tall
Wall overlap in height and depth, with 0.2 m of penetration on x.
Generated walls are off.

The expected graph has the Portal and an ordinary Walk from 7 to 61.
The expected physical readbacks distinguish standing at 7 (clear)
from standing at 61 (blocked by the exact authored edge and Wall ID).
The same obstruction should be reported for the existing Walk. One
engine Preview starts at 23, commits Portal 19 to 7, then attempts the
Walk. It should refuse the second step and still report 7, not 23 or 61.

## Focused verification

The author and an independent reviewer each ran the [one focused Rust
integration test](../../tests/portal_then_blocked_walk.rs) with Rust
1.100.1. The test ran against base
`57676ee49b2cc1ff0f8b00b76ccd8c115caf9a66` and exact staged tree
`d1a09e9aeca6563590ad8a9c2e2051d92407062d` on 2026-12-20 UTC.
Both runs observed a successful Portal to Tile Space 7 and a refused
Walk naming the exact authored Wall 43, with the same Preview still on 7.

| R1b check | Result | Receipt SHA-256 |
|---|---|---|
| Author | 1 passed; Cargo exit 0 | `4a046e39c2537ce6ae327ede951d365aa4e7eb0ccc7035c008878ed1f73f93a6` |
| Independent repeat | 1 passed; Cargo exit 0 | `45b1519b49042e127a6a0d72ff0e823b2844f2dc529ab419f4f6f1aa87cd71b5` |
| Independent observation control | Rejected substituted Wall 44 at the intended assertion; Cargo exit 101 | `4c28526c0ec32194c133452b4dfb6a6fef813244cc522d11165ed4634e1cc8d9` |

The independent control first asserted the real Wall 43 refusal and
the actor still on Tile Space 7. It then substituted Wall 44 in the
observation in a disposable test copy. The intended assertion still
expected Wall 43 and rejected the substituted result. This run used a
fresh target. The first control attempt reused the baseline executable
and is excluded. The control tests the exact assertion, not a mutation
of production code. The independent receipt manifest SHA-256 is
`824af9c4c37c81eabd9f244e94e0f63db8b056ff17f9285c82c65fd9710f39d2`.

## Limits

This verifies the current Rust `Preview` in one ordinary authored
fixture, not the native editor, arbitrary Portal routes or general
model-to-Rust correspondence. The separate Portal-to-Walk model assumes
physical clearance for its successful Walk. A physically blocked Walk
is outside that premise, and this evidence adds no Bend law or proof.
