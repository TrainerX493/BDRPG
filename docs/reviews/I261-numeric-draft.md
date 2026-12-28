# Numeric drafts for elevation and wall height

[PR #381](https://github.com/TrainerX493/BDRPG/pull/381) resolves [#261](https://github.com/TrainerX493/BDRPG/issues/261). The [owner assigned Codex](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134251067) to manage the PR and arrange independent execution.

| Round | Commit | Verdict | Reports |
|---|---|---|---|
| R1 | `29970530` | CHANGES REQUIRED | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134117395) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134117912) · [3](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134196323) |
| R1b | `6094ba7b` | CHANGES REQUIRED | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134261326) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134267164) · [3](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134276917) |
| R1c | `a734fc8b` | CHANGES REQUIRED | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134441769) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134442320) · [3](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134425201) |
| R1d | `1d7fc0ed` | CHANGES REQUIRED | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134635522) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134646555) · [3](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134650875) |
| R1e | `ba9bf274` | CHANGES REQUIRED | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134968143) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134977240) · [3](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8134979494) |
| R1f | `02fbd167` | PASS (source only) | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135064853) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135068952) · [3](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135117177) |
| R1g | `532417b9` | CHANGES REQUIRED (execution) | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135126848) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135272317) |
| R1h | `bef762c9` | CHANGES REQUIRED (execution) | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135455762) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135458609) · [3](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135598032) · [4](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135506161) |
| R1i | `01138432` | CHANGES REQUIRED | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135927365) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135933177) · [3](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8135936228) |
| R1j | `0d317585` | CHANGES REQUIRED | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8136059677) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8136062567) |
| R1k | `8fd1da02` | PASS (source), NaN failure in execution | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8136105750) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8136174618) |
| R1l | `1e0ce841` | PASS (source and targeted tests) | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8136234152) · [2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8136488059) |
| R1m | `560e9b1a` | CHANGES REQUIRED (interrupted) | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8140046018) |
| R1n | `d0fe4103` | CHANGES REQUIRED | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8140169314) |
| R1o | `2e36d43e` | PASS | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8140335109) |
| R1p | `e7637236` | CHANGES REQUIRED (source only) | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8147154259) |
| R1q | `efa63191` | PASS | [1](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8157300641) |

The shared editor preserves caret placement, undo history and completed edits across Tab, Enter and composition changes. The Bevy adapter keeps pointer, keyboard and input-method events in order. When it cannot verify the order, a release cannot dismiss the prompt. Position checks accept matching non-finite cursor sentinels.

R1m exposed a provisional digit that survived a caret move. R1n found that the first arrow after opening could move focus out of the field. The fixes retain the provisional selection and keep arrow navigation in the focused editor. R1o reinspected both fixes against master `b8399256`.

R1p found that an arrow after Tab could redirect focus immediately after opening either field. The shared editor now restores the accepted Tab direction. A retained release also toggled Grid on a rejected input update. The editor closes open popups before processing that release. R1q reinspected both fixes. No corrections await reinspection.

The [owner deferred R1i M2](https://github.com/TrainerX493/BDRPG/pull/381#issuecomment-8136231245) to [#382](https://github.com/TrainerX493/BDRPG/issues/382). When a batch includes editable input before a click and more input for a different field afterward, the editor can drop the later input to avoid sending it to the wrong field.

[Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52338226084/job/161874471783) passed the full suite and three Chromium tests. [Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/52338216159/job/161874439615) passed 604 default tests and 610 with `remote` on `efa63191`, which shares its tree with the Verify merge trial `b9da7ec0`. The release editor passed 604 tests, 12 input cases, the portal checks and both native runs. All 59 new or extended tests failed under their respective controls. Input-method events were synthetic. No Bend claims changed.

[Verification and controls](evidence/2026-12-27-numeric-draft/README.md) cover product commit `efa63191`. The subsequent commit adds only review records and evidence. The corrected checkpoint is `checkpoint/i261-numeric-draft-r1q`.
