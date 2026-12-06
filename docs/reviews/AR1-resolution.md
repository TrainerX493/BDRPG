# AR1 resolution · collision module refactor

Review: [AR1-collision-module.md](AR1-collision-module.md) on `a1988d9`: **PASS WITH FOLLOW-UPS**. No Critical, High or Medium findings. The reviewer's probes (3,000 lead seeds, 4,000 seeds with stacked levels, long stairs, 1,752 non-default dimension sets and every link followed with permission denied and allowed, and 300 riser-budget seeds) were byte-identical to the parent `4578f0c`.

| Finding | Severity | Resolution |
|---|---|---|
| L1 grazing along motion untested at the interface | Low | Fixed. Added `motion_that_ends_or_starts_on_a_face_grazes` (the reviewer's test). It fails when the non-strict comparison `enter >= exit` is made strict (`enter > exit`). |
| L2 insertion order remains observable after #8 | Low | Fixed. The module doc and ARCHITECTURE.md now state that insertion order (authored boundaries, generated walls, surfaces, stair treads) is part of the interface contract and remains the tie-break among equally early contacts. A13's completion criterion requires the index equivalence test to compare the reported obstruction. `insertion_order_breaks_ties_in_the_standing_volume` pins the tie in `at`. Issues #8 and #9 carry a comment with this contract. |
| L3 test of a private, unused fraction | Low | Fixed by moving the entry fraction to #8. The private helper is again a boolean `obstructs`, its test was removed, and ARCHITECTURE.md says the module's tests exercise only its interface. |
| S1 insert-before-query | Suggestion | Adopted as documentation: the module doc guarantees that every insertion precedes the first query, so an index may be built once. Enforcing it in the type system is left to #9, which is when it first matters. |
| S2 keep the differential probe | Suggestion | Adopted for #9. The probe sources and expected hashes are committed under [evidence/2026-12-06-AR1-probes/](evidence/2026-12-06-AR1-probes/) (AR1b N1). A comment on #9 points to them and to the reviewer's generators (stacked levels, many surfaces, long flights, varied dimensions, refused budgets) and asks for a full comparison of the reported obstruction. |

After the corrections, all three probes (lead 3,000 seeds, reviewer 4,000 seeds, budget 300 seeds) are still byte-identical to `4578f0c`. There are 56 Rust tests (10 lib, 8 of them collision), passing in debug and release. Formatting, strict Clippy on native and wasm32, the workshop build and 13 + 10 Node tests all pass.
