# Preview wall guides

[PR #112](https://github.com/TrainerX493/BDRPG/pull/112) changes the wall-height cue in Preview. It does not close [#28](https://github.com/TrainerX493/BDRPG/issues/28). Base `91d12a02`. Checkpoint: `checkpoint/i28-wall-guides`.

| Round | Commit | Verdict | Record |
| --- | --- | --- | --- |
| R1 | [`d064a182`](https://github.com/TrainerX493/BDRPG/commit/d064a1825090c1b3eb5cd86c23d63fb81681e126) | Changes required | [Review](https://github.com/TrainerX493/BDRPG/pull/112#issuecomment-7724024480) · [Correction](https://github.com/TrainerX493/BDRPG/pull/112#issuecomment-7724296292) |
| R1b | [`e012ab07`](https://github.com/TrainerX493/BDRPG/commit/e012ab0703530190d90fae89764b317cae8a0956) | Pass | [Reinspection](https://github.com/TrainerX493/BDRPG/pull/112#issuecomment-7724487820) · [Disposition](https://github.com/TrainerX493/BDRPG/pull/112#issuecomment-7724494637) |

[WG-1](evidence/2026-12-15-wall-guides/r1/independent/) was High. The [first build](https://github.com/TrainerX493/BDRPG/tree/697f6ca4adaab75fa0d635219c848ed40f3136d4/branch-p4-wall-elevation-guides) drew ten intervals at full resolution but could show five in a narrow dock. Oblique views showed curved bands. R1b accounts for the physical pixels on both axes and refreshes cached shading when the display size changes. Fresh independent review resolved WG-1. At 3.9 m from the wall, the 393 px dock now shows just the whole-level endpoints. The 768 px dock resolves all ten intervals, including during the turn. A tier fades if its spacing would be misleading.

The [corrected originals and traces](https://github.com/TrainerX493/BDRPG/tree/5372b9afedc7f11c190abb1acf8d904ebbd4c36f/pr-112) include the same 0.0, 0.5 and 1.0 floors in Stepped and Smooth. The close views show five intervals per rise where the floor meets the wall at both 25 and 30 mm per interval. The nearer edge is not a ruler. The reviewer reproduced 120 native frames byte for byte. All 263 paired poses retained their traces. In 65 additional views, 9,674,275 non-wall pixels matched the base. Independent median CPU scene time rose from 8.94 to 9.42 ms close and 20.53 to 21.50 ms oblique, and fell from 7.88 to 7.11 ms docked. These timings exclude the rest of the application. One Linux GPU was tested. No geometry, traversal, save or proof change.

[Implementation checks and timings](evidence/2026-12-15-wall-guides/r1b/) · [Independent checks](evidence/2026-12-15-wall-guides/r1b/independent/) · [Original controls](evidence/2026-12-15-wall-guides/r1/).
