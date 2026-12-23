# Preview camera height in elevation units (#335, Stage A)

[PR #340](https://github.com/TrainerX493/BDRPG/pull/340) replaces the **Lower camera** checkbox with **Low**, **High** and a height typed on the elevation scale, and adds the **Eye** readout under the picture. Only the drawn picture uses the height, and it isn't saved. Preview starts with **High**.

**Approved height (owner, 2026-12-22):** High is 0.50, which is 1.25 m at the default scale of 2.50 m per 1.00, and Preview starts with it. #336 (scaling) starts from this height.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/340#issuecomment-7975492604) | `848ac79` | PASS WITH FOLLOW-UPS: one Medium, four Low |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/340#issuecomment-7976364846) (new reviewer) | `69abbef` | PASS WITH FOLLOW-UPS: three Low |
| [R2](https://github.com/TrainerX493/BDRPG/pull/340#issuecomment-7977036806) (new reviewer, last changes only) | `b2394f6` | PASS WITH FOLLOW-UPS: one Low |
| [R3](https://github.com/TrainerX493/BDRPG/pull/340#issuecomment-7979396402) (new reviewer, last changes only) | `0093859` | PASS WITH FOLLOW-UPS: two Low |
| [R4](https://github.com/TrainerX493/BDRPG/pull/340#issuecomment-7983225616) (new reviewer, last changes only) | `c4b1cf3` | PASS WITH FOLLOW-UPS: three Low |

**Fixed after R1 (`7922079`):** the click that closed the menu also painted the map (R1-1, Medium). Esc now goes back to the height before typing (R1-2), the presets' hints no longer cover the other numbers (R1-3), a test reads the Eye hint (R1-4), and UI.md says that walking waits until the menu is closed (R1-5).

**Fixed after R1b (`22b06f4`, `a00ff97`):** map tabs, Diagnostics and the Inspector take the closing click again, and only the Map View ignores it (R1b-1). The menu title's hint moved beside the menu (R1b-2), and UI.md says exactly which click is ignored (R1b-3).

**Update:** `4077362` merged master with #338 (repeated bumps). The one conflict was two neighboring rows of the decision register.

**Fixed after R2 (`db903e4`):** at UI scale 1.5 the menu title's hint had no room beside the menu and still covered Low and High (R2-1). It now wraps. A test covers it in the whole workspace, and the evidence in all four windows.

**Update:** `55bf942` merged master with #341 (Preview playback), with one conflict in the header of `panel.rs`. There a click in the paused view resumes the walk, and so did the click that closes the camera menu when press and release arrived in one update. `e4d83ac` fixes that, with a test.

**Update:** `7e554b5` merged master with #339 (Preview keys). It replaced the menu that #339 had put a key hint in, so the **Preview lower camera** key now switches **Low** and **High**, and goes to **Low** from a typed height. Typing a height runs no Preview key, which a test covers.

**Fixed after R3 (`f31aed9`):** the camera key ignored its first press after a typed 0.30, because it didn't count that as Low (R3-1). The published screenshots were relabeled with their real base commit (R3-2). Checks, captures and breakages were rerun at `f31aed9` against `master 5562a31`.

**The owner's choice (`97cd12a`):** until then High was the map's eye height, 0.66 (1.65 m), and Preview started with Low. Low is unchanged. A typed 0.66 still gives the old view. Scripted tours keep the map's eye height. Checks, captures and breakages were rerun at `97cd12a`.

**Fixed after R4 (`a40d113`):** one breakage (M1) didn't compile, so it was rewritten and `mutate.py` now fails when that happens (R4-1). On a map whose own eye is lower than 0.50, High's hint says so (R4-2). The height is recorded on #335 (R4-3). Checks and captures were rerun at `a40d113`.

Method, results and scripts: [evidence](evidence/2026-12-23-i335-camera-height/README.md). Not covered: the light theme, a real GPU, macOS and the owner's desktop.
