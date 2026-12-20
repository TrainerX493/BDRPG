# #162 proof review and evidence

[Issue #162](https://github.com/TrainerX493/BDRPG/issues/162) · [Proof sources and replay](../../verification/coplanar-162/README.md)

## What the model proofs establish

**162.S, flat-floor support.** For two admitted, authored square floors sharing a cardinal edge at the same elevation, the finite checker accepts exactly when the whole square footprint stays on the authored plane and inside the closed union of the two floors. This holds at every rational position along every route leg. The law also verifies the authored coordinate projections, exact rational arithmetic, and structural frame and tile identity.

**162.C, canonical route.** The directed-axis scan accepts exactly when the ordered vertices admit nondecreasing exact affine parameters from 0 to 1 along the straight segment between the authored centres. Every canonical route passes the support checker, but support alone does not make a route canonical.

**Named witnesses.** Both centre calculations match independent literal start and end centres. Exact edge touch passes. The overhang is rejected even though its centre is on the last floor: a footprint tip is outside both floors. The late hover is also rejected. Its separate semantic counterexample is halfway through the second leg, at y = −7405 instead of the authored plane y = −7530 in the model's scaled units. The finite checker does not sample that midpoint. The canonical straight route passes; the off-axis detour and collinear backtrack are supported but not canonical. Changes to the world, snapshot, map, origin or destination, and swapped tile addresses, are all rejected.

**Separate production observations.** [#171](https://github.com/TrainerX493/BDRPG/pull/171) checks flat standing beside one authored wall: a narrow body clears it, and a wider one reports that wall. [#180](https://github.com/TrainerX493/BDRPG/pull/180) observes the indexed slab-to-contact handoff and the link, ordered endpoints and feet supplied to the actual sweep in one fixed two-floor fixture. These finite Rust results do not establish general Rust-to-model correspondence. The Bend proofs do not cover the real-valued continuum, the external codec, native input or display, arbitrary geometry, production collision or movement permissions. This proof package references #162 without closing it.

## Exact evidence at the proof checkpoint

The owner approved the exact R7 statements and pinned dependencies for proof work. Both original full proof closures independently returned `ALL PROOFS CHECK`, exit 0, with Bend 2.0.40 and Lean 4.34.0: about 141 seconds for S and 144.829 seconds for C. Earlier bounded attempts timed out without a verdict; the subsequent runs passed on the unchanged respective candidates. These are receipts for the original full proof sources, not an independent integration review of the assembled repository tree. The proofs were unsigned and unmerged at this checkpoint. Any exact-hash signature or merge is recorded separately.

| Input under `verification/coplanar-162/` | SHA-256 |
| --- | --- |
| `APPROVAL-MANIFEST.sha256` | `b8fff4896fb69b7e191bd6da0a1e589996d01b3d7fc693106f2488395c2a521f` |
| `statements/coplanar_support_law.bend` | `47b56ff249006156ae47fccb45ff962328c91ca40c6b522c33863f07f713ff02` |
| `statements/coplanar_canonical_law.bend` | `048ea88d8e6116864a31443d8e1c40d7f21143e7dda253aa2f02ecc29ea3f2e9` |
| `proof_support_exact_s.bend`, `exact_support162s()` | `47ee97cf2c4135f26f0eff24f2d63e641c63fd9745c8613217365a423d833c83` |
| `SUPPORT-162S-CANDIDATE.sha256` (71 sources) | `2ed5d0402cc0af750d2b111acb382e46d5fbbca4a916337a9c892856673278fe` |
| `proof_canonical_162c.bend`, `canonical_162c()` | `08e20d8c13ef19f1fb4de4dd64df2387dcc5cf3ee3a059210d9030d84d3b2ecd` |
| `PROOF-CLOSURE.sha256` (74 sources) | `68dfd4f33f1f9cab620236b77271665ff014add20517705157a70658cb17a36e` |
| `PROOF-UNION.sha256` (98 sources) | `9e44db5c474a58a42f878fd1577f58261093364215cea82e50c9656540cf62d8` |
| `TOOLCHAIN.sha256` | `aa034ccb2345c2827df76fdedddc8281f9aadd34f9635865b64055e37395e576` |

The repository's default source gate verifies the package's bytes and inventory; it does not run the proof kernel. Use the [opt-in replay](../../verification/coplanar-162/README.md#optional-kernel-replay) for the exact BendTT verdicts. Run serially and allow for the measured times; a wall-time limit is not a verdict.

**Semantic controls.** The earlier canonical backtrack control was rejected by the Bend front end: its proof establishes `False{}` where the test demanded `True{}`. It is not a kernel negative-control receipt for this assembled tree. The corresponding support control is proposed, not yet run: demand `True{}` for `S.on_plane(W.pair(), S.affine(W.late_leg(), W.half_parameter()))` in a separate disposable proof and provide `actual_midpoint_is_off_plane()`, whose exact conclusion is `False{}`. Require rejection for the intended obligation, not a timeout, import error or malformed input. Neither control belongs in the verified source closures.

## Package review and direct kernel evidence

| Review | Exact draft head and base | Verdict |
| --- | --- | --- |
| [R1](https://github.com/TrainerX493/BDRPG/pull/182#issuecomment-7821330049) | `f43ed17037517f02dca9a61db21a272d8972c9ef` on `1a19fbadcf17e660449b0293b8ae51971ce22de3` | Source and package passed with two Low follow-ups: record frozen formatting and list the new offline gate in the workflow. Integration review was incomplete at R1, pending packaged 162.C direct replay and its control. |

On the R1 revision, [push Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50158919549) and [PR Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50159127475) passed, including the offline inventory gate and three Chromium checks. They did not run a Bend kernel verdict.

**Frozen formatting (R1-01).** The unfiltered `git diff --check` reports 16 trailing-space or blank-at-EOF findings across 13 frozen proof-only files. They are inherited from the kernel-checked sources, not from the 11 approved statements, and the changed docs and tooling are clean. This is not a clean full-diff check. The proof bytes are unchanged; formatting changes would require new pins and independent replay. **Workflow (R1-02).** [Full verification suite](../development/WORKFLOW.md#full-verification-suite) now lists the coplanar offline source gate.

The direct kernel check uses each packaged root's pinned translation. The proof-value control replaces only its final theorem's proof with reflexivity, leaving the translated type and every other definition intact. It tests kernel rejection of an invalid proof, not a change to model behavior.

| Packaged root | Exact emitted SHA-256 | Direct kernel | Proof-value control SHA-256 and rejection |
| --- | --- | --- | --- |
| 162.S, `exact__support162s` | `9b166e412c8bdd89911c96f1f1391af0b4f31c0827b008912a6b5b6bef94fc44` | Exit 0, `ALL PROOFS CHECK` | `fbeb70cf298d918dd0b6d9142f666d2f9890f6dac1141df06e4269b3b63f6e64`; exit 1 at `exact__support162s`. |
| 162.C, `canonical__162c` | `e24c3744fbfe29afd7d8703a4578d4283ee205e5b24b75b137091f97a765161f` | Exit 0, `ALL PROOFS CHECK` | `c41ba9f67002b7cd81f7bfb7166610f05ee1c8649a7cf95076c31e81f2783c59`; exit 1 at `canonical__162c`. |

The outstanding 162.C direct replay and its control were verified after R1. Both emitted roots include the full named obligations. The same pinned kernel (SHA-256 `b8833793dd6a2fa9c9a580c8de4423fcccea8e4ada4ac38a3702ff6c90bb9ba6`) rejected reflexivity at each named theorem: it expected an equation but found the theorem's tuple type. The unchanged originals passed with empty stderr and without hitting time or memory limits. Source, tool and original translation digests were unchanged. These controls show checker sensitivity to an invalid proof term; they are not counterexamples to either statement or evidence about Rust.
