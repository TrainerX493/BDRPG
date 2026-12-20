# #162 cross-elevation Portal followed by an ordinary Walk

This one positive Rust fixture checks the Portal→Walk composition proposed
in the [#162 coverage inventory](I162-PRODUCTION-COVERAGE.md#next-positive-fixture-proposed-only).
The earlier same-level reachability replay derives routes from compiled
links; the earlier cross-elevation traversal fixture follows its Portal in
isolation. Here both moves commit on one engine Preview, against answers
derived from authored records before running the comparison.

## Fixed fixture and expected readbacks

Three flat, wall-free 2 m cells, a 0.5 m wide body, and 0.25 m elevation
levels. Each expected centre is `(2x + 1, 0.25 level, 2z + 1)` metres in
X/Y/Z order, where `x` and `z` are the authored cell coordinates.

| Tile Space | Authored cell (x, z, level) | Expected standing centre (m) |
|---|---|---|
| #23 (Start) | (-2, 1, 0) | (-3, 0, 3) |
| #7 (Portal landing) | (3, -2, 4) | (7, 1, -3) |
| #61 (Walk destination) | (4, -2, 4) | (9, 1, -3) |

The gap separates #23 from the wing, so only #7 and #61 share a cardinal
edge. The complete expected link table is one transition #19 from #23 to
#7 with a Portal payload, and the two directed Walk links #7→#61 and
#61→#7. There is no authored return Portal. The test makes only the two
forward moves: Portal #19 then Walk #7→#61. For each it compares the
traversal verdict, committed floor ID, standing centre and separate
standing query at the arrival. The standing queries do not replace the
moving Preview between the two steps.

Portal semantics concern endpoint occupancy, not a swept Walk across
the gap. This unobstructed fixture does not independently verify the
absence of an internal sweep. It observes no invalid movement, native
Teleport UI, overridden permissions, generalized clearance or pose
interpolation. Neither signed R3 nor R7 certifies this cross-elevation
Portal.

## Focused check

```sh
RUSTFLAGS="-D warnings" cargo test --locked --offline --jobs 2 -p bdrpg --test portal_then_walk cross_elevation_portal_then_walk_reaches_expected_landings -- --exact --test-threads=1
```

On 2026-12-19 the unchanged fixture passed against master
`5e1615ac37935bb61de87f1ad14f8e097ca10a2b` (Rust and Cargo 1.100.1,
1 passed, 0 failed). The same Preview reached #7 via Portal #19, then
#61 via Walk. A separate standing query admitted each arrival. No other
test, editor, or proof checker ran. This is one bounded production
observation, not a model proof or general correspondence result.

## Independent review

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/237#issuecomment-7874678761) | [`3930285`](https://github.com/TrainerX493/BDRPG/commit/39302852344e1d261d3ea77c46cdafe35df69f09) | PASS |

The independent unmodified run passed one focused case. The review also
verified a separate disposable behavior control: the Walk reported
success but left the player at #7 instead of #61, and the unchanged
test rejected that committed landing. The test and the production
checkout were unchanged. This does not add native or formal evidence.

## #252: Rust–Bend comparison on the same fixture

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/252#issuecomment-7879733398) | [`61a9897`](https://github.com/TrainerX493/BDRPG/commit/61a9897a3ba113eed3f818e347f27a0beb05262f) | PASS |

Author and independent checks each recorded one pass and one ignored
test by default, and two passes when the Bend comparison was enabled.
Both engines agreed on the two ordered steps, from Start #23 through
Portal #19 to #7 and then by Walk to #61. The controls rejected a Walk
that reported success but stayed at #7, and rejected a different authored
input before the Bend subject ran. See the
[tracked comparison instructions](../../verification/portal-walk-readback.md).

No corrections, deferrals or reinspection remained for this review.
[#252](https://github.com/TrainerX493/BDRPG/pull/252) merged at
[`5f1bc7f`](https://github.com/TrainerX493/BDRPG/commit/5f1bc7f87a3d0d2b0001a3d85e237f082e002540)
with the reviewed tree unchanged; [master Verify passed](https://github.com/TrainerX493/BDRPG/actions/runs/50576030622).
This is one positive kernel-to-model witness, not a proof replay, native
editor verification or general correspondence result.
