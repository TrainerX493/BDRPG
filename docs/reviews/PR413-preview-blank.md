# Preview keeps its picture while the view moves

[PR #413](https://github.com/TrainerX493/BDRPG/pull/413), for [#408](https://github.com/TrainerX493/BDRPG/issues/408).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/413#issuecomment-8222704348) | `03926ed6` | PASS WITH FOLLOW-UPS, one Medium, two Low and one suggestion |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/413#issuecomment-8222830724) | `9df5ea8f`, the fixes only | PASS WITH FOLLOW-UPS, one Medium and one Low |
| [R2, Codex, source only](https://github.com/TrainerX493/BDRPG/pull/413#issuecomment-8223081074) | `2ec32ee0` | PASS WITH FOLLOW-UPS, one Low |

R1 confirmed the cause in the sources, brought the fault back by reversing the rule, and measured the same blank counts. On the issue's own route the picture is there at all seven capture times and the saved model is unchanged.

- **R1-1 (Medium), the native check's new step took a screenshot for every row.** It takes one now. The whole check runs in 7 s instead of 18 s at 1280×720, and master still fails it.
- **R1-2 (Low), Geometry's picture had the same fault.** The evidence says so now.
- **R1-3 (Low), the 397 ms black window before #402 didn't repeat.** The evidence gives both runs, and the PR body leaves it out.
- **R1-4 (suggestion), what the new step can't see.** A comment says that blank means the empty dock. Movement is now compared with the window from before the press.
- **R1b-1 (Medium), a Preview picture that never changes passed after the R1-4 fix.** The text under the picture changes on every move, and the check compared the whole window. It compares the picture now, with the line that R1b tested: a build with a frozen picture fails, this PR passes and master fails, at three sizes.
- **R1b-2 (Low), the PR body linked the evidence before its corrections.** It links the current one.
- **R2-1 (Low), a start isn't always playable.** The native check's help, its message and the evidence policy now say that the standard check needs a start you can play from, and to use `--steps` for custom surfaces or a blocked start. It still doesn't skip a picture that is missing.

The [evidence](evidence/2026-12-30-preview-blank/README.md) includes R1's Geometry script. Not checked: a real graphics card, X11, Windows and macOS.
