# Lower Preview camera by default (#314)

[PR #320](https://github.com/TrainerX493/BDRPG/pull/320) makes Preview start with **Lower camera** checked. Unchecking it gives the earlier, higher view. Only the drawn eye height changes; the choice still isn't saved, and scripted tours keep the higher view.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/320#issuecomment-7965248244) | `15904e1` | PASS WITH FOLLOW-UPS: two Low, one suggestion |
| [R2](https://github.com/TrainerX493/BDRPG/pull/320#issuecomment-7970976895) (new reviewer) | `44ed0c0` | PASS WITH FOLLOW-UPS: one Low, one suggestion |

**Fixed after R1:** both recorded editors carried the wrong commit stamp, so both sides were rebuilt from clean checkouts and every capture was retaken (R1-1). A Diagnostics list was open in the 1.5× captures (R1-2). Tests and captures now cover the picture after Play here and after opening another project (R1-3, `077c3a1`).

**Update before merging:** `f08ce8a` and `bad87ef` merged master with #305 (hold Forward) and #312 (ramp walls). Four small text conflicts with #305 were resolved by keeping both sides. R2 checked the merges, confirmed the R1 fixes, and found that holding Forward still walks and bumps under either camera.

**Fixed after R2:** the PR description and this summary described the state before the merges (R2-1). The probe of the repeating wall bump is now in the evidence folder (R2-2).

**Owner decision (2026-12-22):** the lower camera is the default. It is in the [decision register](../DESIGN-DECISIONS.md).

Method, results and scripts: [evidence](evidence/2026-12-22-i314-lower-camera/README.md). Not covered: the light theme, a real GPU, macOS and the owner's desktop.
