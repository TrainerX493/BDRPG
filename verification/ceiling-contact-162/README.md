# Fixed ceiling contact (#162)

Unsigned fixture evidence for the already approved integer first-contact model. The body has half-width 1 and height 3, with feet at height 2. The only scene solid is roof tag 7, spanning x=6..8 and z=1..3, one unit thick. Its underside is either 5 (touch) or 4 (one-unit overlap). These are model units, not Rust millimetres.

| Actual model query | Touch | Overlap |
| --- | --- | --- |
| Stand at (7,2,2) | Clear | Blocked, leg 0, distance 0, rank 0, tag 7 |
| X sweep from (2,2,2) to (9,2,2) | Clear | Blocked, leg 0, distance 3, rank 0, tag 7 |

Strict horizontal overlap starts past x=5; its entry distance from x=2 is 3. Vertical touch alone is not overlap. The model observes supplied boxes and does not establish standing support, actor arrival, continuous geometry, general clearance, or production Rust/editor correspondence.

`contact.bend` is a byte-identical copy (Git blob `901e1dff439596f17986a803db2f66d2e15efbcd`) of the [historical approved contact model](https://github.com/TrainerX493/BDRPG/blob/240d6acc1c8a6854a6272ede66ca08d538974987/docs/reviews/evidence/2026-12-14-i95-contact/unsigned/contact.bend), also present at the [legal-path approved-contact copy](https://github.com/TrainerX493/BDRPG/blob/240d6acc1c8a6854a6272ede66ca08d538974987/verification/wall-grazing-162/model/approved_contact/contact.bend). The adjacent copy preserves the exact checked `./contact.bend` import and emitted module meanings. Neither existing file nor any signed definition changes.

The source manifest pins the three checked files. Use the [pinned Bend 2.0.41 and Lean 4.34.0 toolchain](../toolchains/bend-2.0.41/README.md) with Base SHA-256 `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a`. From this directory, the checked entry is `proof.bend` for frontend, verdict and emission; direct BendTT checks the emitted book separately. These are opt-in proof checks; this package does not modify CI.

See the [review and receipts](../../docs/reviews/I162-CEILING-CONTACT.md). #162 remains open.
