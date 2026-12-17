# Flat standing pose and authored Wall identity

| Change | Reviewed source | Result |
| --- | --- | --- |
| [#171](https://github.com/TrainerX493/BDRPG/pull/171) | One flat tile and one authored wall | The exact narrow body clears it; the wider body reports the wall. The [causal follow-up](https://github.com/TrainerX493/BDRPG/pull/171#issuecomment-7814679700) records the negative evidence added after merge. |
| [#174](https://github.com/TrainerX493/BDRPG/pull/174) | `7c2e8c3a`, two separated flat tiles and different North and West Walls | Both standing poses are stable. At 249.5 mm clearance neither Wall blocks; at 200.5 mm overlap both report their exact authored IDs. Omitting West leaves only North blocking. [Independent Max review](https://github.com/TrainerX493/BDRPG/pull/174#issuecomment-7814631263). |

The #174 test passed in debug and release in [branch Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50104441038) and [trial Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50104523056), before this documentation.

One disposable control substituted ID 1 only in the reported occupancy result. It did not change the geometry, pose, edge, elevation, or authoritative collision data. The two unchanged focused tests failed at their intended ID assertions: #171 expected 43; #174 expected 4294967339 for its North Wall with the correct edge and elevation. The #174 control stops at North, so it does not independently demonstrate a West-only reporting error.

These observations establish neither support nor general clearance or traversal correctness. The authored boundary-to-compiler correspondence and Bend proof work in [#162](https://github.com/TrainerX493/BDRPG/issues/162) remain open.

## Coplanar walk and the supported path

[#175](https://github.com/TrainerX493/BDRPG/pull/175) adds one separate test: two ordinary, edge-adjacent authored floors at elevation −753 mm, with 2,401 mm tiles and a 1,201 mm body. The expected strip derives from authored rectangles and exact doubled-millimeter footprint math, not compiled collision geometry. All route segments must stay on that plane with the square footprint entirely on the strip. The test reaches actual compiled Walk, allows exactly one permission callback, and checks committed destination and admissible standing in each direction.

The selected test passed locally in debug and in debug and release in [branch Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50121977622) and [trial Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50121999825) for the initial test-only `dd55acfd`. The verified initial trial was `266a0c674d8476221c1d8ec8124fb5e75627195f`. The same test file and root code are unchanged by the refresh to merged dialog guards `bd0abd85`.

A separate unshipped control kept both endpoints but lifted only two interior vertices of the ordinary flat route by 25 mm. The unchanged selected test compiled and reached the expected forward permission, arrival and endpoint assertions. Its next support assertion rejected −0.728 m instead of −0.753 m. It stops before the reverse direction, so the negative run does not establish a reverse-only failure.

This checks a bounded real kernel route, not a general support verdict or a native camera replay. Graded floors, custom surfaces, and a signed Bend law remain out of scope. [#162](https://github.com/TrainerX493/BDRPG/issues/162) stays open.
