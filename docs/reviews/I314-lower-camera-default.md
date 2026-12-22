# Lower Preview camera by default (#314)

[PR #320](https://github.com/TrainerX493/BDRPG/pull/320) makes Preview start with **Lower camera** checked. Unchecking it gives the earlier, higher view. Only the drawn eye height changes; the choice still isn't saved, and scripted tours keep the higher view.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/320#issuecomment-7965248244) | `15904e1` | PASS WITH FOLLOW-UPS: two Low, one suggestion |

**Fixed after R1:** both recorded editors carried the wrong commit stamp, so both sides were rebuilt from clean checkouts and every capture was retaken (R1-1). A Diagnostics list was open in the 1.5× captures (R1-2). Tests and captures now cover the picture after Play here and after opening another project (R1-3, `077c3a1`). These Low fixes were not reinspected.

**Owner decision (2026-12-22):** the lower camera is the default. It is in the [decision register](../DESIGN-DECISIONS.md).

Method, results and scripts: [evidence](evidence/2026-12-22-i314-lower-camera/README.md). Not covered: the light theme, a real GPU, macOS and the owner's desktop.
