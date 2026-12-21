# #162 wall-grazing proof review

Independent review: **PASS** (receipt `31ea70e9…`) for the exact unsigned
[PR #266](https://github.com/TrainerX493/BDRPG/pull/266) package reviewed at
head `e57132510bbb9bff843310633174412a44c887a7`, base
`9db9f40982965e38145daaf6d5534439961ae867`. Exact trial
`8914a35a28d3e2a3d3afdec6dff962402f9ff110` matched the reviewed
tree `2a72ddc3f39c8363db7bc9027a712ef4b4756f1c`. This is a review
of those pins, not a CI result or review of later changes; see the
[PR checks](https://github.com/TrainerX493/BDRPG/pull/266/checks) for hosted status.

## Checked results

- **W500:** The 0.50 m wall touches without penetrating the footprint.
  The modeled Walk reaches East, the player can stand, and the return Walk
  restores the complete original West state.
- **W600:** The 0.60 m wall overlaps the footprint. The attempted Walk is
  rejected; the model reports the first obstruction at 250 mm along the
  attempted leg. The player does not advance, the complete West state is
  retained, and there is no standing or return step.
- Author and independent Bend 2.0.41 replays both accepted the positive
  proofs. Their separately emitted books passed direct checking. In
  same-declaration direct controls, the checker rejected the wrong proof
  body at the intended root: outbound-to-East in place of return-to-West
  for W500, and a Step equality in place of the required Halted Trace
  equality for W600. The first W500 control produced the intended
  rejection, but its capture assertion expected a diagnostic eight bytes
  shorter. Independent review identified the formatter difference; the
  final matching runs corrected the assertion only.
- The exact scoped Git placement re-emitted both books byte for byte and
  directly checked them successfully (capture
  `b183a3d1292faeb9376efa0dbb66f8cf8fd2567082283266bdf2e438fa26b0eb`).
  Hosted Verify's package check verifies sources and meaning inputs; it
  does not replay either proof.

## Package pins and scope

| Item | Exact pin |
| --- | --- |
| Normalized 67-source inventory (SHA-256) | `419386ab4a9b48aabebd4cf07e886b18bba4733b0c36e2565cf707b24d6f3801` |
| Git model subtree | `0670b02daa7811ab1ff31d0736a179d8b4e74d33` |
| Package inventory (SHA-256) | `d45b217a761eefdce910faa6100c5d05dcd2de05365e71150803ed44a7e807ff` |
| W500 lock (SHA-256) | `d6a3114ff7f3315cdc4f7944318936c699cf51e77d8597eb194e63a120c60e41` |
| W600 lock (SHA-256) | `1655a21e0d855142bdf95718dcc084c2f6079befe516f624b9b9ae78727a347c` |

An optional local whitespace check reported one trailing blank line in
an imported proof source; it was retained to preserve the exact reviewed
source bytes.

These are two closed model fixtures, not a general collision law, owner
sign-off, or production correspondence. The separate Rust regressions
[#256](https://github.com/TrainerX493/BDRPG/pull/256) and
[#259](https://github.com/TrainerX493/BDRPG/pull/259) cover observed
arrival/standing/return and boundary refusal with retained tile and
derived centre, respectively. Neither checks the model's exact first-entry
distance or complete Frame.
