# Fixed ordinary Step headroom (#162 / #286)

Unsigned Bend fixture evidence for the approved integer first-contact model. Two adjacent cells are four model units wide, with center x=2 and x=6, center z=2, and foot heights 1 and 4. The body half-width is 1 and height is 2. The model derives the lift/crest x=3 from the shared face x=4 minus half-width. It supplies X→Y→X legs to the contact model, reversing the ordered path for descent. It returns Outside for other cell-width, half-body or floor-height inputs.

Roof #7 occupies x=[3,4], z=[1,3], with thickness 1. Its expanded horizontal x interval is open (2,5); neither endpoint center is inside. Only the underside height changes between cases:

| Underside | Low and high endpoint occupancy | Ascent | Descent |
| --- | --- | --- | --- |
| 6, exact head touch | Clear, Clear | Clear | Clear |
| 5, one-unit overlap | Clear, Clear | Blocked: leg 1, distance 2, rank 0, roof #7 | Blocked: leg 0, distance 1, rank 0, roof #7 |

On ascent, strict vertical overlap starts above foot y=3 during the lift from y=1. On descent, strict horizontal overlap starts past x=5 from x=6 before the downward leg. Distances and coordinates are model units, not Rust millimetres.

`contact.bend` is a byte-identical copy of the [historical approved source](https://github.com/TrainerX493/BDRPG/blob/cd11db6daa47371da385100a4f990fc962764474/docs/reviews/evidence/2026-12-14-i95-contact/unsigned/contact.bend) (Git blob `901e1dff439596f17986a803db2f66d2e15efbcd`), also present in the [approved-contact copy](https://github.com/TrainerX493/BDRPG/blob/cd11db6daa47371da385100a4f990fc962764474/verification/wall-grazing-162/model/approved_contact/contact.bend). This adjacent placement preserves the exact tested import and model bytes. No existing signed source changes.

The source manifest pins all four files. Use the [pinned Bend 2.0.41 and Lean 4.34.0 toolchain](../toolchains/bend-2.0.41/README.md), Base SHA-256 `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a`. From this directory the checked entry is `proof.bend` for frontend, verdict and emission; direct BendTT checks the emitted book separately. This package does not modify CI.

See the [review and receipts](../../docs/reviews/I162-ORDINARY-STEP-HEADROOM.md). Endpoint occupancy here is not floor support. This fixture does not prove movement commitment, production Rust/editor correspondence, continuous geometry, or general clearance. #162 and #286 remain open.
