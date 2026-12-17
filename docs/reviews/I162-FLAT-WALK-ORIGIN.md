# Directed origin for ordinary flat walks

[#162](https://github.com/TrainerX493/BDRPG/issues/162) · [#186](https://github.com/TrainerX493/BDRPG/pull/186) · [Independent R1: PASS](https://github.com/TrainerX493/BDRPG/pull/186#issuecomment-7823377779)

The test compiles two neighbouring, level floors into two real, clear directed `Walk` links. The west `NodeId` is `2^53 + 4` and the east `NodeId` is `2^53 + 3`: distinct `u64` values that would round to the same binary64 number. Both links must retain their exact ordered IDs and the literal foot endpoints `[-3, 0, 9]` and `[-1, 0, 9]` metres in the correct direction.

From the west floor, requesting the existing east-to-west link returns `WrongOrigin` without calling the permission callback or changing the current floor. The position check alone would miss an incorrectly accepted reverse link, since its destination is already west. As a positive control, the west-to-east link invokes the callback with the exact ordered IDs and lands on the east floor.

## Reviewed test and verification

| Pin | Value |
| --- | --- |
| Reviewed head | `f65577e1e87c0cbf3d68ce00a6102c4c6ae63956` |
| Reviewed tree | `1bda9547d05070c230569d8a6aad6a1b3370f96b` |
| Reviewed base | `4d6eae46a5ab419cf2297cbb57be8eece701ac45` |
| Independent receipt manifest SHA-256 | `7beb35802f724413c1b833f7e1577524520dd4cc79393ad3d791b943383873b8` |
| R1 test executable SHA-256 | `0997567051f0dc3827ca35f3259334148e5b74d941a2a85a41decf5909832c14` |
| R1 stdout SHA-256 | `910b00e7943279b1d41afa526101fca92f27952e422584d80c382a683f97d44d` |

The independent capped run selected `ordinary_flat_walk_rejects_reverse_link_from_the_wrong_origin` in `flat_walk_support`: one passed, one filtered, 7.14 s elapsed. [Verify 50173830756](https://github.com/TrainerX493/BDRPG/actions/runs/50173830756) and [Verify 50173839351](https://github.com/TrainerX493/BDRPG/actions/runs/50173839351) both passed; the actual trial preview was `4fcb56e63fe827a8443e9709707fca36085dbc17`. No Desktop paths changed.

This tests full-width tile IDs and origin checks in one compiled map. It does not verify general access policy, cross-map or snapshot identity, serialization, native behaviour, or a Bend law. Runtime code was unchanged; no mutation or alternative check was used.
