# Finite sub-cap revision label order (#161)

[The test][test] complements the [D2 Disjoint public comparison][public].
It reads both maps' private Session revision metadata after 14 ordinary
typed calls, for 15 observations including the initial state. The maps
are disposable, in memory and below the Undo cap. This is separate from
PA-E7's cap-boundary coverage.

## Expected projection

The expectations were derived before execution from the [D2 reference][d2]:
give each map a chronological list and cursor; each changed height at
the tail appends a label, Undo/Redo moves one position, and Open or
equal Height changes neither timeline. These synthetic seeds are not
the exact D2 authored fixtures. Both start at 3,000 mm and use ordinary
valid heights. The test explicitly supplies the checked active map to
the typed setter.

Each column below qualifies its symbols by map. Cells are
`Undo oldest first / current / Redo next first`. Symbol 0 is that map's
seed; other symbols name the input row that created a revision, not
the Rust number. The test binds fresh symbols from successful typed
edits, then compares private current and both exact ordered lists.
It reads the Rust Redo backing stack in next-first order.

| Row | Call | A | B |
| --- | --- | --- | --- |
| 3 | Open B | [0,1] / 2 / [] | [] / 0 / [] |
| 8 | Second Undo on B | [0,1] / 2 / [] | [0] / 4 / [5,6] |
| 11 | Second Undo on A | [] / 0 / [1,2] | [0] / 4 / [5,6] |
| 12 | Equal Height 3,000 on A | [] / 0 / [1,2] | [0] / 4 / [5,6] |
| 13 | First Redo on A | [0] / 1 / [2] | [0] / 4 / [5,6] |
| 14 | Second Redo on A | [0,1] / 2 / [] | [0] / 4 / [5,6] |

On stock, A's equal edit returned Unchanged and both ordered futures
stayed intact. The next two A Redos restored A1 and A2 in order.
B retained B4 and [B5,B6] as the inactive map throughout those rows.

## Seed-explicit Linux stock

The current test sets both empty maps to 3,000 mm before creating the
Session, with the same input tape and expected rows as before. The
author ran the one focused selector below with pinned Rust 1.100.1,
locked and offline: 1 passed, 0 failed, 12 filtered out, exit 0.

| Seed-explicit input or record | Pin |
| --- | --- |
| Base commit | `91b6f3ee106673d8481f67eb875e43f73693dcc7` |
| Staged tree at execution (before adding this record) | `34f9db3b46f93fbef201df43a927810439f73f17` |
| Seed-explicit test SHA-256 | `d739e740ada257972a9be35d722a8c4995ee7446a1802776baacf71f23483882` |
| Author stock receipt SHA-256 | `61e3cfc064d8da5912d205078690e291f82113688043cf6e385cd6938c921c50` |

### Independent seed-explicit stock

The independent reviewer ran the same named selector once on the same
seed-explicit base and staged tree: 1 passed, 0 failed, exit 0.
The capped service also exited 0.

| Independent seed-explicit record | SHA-256 |
| --- | --- |
| Raw stock test log | `07c1b527d3ca508aa37692add43081a714b94141a6921cdc4eae1b9561b8d0b6` |
| Runtime receipt | `e1db6ca7b95aedfc8c96f5f6b83a88732b5c5117be9b3d3783b74e66deff6245` |

The historical runs below, including the expectation-only control,
used the earlier default-seeded test file.

## Historical Linux evidence before PA-E7

Using pinned Rust 1.100.1, one selected stock test passed in each of
the author and independent runs (exit 0):

```sh
cargo test --locked --offline -p editor-model --lib \
  two_map_revision_order::subcap_private_revision_order_on_both_maps -- --exact --test-threads=1
```

An independent expectation-only control reversed the two expected
inactive B future labels at row 12. It failed at that exact ordered
future comparison (exit 101): the raw Rust labels were `[4, 5]`
versus the deliberately wrong `[5, 4]`. This checks that the
comparison distinguishes order, not that an editor defect was found.
No implementation was changed for the control.

| Tested input or run record | Pin |
| --- | --- |
| Stock base commit | `a67690423a8c8f2b2ce9af225fa80505613d515e` |
| Stock staged tree (test and registration only) | `cdabe646da18a4a6171bc00aa46c5737f2124421` |
| Earlier default-seeded test SHA-256 | `cf8a142d663420763cc55ccb87218003a53f4ca7130e0aa340ffd678154baae6` |
| Session file with test registration SHA-256 | `d96ab9f2ba6c86232976a1320aa36e6c2966483b903c3a9315a454fb7b522b38` |
| Cargo.lock SHA-256 | `ca6caa9a48a46a5e47fae38cf809ee08d2c017bf723ebc6205f76ee909ea3313` |
| Frozen expectations SHA-256 | `5c0333ed18127a20fc76264e6e6c19e40804fbebabd7055b29a0cdfa88db2abe` |
| Author stock receipt SHA-256 | `15b655790bac29b10242e847099e433ede20d67cc82656e48eecfd033afc4eb6` |
| Independent stock log SHA-256 | `50fc7737554d8d398f19afa91145b46b134c2a3868c903c02156a300019d8585` |
| Independent expectation-only delta SHA-256 | `8f477ce7ab584cd7c3217532c9c340361dfbd709e2b6cf783a9783003046e13f` |
| Independent control log SHA-256 | `2ce699f954baf50bca91fc25cb21b63e39f36e66cdf277eff904d655d4815e73` |
| Independent group receipt SHA-256 | `e80641d1ec13390584c4a8bc19a68df465b5602bb635d7c01a3710de06fd1897` |

These historical records apply to the original tree only.

## Combined Linux stock checks after PA-E7

The earlier default-seeded test and frozen expectations were reapplied atop the
[merged cap fix](https://github.com/TrainerX493/BDRPG/pull/211).
The author ran the same single Linux selector once against that
combined source: 1 passed, 0 failed, 12 filtered out, exit 0.
The test and lockfile pins above matched before and after this run.

| Combined input or run record | Pin |
| --- | --- |
| Base commit | `91b6f3ee106673d8481f67eb875e43f73693dcc7` |
| Staged tree at execution (before this result was added) | `2f0242e3c237c807d843e16be6e6ac777b6af89e` |
| Session file with test registration SHA-256 | `6d7c3cbac802f3850b93fccb424258ff8453a675ec198dc9aceba49772a4ada6` |
| Combined author receipt SHA-256 | `fe79fc9471d690297439747c770aeaecab463637cc781baf517a47f85f02da83` |

### Independent combined stock

The independent reviewer ran the same selector once on the same combined
base and staged tree: 1 passed, 0 failed, exit 0. The expectation-only
control remains evidence for the original tree only.

| Independent combined record | SHA-256 |
| --- | --- |
| Raw stock test log | `a3a786b2e809e24f8b07ad423e511cfd1f00b7811f979d8e576077b39c38f1ef` |
| Runtime receipt | `8c1de373dc8259009f9d8d90c47bdf8aa636106e3f6c2e9a9f30b5cf12677974` |

## Boundary

The test does not inspect private Dungeon frame identities or
payloads, exercise persistence, or verify how the editor determines
or authorizes the typed map argument. It does not establish general
Rust-to-D2 correspondence or make any change to the signed law.

[test]: ../../crates/editor-model/src/two_map_revision_order.rs
[d2]: ../../verification/mixed-history-161/source/reference.bend
[public]: I161-D2-DISJOINT-EQUAL.md
