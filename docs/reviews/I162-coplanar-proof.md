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

**Negative controls.** The earlier canonical backtrack control was rejected by the Bend front end: its proof establishes `False{}` where the test demanded `True{}`. It is not a kernel negative-control receipt for this assembled tree. The corresponding support control is proposed, not yet run: demand `True{}` for `S.on_plane(W.pair(), S.affine(W.late_leg(), W.half_parameter()))` in a separate disposable proof and provide `actual_midpoint_is_off_plane()`, whose exact conclusion is `False{}`. Require rejection for the intended obligation, not a timeout, import error or malformed input. Neither control belongs in the verified source closures.
