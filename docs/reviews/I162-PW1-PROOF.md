# #162 PW1 Portal-to-Walk model proof evidence

This record separates the **pure-model** proof and source-only checks
from the bounded Rust observations. Independent replay and source-gate
checks passed for the exact private R2 repository placement below.
The two v2 meaning locks remain unsigned. There is no hosted CI verdict
or published PW1 candidate.

The [specification and locks](../../verification/portal-walk-162/README.md)
cover two independent exact duties on an admitted three-floor snapshot:
an exact directed Portal A→B followed by an ordinary cardinal B→C Walk
using the actual returned B state, and an exact missing-link return at
unchanged A for every structurally absent full-width Transition ID.
They assume standing at all three tiles, admissible Portal endpoints, a
clear Walk and ordinary play. They do not prove those premises, broad
navigation, permissions, geometry, Rust refinement or editor behavior.

## Independent checks of the R2 repository placement

Both checks read the private staged tree
`1fe103a5066c1406a6eccf7ac6de8ca48a287d13` against base
`57676ee49b2cc1ff0f8b00b76ccd8c115caf9a66`. The package manifest is
`2d56782604bcf50cf6fbfe27a0aecfd8fadbb7d09e09dfb3eae7887aa662e018`.
Only this review note changes after that replay; the source, gates and
meaning locks stay byte-identical.

- **Source-only gate:** the independent direct Python check passed the
  exact regular-file inventory, 39 Bend source pins and two meaning-lock
  files (exit 0). Two disposable copies were independently rejected
  (exit 1): a changed used import alias failed the source byte pin, and
  an unexpected file failed the inventory. No compiler or product check
  was part of this gate. Result
  `6b283056b2af3c9790e14f09653d2c1faaa33eddc3c75c98c57a5ff4cc97e0e5`;
  receipt seal
  `f54e111e0af56c800098bcb690da0df393f7d4da001b9c68c3f8fdcbf288813a`.
- **Exact proof replay:** on 2026-12-20 at 00:34:10–11 UTC, the pinned
  Bend 2.0.40 frontend exited 0 in 947 ms and reproduced the exact raw
  BendTT book
  `e5070b0e0547508bc0abe82e48626ba87d17ee1f18f538867deee8a2d72f84cd`.
  All five focus and six support root digests matched. The pinned BendTT
  checked the same bytes in 273 ms, exit 0, `ALL PROOFS CHECK`. The scope
  peaked at 131,502,080 bytes, had a 6 GiB cap and no swap, and released.
  No toolchain installation, Rust, editor or native behavior check ran.
  Placement result
  `9a78920d28825381c0f3a10d0d31e4ca2c47dc5d909c5c2132c1c768e549bd31`;
  11-root readback
  `a3d35c473a278050300b70d9ba3a9115fb4f2a0665966150664ee4e536956003`;
  receipt seal
  `57b0027b638982ac1247ba37473eecd0f443cd69a87a1eb27a9b98921c357e70`.

## Prior positive and model controls

| Existing evidence | SHA-256 and result |
| --- | --- |
| Frozen private positive packet | `ddab4ac5b925ded4b2d981fe9d3b6699857fd1498f41ca6ecf8cd5392a808fad`; 39-source closure `d19f462adb5992733014e9b635c67d3cd463f8d15de1a37d3db64820a63d4687` |
| Exact positive frontend | Receipt `b08a70054509b6256d1bf6235aac50403fa543260587c1069f88f18a5d79c7b4`; emitted book `e5070b0e0547508bc0abe82e48626ba87d17ee1f18f538867deee8a2d72f84cd`. Emission alone was not confirmation. |
| Exact positive BendTT | Same sealed book; exit 0, ALL PROOFS CHECK, five focus and six support roots. Receipt `9083daf0044b9bf16906739bf407a033281e4a5e1278fb9fc3a38f807e1f8095`, seal `69c654613eee9f1d5ff5e140d953107826e3a3599fb90060e4e5c1b958a3f155`. |
| Independent pristine direct observations | Book `ff83587ea05eb1ea5848addb0d854e634d7920d9875a1463964a856181d7b97e`, receipt `fb2d3848f2217b4c48445f8638c3fc7b870b84f6f21d0e50705c5e6b998fcf6f`; BendTT accepted both exact actual Trace and Step expectations. |
| Three distinct pure-model wrong-result controls | Batch `65520245a0ed339f869eb73a82433b89b3bc900084f804084d9df555951cb562`, receipt `2aee49f9c348a941051194fc375d0673ef8b6eb7b9ec080902ae742a9f9c7633`; independently attributed to the expected frontend equality for stale Portal commit, stale Walk commit and low-half-only Portal lookup. These negative attempts did not invoke BendTT. |
| Three unaffected observation counterparts | Batch `4052eea77db8c3b5fcbe0da2047d3a28713c179b16090628002e9e22505aa768`, receipt `dfd2a0c4cd0f08c7a4f29710a3646e6260ef51e17eac48130e3c891d882510e7`; each exact unaffected root passed BendTT separately on its corresponding variant. |
| Invalid proof, unchanged definitions | Receipt `04dacb3c68ea81a981623e0f251227983311755914c11dfba7f57288b56c6880`: BendTT rejected the deliberately wrong proof expression at the intended stipulated-Boolean equality in the authored handoff. This is a checker control, not another wrong-result model mutation. |

The original fixture gives the full typed 23→7→61 result, and an absent
Transition ID sharing the stored ID's low 32 bits retains Tile Space 23.
The shared-edge fixture admits Opening and rejects Wall and Door at that
authored edge. Both authored Nat-to-word bridge equalities are unconditional
on the snapshot; the reference-route bridge compares the whole typed
Maybe Trace. They do not retrospectively establish the original slow closed
D3 package. The [#237 Rust evidence](I162-PORTAL-WALK.md) describes one
separate positive authored route and its bounded correspondence control.
It is not a missing-ID Rust run or a proof of the implementation.

**Integration remains separate.** The local source-gate and model replay
results do not establish a green hosted Verify run or Rust/editor
correspondence. Keep the raw receipts separate; a future PR needs exact
packaged review and pinned public-safe evidence. Nothing here changes
the signed Plan or R3 laws, signs either new lock, publishes a candidate,
merges a PR or closes #162.

The original checked source projection is byte-identical, including
terminal blank lines in `model/absent_high_word_proof.bend`,
`model/statements.bend` and `model/universal_proof.bend`. Git's diff
whitespace check reports those lines because the files are new to this
tree. This preserves the previously checked bytes, not a waiver for
other whitespace findings.
