# Wall Height history at the Undo limit

[#161](https://github.com/TrainerX493/BDRPG/issues/161) · Follow-up to [the two-map Redo regression](I161-PEER-REDO.md).

The in-memory test rebuilds the same ordinary Wall Height prefix in separate sessions, then uses only public Undo or Redo for each directional readback. Its six probes moved on 103 of 109 attempts. All six final, exhausted attempts returned false and left the observed state unchanged. Starting with 49 past entries and one Redo on A, a changed 4225 mm edit kept exactly 50 Undos back to the original 3000 mm and discarded A's old Redo. B independently Redid 3730 mm and 3860 mm at their original revision labels while A remained 4225 mm. The test checks actual authored records, current labels and Undo/Redo availability without reading private history stacks.

A separate, deliberately faulty and unshipped control removed only the oldest past frame on that exact 49+1 branch. A's Undo attempt 49 still restored 3001 mm at its original label, but reported availability `(false, true)` instead of `(true, true)` (Undo, Redo). This was the first assertion to fail; the original frame was no longer reachable. It is not a defect observed in the unmodified editor. The control is absent from this change.

Exact selector: `height_cursor_readback_probe::wall_height_history_projection_at_branch_boundary`. Both were separate release builds of the `editor-model` library test with Rust 1.100.1. The identical test blob was `f29dc963de87264c47651387d5b96a9cb38a939a`.

| Run | Tested source tree | Executable SHA-256 | Result log SHA-256 |
| --- | --- | --- | --- |
| Positive, passed | `28c4171cd8c133f9b31f3b2c59f17d3eca428e36` | `ac7a294091e2a5bc9029f634b6a893c8c3965e2664f95cfa24b4d1d7697ed38d` | stdout `75dff58c4e92f0fc9ad4d89885d82c1c90b671db492fe40991f766ff356c0a33` |
| Private control, intended failure | `460333acf64d56c37fd58e270bdb21c3ec643c67` | `71fe00fbb6c7fe0da2fd0ca065537f1453fc3d9f483ec09522cbcc13fe487c9f` | stderr `457aad945c845a62ed12f69a6894b12f117fc6d2eb2db1ea34cdc554adac60a8` |

This adds only a test and evidence note. It does not cover native dispatch, authorization, persistence, arbitrary histories, production correspondence, or a Bend proof or signature. #161 remains open.
