# Ordinary Walk: indexed same-kind contact tie

[#162](https://github.com/TrainerX493/BDRPG/issues/162) · [PR #323](https://github.com/TrainerX493/BDRPG/pull/323).

| Review | Exact evidence | Verdict |
| --- | --- | --- |
| R1 | Head `4980c22c9cb263f687ea46c60d53c3123f6ad067`, base `b9e1961883b57de8c1dd0116dbb8b9f4d4956e8c`, merge trial `c8235590a472c79c4aa31d1dcc688a656b7a8150`; identical head/trial tree `4a1acfc8b0b6870967c8336bdf119a33deefb330` | [Independent PASS](https://github.com/TrainerX493/BDRPG/pull/323#issuecomment-7966549422) |

The exact typed Rust test `navigation::flat_support_trace::ordinary_same_kind_tie_keeps_first_slot_in_both_record_orders` passed on the clean reviewed tree. For this authored fixture, the independently checked contact observations include both roof candidates and their exact selected winner, despite reverse visitation of the lower slot and reversed authored record order. Winner, blocked traversal, and retained origin agree with the fixture expectation.

The separately compiled, unshipped control A incorrectly selected the first visited candidate on a true tie. It failed at the intended exact-winner assertion: surface #43 instead of #7, both at entry fraction 0.125. The strictly earlier-contact check independently passed on the control. Its canonical patch SHA-256 was `ab75f74b972cca1094e27582d9691f854fa6ea4dffb0cfd06eefe3d36434f94d`. The reviewer used fresh isolated builds, pinned Rust 1.100.1, four offline Cargo jobs and the guarded 6 GiB/no-swap scope; no OOM or native/editor execution.

Hosted [branch Verify](https://github.com/TrainerX493/BDRPG/actions/runs/51155700472) and [PR Verify](https://github.com/TrainerX493/BDRPG/actions/runs/51155789623) passed in debug and release, including this named fixture. [Branch Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/51155700362) and [PR Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/51155789715) also passed on these recorded revisions. Current-base integration checks for later documentation revisions remain separate.

This is one bounded Rust regression under `#[cfg(test)]`. Neither the production source nor a locked Bend statement or definition changed. The result does not establish generalized Rust–Bend equivalence, editor behavior, or closure of #162.
