# A04 — provisional directional palette review (#322)

Refs #230 (A04) and #28. The sole reviewed code change is the headless
[test fixture](https://github.com/TrainerX493/BDRPG/blob/0f81e7fefd0942de20261562b1fa462d95ba856f/tests/directional_candidate_a04.rs)
(blob `e01ed229d47570bda14828456ceb5561e5586242`).

| Review round | Reviewed revisions | Verdict |
| --- | --- | --- |
| Independent | Head `0f81e7fefd0942de20261562b1fa462d95ba856f`; base `b9e1961883b57de8c1dd0116dbb8b9f4d4956e8c`; hosted merge trial `b85252aa5d4cccba9d6bc5a8bcfe1c9072176acb`; head and trial tree `cfd6d16a756d2640b6436d2a9635950a9d082a3b` | [PASS](https://github.com/TrainerX493/BDRPG/pull/322#issuecomment-7966753827); no blocking findings |

## Independent checks

The reviewer reported four clean cases passed and four separately built
incorrect-control specimens compiled and failed at their intended assertions:

| Clean case (passed) | Incorrect control (rejected) |
| --- | --- |
| `a04_candidate_palette_has_32_exact_vectors_and_nominal_headings`: exact compass order, Heading indices, opposite, quarter-turn and reflection at density four | Swapped vector orbits: compass-order assertion |
| `a04_candidate_accepts_only_exact_positive_base_multiples`: positive multiples, exact short-vector and endpoint limits | Incorrect short-vector admission: `[1,0]` assertion |
| `a04_candidate_loop_has_exact_residual_and_two_explicit_closing_pieces`: fixed original, translated and reflected paths; exact residual, explicit two-piece closure | Incorrect single-piece closure: residual assertion |
| `a04_coincident_layout_anchors_do_not_change_cardinal_links`: actual Layout and compiler retain distinct custom-surface owners at the shared anchor position and the same two cardinal Walk links/traversals | Collapsed custom-surface ownership: expected-owner assertion |

The independent run used Rust 1.100.1, four offline Cargo jobs and verified
6 GiB/no-swap scope. Each control had a fresh build target; rejection was at
the assertion, not compilation/setup. The slot was released at 20:33:51 UTC.
A post-test collector was corrected without rerunning; measured peak memory
was not recovered. No editor session or owner workspace was involved.

The original [branch Verify](https://github.com/TrainerX493/BDRPG/actions/runs/51151997649)
(head above) and [PR Verify](https://github.com/TrainerX493/BDRPG/actions/runs/51152054724)
(trial above) completed successfully; the reviewer verified all four cases ran
in debug and release in each.

## Limits and checkpoint

The palette arithmetic is provisional and test-local. The finite example does
not establish general closure, collision, width/joins, density changes,
shorter pieces, angled connectivity/traversal, storage, or real editor
authoring. The actual compiler fixture establishes only the tested cardinal-link
invariance; the fourth control detects owner-identity error, not arbitrary
compiler defects. This is not production readiness, approved palette policy,
Bend proof or a signed law. Neither #230 nor #28 is closed.

No findings require correction or deferral from this review. This summary
records the earlier exact-head result; it is not a new test run or reinspection.
The review record and current-master refresh are still to be integrated;
fresh exact-candidate hosted verification remains separate before merge.
