# Preview keeps its picture while the view moves

[PR #413](https://github.com/TrainerX493/BDRPG/pull/413), for [#408](https://github.com/TrainerX493/BDRPG/issues/408).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/413#issuecomment-8222704348) | `03926ed6` | PASS WITH FOLLOW-UPS, one Medium, two Low and one suggestion |

R1 confirmed the cause in the sources, brought the fault back by reversing the rule, and measured the same blank counts. On the issue's own route the picture is there at all seven capture times and the saved model is unchanged.

- **R1-1 (Medium), the native check's new step took a screenshot for every row.** It takes one now. The whole check runs in 7 s instead of 18 s at 1280×720, and master still fails it.
- **R1-2 (Low), Geometry's picture had the same fault.** The evidence says so now.
- **R1-3 (Low), the 397 ms black window before #402 didn't repeat.** The evidence gives both runs, and the PR body leaves it out.
- **R1-4 (suggestion), what the new step can't see.** A comment says that blank means the empty dock. Movement is now compared with a picture from before the press.

The [evidence](evidence/2026-12-30-preview-blank/README.md) includes R1's Geometry script. Not checked: a real graphics card, X11, Windows and macOS.
