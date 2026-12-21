# #162: The compiled sweep on a two-pitch ramp's side landing

Independent review: **PASS** for the exact test-only observer and the
two synthetic test cases on base
`45a9a33a15c428e281b34c2f10c79bdb41737b08`, source tree
`57ae01872c9d5f36cd0304f1d1c0d5b3ea8940e6`.

| Round | Reviewed commit | Verdict |
| --- | --- | --- |
| [R1](https://github.com/TrainerX493/BDRPG/pull/274#issuecomment-7903602802) | `bafad3d4241fd7d28d475bc7e07cc8f20b86844f` | PASS |

No findings were deferred, and no changes to the tested source were
required after independent review.

The [fixture](../../src/navigation/profile_sweep_trace.rs) exercises
the actual compiler's profiled collision queries on one directed
Walk, Tile Space #27 to #61. It reads the existing clipped query's
result and does not replace the collision decision or recompute a
public display route. The observer is test-only. The four authored
floor rows match [the existing public-route fixture](../../tests/graded_pitch_landing.rs).

The clear case normalizes successive straight segments without locking
internal subdivision counts. When the body center reaches z = 2,250 mm, the
500 mm body footprint has cleared the high ramp. The exact path drops
12.5 mm, from 162.5 mm to 150 mm, before continuing to #61. Both ends
are standable; the stored Walk is allowed and Preview commits to #61.

Add one small CustomSurface roof, and both ends are still standable.
The actual high sweep reports CustomSurface #1 as the obstruction,
the stored Walk is blocked, and Preview remains at #27. The identity
is observed; no exact contact time or support-interval flags are claimed.

## Exact checks

Both the author and a fresh independent reviewer used locked, offline
Rust and Cargo 1.100.1. Each selector in
`navigation::profile_sweep_trace` ran one test (39 filtered out).

| Selector | Author | Independent |
| --- | --- | --- |
| `compiled_profile_sweep_clears_the_exact_side_landing_transfer` | Pass | Pass |
| `side_landing_roof_blocks_the_high_sweep_without_blocking_standing` | Pass | Pass |

The independent cold run took 6.487 s and the warm run 0.016 s,
with no memory pressure stop. The positive/roof console SHA-256
receipts respectively are
`75155e574a80f62e0c727f16d52f23604654172f5b6fc80ab28b03b2902bf87d`
and `b4fd41c769080746c17b32547921c2437c4c0d41e6f3fe3337465bbb61e5948b`.

The fresh reviewer also ran separate, disposable behavior mutations.
The first compiled and failed at the exact route assertion: the high
leg was 162.6 mm instead of 162.5 mm. The second compiled and failed
at the stored traversal assertion: `Walk` instead of
`Blocked(CustomSurface #1)`. The passing stock tree was unchanged.
The [reproduction and control pins](evidence/2026-12-21-i162-profiled-side-sweep/RESULTS.md)
record each selection and its observed outcome.

This is evidence about the Rust kernel on one directed fixture and
a causal roof control, not a desktop rendering check, Bend replay,
proof of general correspondence, or a statement about every ramp.
[#162](https://github.com/TrainerX493/BDRPG/issues/162) remains open.
