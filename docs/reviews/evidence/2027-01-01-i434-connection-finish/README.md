# #434: per-connection Step/Ramp and the saved mark

This records the unchanged-master proof replay and the appended SM1 correspondence histories. It is not a proof of Rust behavior or of a particular ramp's geometry.

## Before changing the histories

Clean master [785a6ef5c80fbb64cf0def7555966b02a1cdbbd0](https://github.com/TrainerX493/BDRPG/commit/785a6ef5c80fbb64cf0def7555966b02a1cdbbd0), tree `08e757045cefac37b729f24f6f6a9006b036a629`, on Linux x86_64. All 18 package source digests, exact file set, the signed roots and the old manifest pin matched. Official Bend 2.0.41 executable, adjacent Base and BendTT source, direct Lean 4.34.0 and the freshly built BendTT binary matched the [toolchain lock](../../../../verification/toolchains/bend-2.0.41/evidence.json). The source closure was copied to a disposable offline directory with fresh HOME, library, cache and temp; one scope, 6 GiB memory, no swap, telemetry off. No source changed.

| Actual command in the staged package | Exit | Result |
| --- | ---: | --- |
| `timeout 300s BEND proof.bend --verdict` | 0 | ALL PROOFS CHECK (26.46 s) |
| `timeout 300s BEND examples.bend --verdict` | 0 | ALL PROOFS CHECK (0.32 s) |
| `timeout 300s python3 -IB replay.py BEND KERNEL` | 0 | Both actual direct kernel checks pass and all five documented wrong proofs reject with the named law or supporting result (0.81 s) |

Emitted book digests and definition counts matched exactly:

- proof, 184: `8b37b6346d2d8e0bd610f2133a62354f1ed44dda9643fc7267dce7177501c100`
- examples, 238: `f80ba08d3603adec567206261cf04b94ee4831c6a962a6525f0624105d70f839`
- direct replay stdout SHA-256: `fe95269917d4f9f321618fae86375342e9843fc02782c4e1efd230e8c338cb90`

A pre-launch timing wrapper first stopped (exit 127, optional `/usr/bin/time` unavailable); no Bend command had started. The same documented replay was then run with elapsed timestamps instead. The capped scope finished exit 0, and the staged and checkout source hashes remained unchanged. This was not a rerun of the 36 wrong-model or 48 weakened-definition campaigns.

## New questions with the existing model

Reconciled product and added Rust generator, clean private commit `ae40393fa899e2dee4b46948e3299cff1830fc37`, tree `e3360902e558b410de98f3473446b98b8c527fbf`. Rust 1.100.1, offline locked Cargo, four jobs, one capped serial slot, new normal private Cargo target and exact package staged; no Bend source changed.

- `cargo test --locked --offline -p editor-model --test saved_mark -- --ignored --nocapture` generated the questions (exit 0). SHA-256 `572d55d1c25159556c0abf316dab2ae09187b84ada28689f5a8391f65413dda1`.
- Split at 20 lines; the pinned Bend ran the existing `answers.bend` on all five parts, offline under the same cap, each exit 0. Answers SHA-256 `6e4c5f88b4e7885e5841ea9f89f5fd6b842103c40860d7199698f508a61979ac`.
- Every output question equals its generated question, with the correct number of state answers. The 80 original question+answer lines are byte-for-byte identical.
- `SAVED_MARK_ANSWERS=ANSWERS cargo test --locked --offline -p editor-model --test saved_mark -- --nocapture` (the documented regeneration comparison): both active tests pass, one ignored generation test. 1.68 s test runtime. The public mutator inventory and all 87 required coverage gates pass.
- `cargo test --locked --offline -p editor-model --test inspector_finish -- --nocapture`: all five targeted integration tests pass.

| | #167 | #434 |
| --- | ---: | ---: |
| Histories | 80 | 88 |
| States | 6,280 | 6,480 |
| Without unsaved mark | 1,423 | 1,530 |
| Successful saves | 466 | 496 |
| Failed saves | 159 | 167 |
| Required coverage categories | 73 | 87 |

The eight new histories contain 44 actual accepted edits (Step east 14, west 9; Ramp east 9, west 12); 48 repeated same-finish and 16 stale no-ops; eight Undo transitions clear the mark, eight Redo transitions bring it, eight failed saves keep it, and all four pairs of sessions reopen the exact nonempty previously saved finish unmarked. The independent record comparison rejects any unintended change or new number. The model's existing Change/Refused inputs are sufficient: it receives content and allocator usage from Rust, then checks the mark, file, folder and entire project. The law words, definitions, proofs and all other Bend files are unchanged.

The historical 47-fault campaign is not claimed rerun: [its receipt](../2026-12-30-i163-saved-mark-law/README.md) is pinned to the pre-#434 implementation and original 80 histories. Current intended-failure control and native evidence remain separate gates in the PR's review record.

## Current full product verification

Exact product head `31274923aa3fd4f884909a9491ac0a1602512e87`, actual merge trial `d1b0b5c3deb951b79a618c1bc0ad03c0a2013910` with current master parent `785a6ef5c80fbb64cf0def7555966b02a1cdbbd0`. The trial tree equals the product head. Actual pinned standalone model and desktop default/remote types, normal candidate release, writer desktop validation, and separate current-master normal release all passed under the normal serial resource guard. [Actual receipt](https://github.com/TrainerX493/BDRPG/pull/435#issuecomment-8269690767). Both exact hosted events completed every applicable job: [PR Verify](https://github.com/TrainerX493/BDRPG/actions/runs/53063438645), [PR Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/53063438589), [push Verify](https://github.com/TrainerX493/BDRPG/actions/runs/53063434099), [push Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/53063434093). Actual checkout/command logs reviewed. Root debug/release suites each 462 passed (+14 expected ignored), desktop 738 default / 744 remote / 738 release, including the new Inspector and SM1 regressions; Chromium 3 per Verify. Desktop writer 738 release tests plus 12 input cases, isolated portal and two existing intended failing probes.

[Compiled controls](controls/README.md): 11 isolated specimens, 14 freshly compiled test artifacts and 15 exact intended behavioral failures; corresponding clean tests pass, all receipts independently verified. One receipt stop requalified from the exact original dirty assertion mapping with no F re-execution.

[Native evidence, actual PNGs, saved models, traces and result receipts](https://github.com/TrainerX493/BDRPG/tree/42f7f3c3aa20484b1d9a1a58bfb0f84d39f5096a/pr-435) (manifest SHA `8b37a853846812e7f60411f20d7296746d6bc47fdf497935c0db6fcb04226485`). Both sizes and both scales demonstrate ordinary exact per-connection editing. Three terminal matched pairs passed; fourth ordinary candidate verified through its saved Step and a distinct fresh-session blocked-wall witness passed. Original combined click/Enter Map List discrepancy/failed terminal explicitly retained, focused old/current Enter diagnostic actual byte-identical and context Open native witness pass. No claim of original cause or four terminal passes. Actual stock `passed` at `5-preview` with no reason and zero blank /38 samples each Up and Right ran last, on exact separately generated current v3 Abbey. [Independent final review and limitation](https://github.com/TrainerX493/BDRPG/pull/435#issuecomment-8271236948).
