# Flat standing pose and authored Wall identity

| Change | Reviewed source | Result |
| --- | --- | --- |
| [#171](https://github.com/TrainerX493/BDRPG/pull/171) | One flat tile and one authored wall | The exact narrow body clears it; the wider body reports the wall. The [causal follow-up](https://github.com/TrainerX493/BDRPG/pull/171#issuecomment-7814679700) records the negative evidence added after merge. |
| [#174](https://github.com/TrainerX493/BDRPG/pull/174) | `7c2e8c3a`, two separated flat tiles and different North and West Walls | Both standing poses are stable. At 249.5 mm clearance neither Wall blocks; at 200.5 mm overlap both report their exact authored IDs. Omitting West leaves only North blocking. [Independent Max review](https://github.com/TrainerX493/BDRPG/pull/174#issuecomment-7814631263). |

The #174 test passed in debug and release in [branch Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50104441038) and [trial Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50104523056), before this documentation.

One disposable control substituted ID 1 only in the reported occupancy result. It did not change the geometry, pose, edge, elevation, or authoritative collision data. The two unchanged focused tests failed at their intended ID assertions: #171 expected 43; #174 expected 4294967339 for its North Wall with the correct edge and elevation. The #174 control stops at North, so it does not independently demonstrate a West-only reporting error.

These observations establish neither support nor general clearance or traversal correctness. The authored boundary-to-compiler correspondence and Bend proof work in [#162](https://github.com/TrainerX493/BDRPG/issues/162) remain open.
