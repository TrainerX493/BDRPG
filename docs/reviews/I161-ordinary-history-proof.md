# #161: exact ordered Wall Height history

**Review checkpoint.** The independent normal and packaged replays accepted
the [exact 26-pin proof](../../verification/ordinary-history-161/PROOF-SOURCES.sha256):
Bend 2.0.40 and pinned BendTT, 21 reachable Bend files plus Base, exit 0 with
`ALL PROOFS CHECK` and empty stderr. The direct artifact also passed; a
one-term invalid proof was rejected at the named law. No signature or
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
| Packaged replay receipt manifest | `b2fa5be2e11b61309822e277de948dbb522b4576770bb4ef2c745ae30a8b8495` |
| Static package controls receipt manifest | `5eb4cce7103f0578a174d956341d92312cfad51753022df003a48ecb90018930` |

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

## Packaged replay and hosted verification

The packaged run on `24307a59dc2343b4bfa2a9faf02d181c447aea15` used the
pinned frontend and kernel. The kernel received exactly the stock emission
listed above. Peak memory was 157,204,480 bytes; memory events were unchanged.
The offline source gate accepted the unmodified package and rejected
manifest or approved-file drift, missing or extra entries, and a same-byte
source symlink. This gate does not run the proof.

The [exact-head Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50165133052)
and [PR Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50165144589)
ran the expected source pins and three browser checks. The PR preview
`77ab60eafc4365512af1f95b30f8ed304468f987` had the exact expected tree and
parents. These runs apply to the published proof commit, not this docs
follow-up.

## Six-row pure model witness

An independently written literal follows an admitted map from 3000 mm to
3375 mm and back to 3000 mm, then Undoes twice and Redoes twice. Both model
boundaries matched all six rows. After the final Redo, the restored frame has
ID 2, displayed revision 2 and height 3000 mm. A separate emitted artifact
changed only the expected final ID from 2 to 0. The kernel rejected the tape
equality `six__row__candidate__exact` (exit 1), with the revision and height
unchanged. The model and proof term were unchanged; this differs from the
invalid-final-proof check above.

| Model witness artifact | SHA-256 |
|---|---|
| Staged source manifest | `9a24a4199dfe06e18573556e13ae95bd056ee411b6e839c944d2684fe34c7903` |
| Stock emitted artifact | `c32c369a6500985dff36e5c8fb3416776cc2fc79f7e66ab8dcdb54af85beb328` |
| One-ID wrong emitted artifact | `72ebc9505361337c82e90707d1e3a3f4e4a5d585659e57f8c9a9848d3a4c9277` |
| Independent witness receipt manifest | `27fa644c47ff6f5fab74aa9cafc707c7389ed92c3b20be36629c660b8251354e` |

This is one pure model case, not Rust, private editor history or native
evidence. It does not add a separate 49-past-plus-one-future model replay.

## R1 disposition

[Independent R1](https://github.com/TrainerX493/BDRPG/pull/183#issuecomment-7822198453)
returned PASS WITH FOLLOW-UPS. This note records the exact packaged result
(R1-L1), and [workflow step 2](../development/WORKFLOW.md#full-verification-suite)
now names the ordinary history source-only gate (R1-L2). The inherited blank
line flagged by `git diff --check` at `proof_shape.bend:185` stays unchanged
because it is part of the exact pinned proof bytes. This docs follow-up
awaits independent reinspection and the applicable hosted gates.
