# Mixed two-map history proof (#161)

**Independent proof review: PASS** for the exact M4 D2 pure model. This is not a review of the editor, a proof signature or issue closure.

## What the proof establishes

The [proof entry](../../verification/mixed-history-161/verdict_entry.bend) inhabits the approved `MixedTypedTwoMapHistory` type. It compares the initial observation and every successive command row for two fixed map seeds, either initially open map and every admitted tape of up to 24 synchronous typed requests. Each row includes the selected map, typed result and both maps' ordered retained frames and Undo/Redo flags. Frame and revision identities are symbolic and map-qualified.

The admission predicate checks the input tape and its intended-map annotations, not the subject's replies. The subject strips intent from each typed edit and uses its own active map after the preceding result. The reference selects an independent timeline and cursor using the annotated intent. The shared-ID seed admits a successful local `#18` on either map, so picking a map by numeric tile ID alone would not satisfy the claim. A changed edit replaces only its map's future. Equal edits, refusals and exhausted history operations preserve the histories. The proof compares the full rows, not only the final visible state.

| Identity | Raw SHA-256 |
| --- | --- |
| [Approved D2 packet](../../verification/mixed-history-161/approval/PACKET.sha256) | `7f68cf767dfc198a4eb92e1f84a217bd278e8475f5e1cd39f071de90039326a4` |
| [Five approved sources](../../verification/mixed-history-161/approval/SOURCE.sha256) | `c85e8ccb8d7d5ce12981ee288f48a58d5203d91a3e614997883cc1b981973b89` |
| [Literal declaration](../../verification/mixed-history-161/source/declaration.bend) | `75b6d96d280e8d4d013a393644710cd54667ae9887d01673194c45a3fd071c67` |
| [All 16 checked local sources](../../verification/mixed-history-161/PROOF-SOURCES.sha256) | `06d514f736c3177db5217320520c620bf50b1fb7dfed9244ab4ff36841f99582` |
| [Proof entry](../../verification/mixed-history-161/verdict_entry.bend) | `dbec82cad309bf3734175945110c3cd44c3bac7d0bd3c27ca3f6ffd222d355d8` |

## Verified outcomes

The author and an independent reviewer checked the exact proof with Bend 2.0.40, pinned Base and BendTT, and the pinned Lean 4.34.0 installation. The reviewer also verified the complete Lean installation inventory and the Base dependency pins, built a fresh kernel, and made a separate stock emission.

| Check | Result |
| --- | --- |
| Author and independent normal `--verdict` on unchanged proof | Exit 0, `ALL PROOFS CHECK` |
| Independent direct BendTT on emitted stock | Exit 0, `ALL PROOFS CHECK` |
| Independent direct BendTT after replacing only the final root application with reflexivity | Exit 1, `SOME PROOFS FAIL` at `mixed__typed__two__map__history` |

The last check kept all four binders, the declaration and its dependencies unchanged. The diagnostic identified the intended equality, not a syntax or dependency error. Restoring the proof body restored the exact stock artifact. This was a proof-checker control, not a mutation of either model or of the editor.

The emitted stock was `c47f48cba9e3bfb4670355cfa619ac08b74f5aea3ca4ec7e88c49a82ca2cb385`; the fresh kernel was `b8833793dd6a2fa9c9a580c8de4423fcccea8e4ada4ac38a3702ff6c90bb9ba6`. The independent report has SHA-256 `30f204331f3feb5d66b17b96d2d45eccccb17eaac981c6d78b3a75f502e563a6`. Verify checks the published source package without running either checker.

## Limit

This result relates two bounded abstract machines. The signed height-only #183 proof and the 24 disjoint-ID Rust histories in [#193](I161-MIXED-HISTORY-REFERENCE.md) are separate evidence, not imports or proof premises. The result does not establish Rust correspondence, shared-ID behavior in the editor, GUI/native authorization, delayed requests, diagnostics, allocation, cap eviction or persistence. #161 remains open.
