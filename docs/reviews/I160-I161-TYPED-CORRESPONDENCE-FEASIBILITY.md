# Wall Height: typed Rust correspondence feasibility for #160 and #161

Evidence baseline: [master `d395f0b`][base]. Scope: the [#97 feasibility
questions][97] filed in [#160][160] and [#161][161], only for ordinary
Wall Height edits below the editor handoff. This record assesses existing
evidence; it contains no new execution or integration result.

## Decision matrix

| Approach | Level achieved at this boundary | Trust and limits |
| --- | --- | --- |
| Bounded empirical comparison | **Demonstrated for selected public Rust Session observations.** [#183 R2][ordinary] compares a 19-row trace, captured twice, with an independent Bend public projection. [#206][shared] samples D2's Shared18 profile (14 typed calls, 15 public readbacks; no Wall Height). [#207][saved] checks independently specified typed observations for saved-baseline restoration, peer dirtiness, revisions and Undo/Redo (12 calls, 13 readbacks). | These comparisons trust the fixed input encoding and public readbacks. The expected rows do not depend on the Rust results. Reviewed controls alter a capture or expected observation, not production code. Neither repeatability nor a passing comparison generalizes beyond the observations sampled. |
| Direct verified execution or generation | **Not demonstrated in production.** The pinned Bend model can be checked separately. The typed Rust path remains the implementation under comparison; #207 does not run Bend as the production edit. | A checked proof is not a checked extraction, compiler/runtime, encoding adapter or verified executed replacement. Feasibility, portability and cost of such integration at this boundary are unmeasured, not disproved. |
| Formal refinement | **Signed results about abstract models; no checked Rust refinement.** [B3 and U2][apply] cover one logical command episode and one stable, interpreted decision. [#183][ordinary] covers arbitrary finite admitted ordinary histories; [#196 D2][mixed] covers two fixed seed profiles and every admitted tape up to 24 synchronous calls. | The exact proof and its dependencies establish only their declared domains. There is no proved relation from actual Rust state, target selection, retained identities and effects to those domains. The typed readbacks do not establish private-history or whole-editor equivalence. |

## Crosswalk and limits

Compare interpreted integer millimeters, the already selected current map,
typed result, map-relative revision freshness or restoration, and the common
projection of target state, peers and history. Compare revision identity by
its provenance within each map, not raw numbers across models. B3 uses a
supplied authoritative snapshot and a complete issued ledger for freshness,
and assumes fair logical settlement; U2 supplies a stable interpreted decision. An unchanged draft
keeps U2's Apply disabled without a command. A delivered equal typed request
can instead report a no-op. B3's abstract Unsaved flag is not U2's
full-dungeon, peer-aware Saved status.

For one model-only Changed illustration, start with A at 3,375 mm, past
A0 at 3,000 mm and a retained future A2 at 3,550 mm. The ordinary and D2
models reach this shape from their seeds; B3/U2 receive a compatible
snapshot whose issued history includes A2. A valid 3,860 mm edit on A
produces a fresh A revision distinct from the discarded A2, chronological
past [A0, A1], empty Redo and unchanged B in the compared projection.
B3/U2 store capped deltas, not frames. This agreement does not compare
Saved status or establish a Rust trace, timing, or effect order.

[#204][apply] keeps the reported native positive and owner-accepted external
observations separate from the proofs and typed checks. They remain bounded
retained evidence, not evidence of a complete editor-to-command relation.
The ordered calls and public states above do not establish the real
handoff or the count and order of publications and other effects within a
call, complete private frames or issued identities, persistence, or
conditional progress of the running editor. [#205][coverage] records these
coverage distinctions for #161.

[#209][disjoint-pr] was outside the pinned evidence baseline and was
subsequently integrated as [`a676904`][disjoint-merge].
Its [stock and control execution pins][disjoint-execution] predate the
formatter-only update. Separate final Verify jobs passed before merge on
the [exact head `aa94ed4`][disjoint-head-verify] and the [PR trial
`0bc8040`][disjoint-trial-verify].

## Cost, acceptance and stop condition

The [#183 replay receipt][cost] records a 428,266-byte emitted artifact and
peak memory of 157,204,480 bytes. The default source gate checks manifest
and archived file integrity, not proof execution. The mathematical receipts
rely on pinned Bend, Base, BendTT and Lean toolchain inputs. The [#206 independent
receipt][shared-review] and [#207 independent receipt][saved-review] pin
the comparison inputs and named Linux test results. These are evidence
about verification and maintenance safeguards, not measurements of editor
latency, portability, or ongoing integration burden.

For #160, this report informs the filed #97 decision **below** the editor
handoff. It does not satisfy an unchecked criterion requiring actual editor
confirmation or ownership correspondence. For #161, it supports the bounded
typed production-correspondence experiment, not the full issue acceptance.
Keep both issues open. Stop at empirical assurance for this seam; higher
claims require evidence at their own boundary. No dependency or production
integration change is proposed.

[base]: https://github.com/TrainerX493/BDRPG/commit/d395f0b3f6b21a2daa397a487814e35654b6f953
[97]: https://github.com/TrainerX493/BDRPG/issues/97
[160]: https://github.com/TrainerX493/BDRPG/issues/160
[161]: https://github.com/TrainerX493/BDRPG/issues/161
[apply]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/docs/FORMAL-VERIFICATION.md#L290-L302
[ordinary]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/docs/reviews/I161-ordinary-history-proof.md#L30-L54
[mixed]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/docs/reviews/I161-mixed-two-map-proof.md#L5-L31
[coverage]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/docs/reviews/I161-PRODUCTION-COVERAGE.md#L37-L55
[shared]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/docs/reviews/I161-D2-PUBLIC-HISTORY.md#L56-L101
[shared-review]: https://github.com/TrainerX493/BDRPG/pull/206#issuecomment-7834428317
[saved]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/docs/reviews/I160-TYPED-SAVED-BASELINE.md#L63-L99
[saved-review]: https://github.com/TrainerX493/BDRPG/pull/207#issuecomment-7834764003
[disjoint-pr]: https://github.com/TrainerX493/BDRPG/pull/209
[disjoint-merge]: https://github.com/TrainerX493/BDRPG/commit/a67690423a8c8f2b2ce9af225fa80505613d515e
[disjoint-execution]: https://github.com/TrainerX493/BDRPG/blob/a67690423a8c8f2b2ce9af225fa80505613d515e/docs/reviews/I161-D2-DISJOINT-EQUAL.md#L99-L121
[disjoint-head-verify]: https://github.com/TrainerX493/BDRPG/actions/runs/50260282844
[disjoint-trial-verify]: https://github.com/TrainerX493/BDRPG/actions/runs/50260289676
[cost]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/docs/reviews/I161-ordinary-history-proof.md#L56-L73
