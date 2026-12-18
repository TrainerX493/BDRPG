# #161 editor transaction correspondence and coverage

[Issue #161][issue] · Initial inventory at [master `91093646`][baseline]

This records what is signed in Bend and what was separately observed in
in-memory Rust Session and kernel checks. It includes the [D2 Shared18][d2-public]
and [D2 Disjoint][d2-disjoint] comparisons and separate observations of
selected private history fields. The finite observations do not establish
[production refinement][boundary].

## Signed model scope

| Signed result | What it proves |
|---|---|
| [OrdinaryNoInspectComponent][ordinary] ([#183 sign-off][ordinary-sign]) | For every admitted fresh finite map roster and finite command sequence, the two history models agree on every ordered observation. The commands are known Open and already-bound, current-active Wall Height, Undo and Redo. The comparison includes both history directions, all maps and retained frames, and distinct invalid, unchanged and exhausted results. A changed branch only evicts the oldest past frame when the 50-step Undo budget is already full. Frame identity and revision are separate fields but share a mint ordinal. |
| [MixedTypedTwoMapHistory (M4 D2)][mixed] ([#196 sign-off][mixed-sign]) | For either of two fixed two-map seed profiles, either initially open map and every admitted tape of up to 24 synchronous typed calls, the editor model and the independent reference agree on the initial row and every subsequent row. The commands also include Set Start and Set Start Facing. The subject selects from its own open map, including when both maps have a Tile Space #18. The comparison includes actual selected map, typed result and exact retained histories with map-qualified symbolic identities and revisions. This slice does not allocate IDs or reach the cap. |

The slices are complementary, not one theorem about every editor command or
interleaving. The proof checkpoints record checker acceptance and intended
invalid-proof rejection. Default Verify checks the archived proof source
bytes; the separate sign-offs record authorization for the exact proofs.

## Finite Rust evidence

### Public Session readback

These checks observe public Session results and map state, including
[Session Undo/Redo readback][session], not internal retained history stacks.
Revision is observed on the active map;
undoing to an old revision does not imply that an allocated ID can be reused.

| Evidence | What was observed |
|---|---|
| [Ordinary 19-row bridge][ordinary] | Two fresh Rust Sessions matched the independent Bend public projection, including distinct unchanged and refused heights and restoration of retained revisions. |
| [Undo cap][cap] and [two-map boundary readback][branch] | The single-map Floor test commits 51 edits and leaves exactly 50 Undos, with IDs still reserved. The two-map Wall Height test starts at 49 past entries plus one Redo: A's new branch keeps the oldest frame reachable, and B's real Redo restores its own retained values and revisions. |
| [#193 independent Rust reference][disjoint] | 24 deterministic two-map episodes with disjoint Tile Space IDs: 528 typed calls and 552 public comparisons, including changed, equal and refused edits and actual Undo/Redo on both maps. This compares with a Rust reference, not the signed D2 model. |
| [#198 shared ID][shared] | Both maps have their own Tile Space #18. In one successful typed trace, Start and facing edits affect the open map. The peer's pending Redo still restores its earlier turn at the original revision. |
| [D2 Shared18 public comparison][d2-public] | One stock test matched the selected public observations for 14 typed calls and 15 readbacks on D2's exact shared-ID seed. A's facing fork exhausts its Redo; B still restores its pending revision. No Wall Height call is in this tape. |
| [D2 Disjoint equal-height public comparison][d2-disjoint] | One Linux author stock test matched 13 typed calls and 14 public readbacks on D2's exact Disjoint seed. With B at a different height, A's equal typed Wall Height edit left both maps' pending Redo intact, and each Redo restored its original map-qualified revision. |
| [#201 map-local allocation][allocate] | A Floor edit forks A's history while B retains its Redo and its own next ID. B restores its original tile and revision, then receives its own next ID. The [separate reviewed control][allocate-review] caught incorrectly shared allocation; it was not a defect observed in the unchanged editor. |

### Private history projections

| Evidence | What was observed |
|---|---|
| [#211 Undo label retention at the cap][cap-labels] | After a changed edit, Session trims excess oldest Undo labels using the kernel's actual retained depth at its existing 50-step cap. The extended Floor fixture checks exact ordered private labels at first eviction and exhaustion, and through Redo and a new branch. |
| [#213 two-map revision order][private-labels] | One below-cap tape directly compares both maps' private current labels and ordered Undo and Redo labels, including for the inactive map. The comparison covers 15 observations across 14 ordinary typed calls. It does not inspect the retained `Dungeon` payloads. |
| [#214 retained authored payloads][retained-payload] | A separate one-map kernel unit reads wall height, door height, and the exact singleton floor from the current dungeon and ordered retained snapshots. The 3,550 mm snapshot is observed while retained in Redo, then the new branch discards it without restoring it. This test does not read Session revision labels. |

## Open correspondence boundary

The two D2 comparisons match Rust against finite public projections of
the signed model: exact typed results, the open map, both maps' current
authored records and history availability, and the active revision's
map-qualified identity. They do not compare private retained frames,
inactive revision labels, or dispatch receipts, and do not establish
correspondence for other tapes.

The Shared18 tape contains no Wall Height call. The Disjoint tape uses
only valid typed heights and supplies the checked open map explicitly.
[Rust Wall Height takes an explicit map argument][typed], while D2's
subject uses its own open map. The Disjoint comparison assumes that
mapping at the typed boundary; it does not show how the editor supplies
the argument or establish actual editor routing.

The private label and payload checks observe separate projections. They
do not establish correspondence between the ordered Session labels and their
complete retained kernel snapshots. Native input and authority, delayed
or invalidated requests, and real routing feeding back from execution
remain outside these checks. Persistence and arbitrary editor histories
are not established by the signed models or by these finite checks.

[issue]: https://github.com/TrainerX493/BDRPG/issues/161
[baseline]: https://github.com/TrainerX493/BDRPG/commit/910936460a51d194a8cf1108bee6488c4b5063ac
[boundary]: ../adr/0012-formal-verification-boundaries.md
[ordinary]: I161-ordinary-history-proof.md
[ordinary-sign]: https://github.com/TrainerX493/BDRPG/pull/183#issuecomment-7822465584
[mixed]: I161-mixed-two-map-proof.md
[mixed-sign]: https://github.com/TrainerX493/BDRPG/pull/196#issuecomment-7829264208
[session]: https://github.com/TrainerX493/BDRPG/blob/910936460a51d194a8cf1108bee6488c4b5063ac/crates/editor-model/src/lib.rs#L713-L741
[typed]: https://github.com/TrainerX493/BDRPG/blob/910936460a51d194a8cf1108bee6488c4b5063ac/crates/editor-model/src/lib.rs#L528-L568
[cap]: I161-UNDO-CAP.md
[branch]: I161-HISTORY-READBACK.md
[disjoint]: I161-MIXED-HISTORY-REFERENCE.md
[shared]: I161-SHARED-TILE-ID-HISTORY.md
[d2-public]: I161-D2-PUBLIC-HISTORY.md
[d2-disjoint]: I161-D2-DISJOINT-EQUAL.md
[allocate]: I161-MAP-LOCAL-TILE-ALLOCATION.md
[allocate-review]: https://github.com/TrainerX493/BDRPG/pull/201#issuecomment-7831040115
[cap-labels]: I161-UNDO-LABEL-RETENTION.md
[private-labels]: I161-PRIVATE-REVISION-ORDER.md
[retained-payload]: I161-RETAINED-AUTHORED-PAYLOAD.md
