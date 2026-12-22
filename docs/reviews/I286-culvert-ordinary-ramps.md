# Culvert Crossing: ordinary ramps and interior wall contact

| Scope | Reviewed source | Verdict |
| --- | --- | --- |
| Exact combined generator, historical-fixture preservation, and renderer | `2ba770067f2257d76176341bf989eb129e31ded9` / `fceffe42a4f947a9a579fd5d250934e6c7fec28c` | PASS |
| Independent matched stock take, renderer performance, and general Desktop evidence | Same source | PASS |

[Independent Max review](https://github.com/TrainerX493/BDRPG/pull/294#issuecomment-7939072412) · [Immutable evidence](https://github.com/TrainerX493/BDRPG/tree/c8e074dc3fea6b61bfe6afa5ce43ed910e2921e7/branch-codex-286-culvert-ordinary-ramps).

The exact current generator/tour and formatter-reviewed renderer bytes combine without change. The separate generator and renderer focused positives passed; the independent compiled Smooth-off and missing-contact controls failed the intended assertions. Ordinary Play retained all 47 sampled states. The two actual matched 199-frame takes have identical movement traces; both large ramp-side visual gaps close while bridge separation and genuine upper-gallery air remain. In one warmed scene benchmark true contact added about 0.28 ms; the two no-contact cases varied within noise.

General Linux post-release verification passed 428 release tests, 12 input cases, all 12 isolated folder-picker cases, and two expected-negative controls. The separate actual private Sway smoke confirmed one normal paint, then pan and zoom retaining the same in-memory revision and map counts. Both on-disk copies remained unchanged. No Save, owner monitor, pinch, or 1.5-scale claim. All four hosted checks passed on the reviewed source head; final integration checks retrace the docs-only change.

No outstanding findings. No whole-wall alignment, broader law, legacy retirement, or geometry/persistence change from the visual patch. #162, #286 and #291 remain open. Final checks are tracked on [PR #294](https://github.com/TrainerX493/BDRPG/pull/294).
