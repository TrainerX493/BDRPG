# #161: exact ordered Wall Height history

**Review checkpoint.** The independent normal BendTT verdict passed on the
[exact 26-pin package](../../verification/ordinary-history-161/PROOF-SOURCES.sha256):
Bend 2.0.40 plus the pinned BendTT kernel, 21 reachable Bend files plus Base,
exit 0 with `ALL PROOFS CHECK` and empty stderr. The direct emitted-artifact
check also passed; a one-term invalid-proof control was rejected at the named
law. Replay from the repository package remains pending. No signature or
broader issue closure is claimed.

| Exact artifact | SHA-256 |
|---|---|
| Original owner-reviewed pre-proof ZIP | `8975c49efdda80e24abf5653c19d356f6a44e441ba5ac8b31ddde4ea58156d17` |
| Archived unsigned manifest | `ea6968c27bd8e3cb991144e0dfd48b26f78b01d00d3fb29e3fd7927402213787` |
| Approved Type | `e96e728e4e80b26936213f6795be184867f0a66b758ed8769e1883db4b9526ee` |
| Proof-source manifest | `84a7395b85323f65ac9b0e7bc79c93a1556d0255ef044a325f2d8401e3a87795` |
| Normal verdict entry | `e6657b97f305fb189939807b4be01b284a7bc5863b903bf0b07c7ca5665e9505` |
| Independent normal verdict receipt manifest | `75c3ff5d0d3140a8d7a2be380542634c18031a96b1273d8616ace9285e3ecca6` |
| Unchanged emitted BendTT artifact | `299e6344072c6e5a1e8487b9e054a59ddf5631f1a351d43445e6bea681003821` |
| One-term invalid BendTT artifact | `277dbc6103c8d23cd793e3b9ec2bdb702bd72336a9aff5b6c391ec675fb0b927` |
| Direct verdict and invalid-proof receipt manifest | `f6810820a94527f058068a13398635b7df2acdb3bb1c33a47763cd262ac654fc` |

Owner approval covered proof work on the eight exact archived Bend inputs and
their manifest, not a signature for this proof package. The archived notes
describe the earlier pre-proof status. The [proof entry](../../verification/ordinary-history-161/verdict_entry.bend)
asks for exactly the approved Type from its original independent admission
premise. No runtime or expected outcome is used to filter admitted commands.

## Formal and sampled evidence

The proof relates a single oldest-first tape and cursor to independent
next-first past and future lists, then inducts over the input sequence. Both
models produce the same complete initial state and ordered request, actual
invocation, typed result and before/after readback, with all inactive maps,
retained frame IDs, displayed revisions and history flags. A valid change
branches only the target, retaining at most 50 Undo entries. Available
Undo/Redo moves intact frames; invalid, valid unchanged, and exhausted edits
are distinct and leave state unchanged. The models store and compare IDs and
revisions separately; both use the same fresh ordinal, so exchanging
numerically equal tokens is not distinguished.

The separate [R2 observations](../../verification/ordinary-history-161/approved/EVIDENCE.md)
are one 19-row ordinary in-memory Session fixture captured twice. They match
the independent Bend **public** projection. Changing only recorded row 13
from equal-door refusal to unchanged fails its raw-result check; omitting
the final row fails as incomplete. Neither control changes the editor. R2
does not observe private frame histories, inactive revision labels or actual
native authorization. Its private runner is not part of this package.

This is a pure current-active, already-bound component. It excludes Inspect,
document or grant identity and authority, native input, persistence, unrelated
authored state and Rust private-history refinement. The richer transaction
scope of [#161](https://github.com/TrainerX493/BDRPG/issues/161) remains open.

## Direct kernel and control

Pinned BendTT accepted the unchanged 428,266-byte emitted artifact (exit 0,
`ALL PROOFS CHECK`, empty stderr). A separate copy changed only the final proof
term to reflexivity. The kernel rejected it at
`ordinary__no__inspect__component` with “expected an equation”; it did not fail
at parse, setup or timeout. Reversing that change restored the exact original
bytes. This is a proof-integrity control, not a model counterexample or a Rust
test.

The archived [model falsifiers](../../verification/ordinary-history-161/approved/EVIDENCE.md)
remain proposals. In particular, same-height frames with different restored
IDs or revisions and a 49-past-plus-one-future branch are separate from the
invalid-final-proof check.
