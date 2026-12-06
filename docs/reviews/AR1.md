# AR1 · Collision module refactor

Architecture refactor 1 moved collision queries behind one module (`a1988d9`), corrected in `a5fe3ae`. The reviewer reports are on PR #19.

| Round | Reviewed | Verdict | Report |
|---|---|---|---|
| AR1 | `a1988d9` | PASS WITH FOLLOW-UPS (Low only) | [PR #19](https://github.com/TrainerX493/BDRPG/pull/19#issuecomment-7465615500) |
| AR1b | `a5fe3ae` | PASS WITH FOLLOW-UPS (1 Low) | [PR #19](https://github.com/TrainerX493/BDRPG/pull/19#issuecomment-7465615742) |

## Fixes applied

- **Grazing contact (L1).** `motion_that_ends_or_starts_on_a_face_grazes` pins the non-strict comparison.
- **Insertion order is contract (L2).** The module doc and ARCHITECTURE.md say insertion order breaks ties among equally early contacts; A13's completion criterion requires an index to report the same obstruction.
- **Private helper (L3).** Back to a boolean `obstructs`; the module's tests exercise only its interface.
- **Insert before query (S1).** Documented; enforcing it in types is left to #9.
- **Durable probes (S2, AR1b N1).** The differential probe sources and expected hashes are in [evidence/2026-12-06-AR1-probes/](evidence/2026-12-06-AR1-probes/), and #9 links them.

Behavior is unchanged: the lead's 3,000 seeds, the reviewer's 4,000 seeds (stacked levels, long flights, 1,752 dimension sets, permissions denied and allowed) and 300 budget seeds are byte-identical to the parent `4578f0c`.
