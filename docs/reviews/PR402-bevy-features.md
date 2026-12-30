# Only the Bevy parts the editor runs

[PR #402](https://github.com/TrainerX493/BDRPG/pull/402), for [#391](https://github.com/TrainerX493/BDRPG/issues/391).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/402#issuecomment-8206430113) | `fa6ed3d3` | PASS WITH FOLLOW-UPS, one Low and one suggestion |
| [R2, Codex, source only](https://github.com/TrainerX493/BDRPG/pull/402#issuecomment-8208735901) | `be9c9dd1` | PASS WITH FOLLOW-UPS, one Low |

- **R1-1 (Low), master has moved.** Master `2b1ebd3a` is merged at `c542427b`. On its release build `tools/verify-desktop.sh` passes with 674 tests, and `tools/native-check.py` passes paint, save, pan and zoom.
- **R1-2 (suggestion), CI installs packages that nothing uses any more.** True of `libudev-dev`, which `desktop.yml` no longer installs. Not of `libasound2-dev`: the `remote` build links it through `bevy_audio`, as [a run without it](https://github.com/TrainerX493/BDRPG/actions/runs/52656883282) showed, so it stays.
- **R2-1 (Low), the picture comparison could pass although a capture failed on both builds.** `pictures.py` now fails on any failed run or missing file, and the README says which sidecar fields it leaves out. Run again on current master and its merge, all 315 pictures match.

The [evidence](evidence/2026-12-30-bevy-features/README.md) includes R1's own [probes](evidence/2026-12-30-bevy-features/r1/): real input-method text, X11 input, idle CPU and memory, and captures with other settings. A real GPU and Windows or macOS builds were not checked.
