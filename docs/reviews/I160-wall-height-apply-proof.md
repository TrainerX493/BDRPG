# Wall Height Apply confirmation proof (#160)

**Independent R1: PASS for the exact B3 pure-model proof.** This is not an integration review, proof signature, or issue closure.

## Statement and sources

The [proof entry](../../verification/wall-height-160/PROOF.bend) inhabits the approved B3 type: conformance for every structural one-confirmation episode, paired with explicit eligible changed and no-change input witnesses. It relates Boolean dispatch to independent structural authorization and prerequisite propositions. The contract fixes the bound offer, ordered changes and feedback, fresh revision relative to the supplied ledger, capped Undo prefix, Redo clearing, Unsaved status, and unchanged unrelated projection. An edit followed by a restoration cannot pass a no-edit branch.

| Exact identity | SHA-256 |
| --- | --- |
| Approved B3 dependency manifest | `ebef929cba2a66ec6ddc694aee6c8c02a5a955ab19216167f61368dd67049a76` |
| Approved B3 declaration | `d0e6d760b7bafdca6d03eb9cfc5dbc472e3c1c32f8a1685ea719abeabb9c0fa1` |
| Approved B3 contract | `d7c7adaa833b7b81ebf1b068f95b55d14cfef3b8230192c34578506a854610a2` |
| Complete local proof source list | `27a14247df76760d368c8c1e40aaf5b12e0aa2b32bb0428dd344e2ebaf6478d1` |
| Proof entry | `eac5089196a766942e1ba9c494ac8410254b7014e077a315839780762e06078e` |

## Checked proof and control

The author and independent reviewer verified the pinned Bend 2.0.40 and Lean 4.34.0 toolchain and full Base before replay. The independent check reviewed the eight local source files and the literal emitted root type. It found no unresolved blocking issue in the pure proof.

| Operation | Actual result |
| --- | --- |
| Author pinned Bend verdict | Exit 0, `ALL PROOFS CHECK` on the exact proof |
| Independent pinned Bend verdict | Exit 0, `ALL PROOFS CHECK` |
| Independent direct BendTT on emitted stock | Exit 0, `ALL PROOFS CHECK` |
| Independent direct BendTT on a separate invalid final proof body | Exit 1 at the intended theorem: reflexivity expected an equation, but the theorem requires the exact pair type |

The control changed only the final proof body. The declaration and dependencies were unchanged. Restoring that body restores byte-identical stock. This is a pure proof control, not a mutation of the model or editor.

The retained author verdict receipt is `067973a80a69d4d7b0f5e55b9a39a3ba964baef2d456335c346f1d8b56502fa1`. The retained independent review text is `c888681223caad9dd1d382615624575bcbb4d8267fc67f1996cfd4f6b43c8ee3`, with receipt manifest `9b519169bf6a3c9b368fc3fa1627c8ed540c21e9c75982f2eaad0d761174d13f`. The independent emitted stock, invalid body copy and kernel binary are pinned respectively by `87a50e731a491bceba52b0b96958233aa4d145ce03e70be1c197c2b50c5e17d2`, `236fc0e6e78e1905bbd8f2c5b313cd28901dc3e9b3fae4104d06790045cb2675` and `b8833793dd6a2fa9c9a580c8de4423fcccea8e4ada4ac38a3702ff6c90bb9ba6`. These describe the independently checked evidence; the offline inventory gate does not depend on those derived artifacts.

## Limit

This is a mathematical result for the approved symbolic episode at a supplied logical settlement. It does not prove native event delivery, Rust or observer correspondence, actual history reachability, persistence, or an alternate runtime branch. The earlier single positive runtime observation is separate evidence, not a consequence of this theorem. #160 remains open.
