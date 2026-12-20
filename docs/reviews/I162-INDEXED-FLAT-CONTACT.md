# Indexed contact candidates for a flat walk

[#162](https://github.com/TrainerX493/BDRPG/issues/162) · Follow-up to [raw flat collision inputs](I162-RAW-FLAT-COLLISION-INPUTS.md).

An opt-in receipt records the actual stored Neighbor link and Walk travel, index/full-scan choice, and each candidate passed to contact: bucket, slot, typed floor source and expanded bounds. In this ordinary coplanar two-floor fixture (#31 and #47), each standing query visits two indexed slots. Each directed sweep visits both slots in both buckets, four calls total. Expected geometry comes independently from the authored fixture. The same compiled map passes public standing, route and landing checks in both directions.

The deliberate, unshipped control skips one real call before the receipt and contact: slot 0 (Floor #31) in west bucket `(-6, 0, 12)` on #31→#47 only. Public walking and both standing receipt checks still pass. The first failure is the forward indexed count: three instead of four, with the Floor #31 visit in the east bucket still present. The failure stops the test before reverse indexed assertions. A separate independent rerun reproduced the same first failure; it is not a defect found in the unmodified editor. The control is absent from this change.

Exact selector: `navigation::flat_support_trace::sends_indexed_flat_floor_slots_to_each_directed_walk`. These were separately built release library test executables; the exact positive case passed in both runs.

| Run | Executable SHA-256 | Lead result log SHA-256 |
| --- | --- | --- |
| Positive tree `4cbde46324c22fef50661aee81777569a1a490a6` | `c6ecd7ef5cf82e05636dac6c4d0b936defb26688c697340c064c0b45fa0c9852` | stdout `a43a0f0f9ba5c168ceda315d09d022f86f22ebaa78b6fc9d6f52d1c83ce66ee8` |
| Private control, intended failure | `1d46e1fb51913c69d18e9c4ed9e5d6811ab83e19e0ff8b1699512bb78e66f246` | stderr `94c4c28356198b2b0be422fdac650fed947249134949e06678962cb371a53366` |

This observes candidate calls, not obstruction counts or chronological contact ranking. The evidence is limited to the ordinary two-floor fixture and changes no production behavior. It does not establish a native result, general production correspondence, or a Bend proof. #162 remains open.
