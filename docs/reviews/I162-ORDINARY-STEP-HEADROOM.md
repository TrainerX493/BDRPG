# #162 / #286 ordinary Step headroom: review and evidence

The exact source received fresh independent review. Author and independent executions each passed stock frontend, full Bend verdict, stock emission and direct BendTT. Both emitted books were byte-identical: 65 definitions, 16,977 bytes, SHA-256 `6f6840f28846b7f315d47af14cd2b918ba39d816f48cb784d548c216907ef385`. They contain the two standalone roots `prove__step__touch__geometry` and `prove__step__overlap__geometry`, with the exact proposition Types and proof bodies.

The [fixture and derivation](../../verification/ordinary-step-headroom-162/README.md) use the same authored dimensions and derived three-leg routes in both cases. At roof underside 6 the two endpoint occupancy and two sweep answers are Clear. At underside 5 both endpoints still clear; ascent blocks on leg 1 at distance 2, descent on leg 0 at distance 1. Both report first input rank 0 and roof tag 7.

The one separate fixture control changed only the roof underside in the touch claim from 6 to 5, retaining the literal all-Clear answer and unchanged proof bodies. Both frontends rejected `prove_step_touch_geometry` at the intended equality: the two endpoint slots remained Clear, while the sweep slots were `Blocked{1,2,0,7}` and `Blocked{0,1,0,7}`. Both raw diagnostics have SHA-256 `b0a14754fc0e0c8ef60c936d02c7c0b5e2fb326f6a20613d60fa503f8696fdd5`. This is an input mutation, not a bad-proof-body or implementation mutation. The control is not shipped.

| Receipt | Terminal manifest SHA-256 |
| --- | --- |
| Author successful stock and intended fixture rejection | `7d5c15258fc44881379cdad50a28e15bf18872e8036a64fb493feb5548734a4c` |
| Independent successful stock and intended fixture rejection | `3ca086cc050da7a78a5a710a627d9f88812cb26d6c8c3c4d36f7f15b25bf7392` |

The earlier author setup mounted the wrong source directory and stopped before invoking any checker. It is not a proof result. The corrected run used unchanged proof inputs.

This is unsigned fixed integer-model evidence only. It does not establish floor support, state commitment, production Rust/editor correspondence, or general physical clearance. #162 and #286 remain open.
