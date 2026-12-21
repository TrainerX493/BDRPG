# #162: Compile the first fractional treads at the #84 crossing

Independent review: **PASS** for the one [synthetic fixture](../../tests/traversal.rs)
on base `e6ca25ce1ba1da9a54625e9d590c2d13bf71ee68`, test-only tree
`96f3dfe48e8f7465daea545ce5a31a00e480658f`.

| Round | Reviewed commit | Verdict |
| --- | --- | --- |
| [R1](https://github.com/TrainerX493/BDRPG/pull/276#issuecomment-7904169303) | `073f9a98dd25abe6faf998a80666e0c0fa5b3970` | PASS |

No findings were deferred or required source corrections.

[The earlier #84 review](I83.md) verified the clearance and the identity
reported by the crossing, not the absolute fractional heights of
the compiled route and treads. The fixture here uses the existing
four-floor base-0, rise-700 mm crossing. With a 250 mm step allowance
each flight takes three equal risers. The lower first lift and tread
must be at 700/3 mm. The upper flight starts at 1,800 mm, so its first
lift and tread must be at 6,100/3 mm. The difference is 1,800 mm.
The numbers come from the authored inputs, not from the reported
clearance or a reconstruction of the engine's flight output.

Read the actual compiled `StairFlight` at both body heights and
compare its first route lift and the min/max height of the first
horizontal tread. The only tolerance is `1e-9` mm for f64 readback
and conversion, not for the collision verdict. The public flights
are unchanged when the body height goes from 1,800 to 1,801 mm.
At 1,800 mm the stored Stair succeeds and Preview reaches B;
at 1,801 mm the stored and actual result report
`StairTread(TransitionId(2))`, and Preview stays at A.

The [exact independent executions](evidence/2026-12-21-i162-fractional-stair-crossing/CHECKS.md)
passed on stock and rejected a disposable rounded-public-tread
mutation at the new absolute height assertion. No production
change ships. This observes one Rust fixture, not the first-contact
fraction, a winning tread index, a Bend proof, or renderer behavior.
