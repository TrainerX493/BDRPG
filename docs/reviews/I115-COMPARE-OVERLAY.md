# #115 read-only Map View comparison

The reference is a display overlay. Selecting or hiding it changes neither the
active project nor the editor's revision. This PR also sets four Cargo jobs in
both build guides while retaining the one-build-at-a-time and memory safeguards.

| Review | Reviewed checkpoint | Result |
| --- | --- | --- |
| [R1](https://github.com/TrainerX493/BDRPG/pull/115#issuecomment-7732334116) | `24d168d` | Changes required: reference fill precedence and missing draw regressions. |
| [R2](https://github.com/TrainerX493/BDRPG/pull/115#issuecomment-7751651447) | `cee880d` | Pass with follow-ups; both Medium findings resolved, remaining test gaps low. |
| [Current source reinspection](https://github.com/TrainerX493/BDRPG/pull/115#issuecomment-7877740314) | `9388ac2` | Source pass, including capture metadata at zero opacity and formatting. Older trial CI passed; native Compare/Show was still missing at that checkpoint. |
| [Independent native evidence review](https://github.com/TrainerX493/BDRPG/pull/115#issuecomment-7878404211) | `9388ac2` on the original trial; unchanged overlay patch on `5fce889` | Scoped Compare/Show pass. Final integration uses separate current-trial checks and the ordinary native input evidence in the PR. |

Reference fill now draws before active floors and has coverage for offsets,
culling, visibility, opacity and layers. The subsequent source review checked
the R2 alignment and invalid-scale regressions, including offset walls and edges
and disabled controls for incompatible units. The old zoomed-out/high-opacity
contrast and remembering different reference alignments were recorded as
follow-ups, not as fixes delivered by this PR.

[The native run](https://github.com/TrainerX493/BDRPG/pull/115#issuecomment-7878291455)
used the `9388ac2` release in private Sway with software rendering and a
disposable Strata map. The selected Gallery appears in the Cistern, Show hides
and restores it, and Map 1, Revision 0 and Saved remain visible. The trace
reports unchanged project bytes. The published screenshots match their pinned
manifest, but their digests do not match the trace's capture digests. This
record does not establish byte identity between the two sets or physical
hardware behavior. The black first frame is tracked separately in
[#248](https://github.com/TrainerX493/BDRPG/issues/248).

The initial exact head passed
[Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50559295575) and
[Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/50559295613),
including 365 default and 371 remote-feature desktop tests. The refresh
adds two unrelated root Rust tests and their notes from master, without changing
the original comparison patch. See the
[PR checks](https://github.com/TrainerX493/BDRPG/pull/115/checks) and the
[PR thread](https://github.com/TrainerX493/BDRPG/pull/115) for the final
trial and paint, pan and zoom receipts, separately from the Compare images.
