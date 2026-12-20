# #161 editor transaction correspondence and coverage

[Issue #161][issue] · Initial inventory at [master `91093646`][baseline]

This records what is signed in Bend and what was separately observed in
in-memory Rust Session and kernel checks. It includes the [D2 Shared18][d2-public]
and [D2 Disjoint][d2-disjoint] comparisons and three checks that pair
revision labels with stored snapshots. These finite observations do not
establish [production refinement][boundary].

## Signed model scope

| Signed result | What it proves |
|---|---|
| [OrdinaryNoInspectComponent][ordinary] ([#183 sign-off][ordinary-sign]) | For every admitted fresh finite map roster and finite command sequence, the two history models agree on every ordered observation. The commands are known Open and already-bound, current-active Wall Height, Undo and Redo. The comparison includes both history directions, all maps and retained frames, and distinct invalid, unchanged and exhausted results. A changed branch only evicts the oldest past frame when the 50-step Undo budget is already full. Frame identity and revision are separate fields but share a mint ordinal. |
| [MixedTypedTwoMapHistory (M4 D2)][mixed] ([#196 sign-off][mixed-sign]) | For either of two fixed two-map seed profiles, either initially open map and every admitted tape of up to 24 synchronous typed calls, the editor model and the independent reference agree on the initial row and every subsequent row. The commands also include Set Start and Set Start Facing. The subject selects from its own open map, including when both maps have a Tile Space #18. The comparison includes actual selected map, typed result and exact retained histories with map-qualified symbolic identities and revisions. This slice does not allocate IDs or reach the cap. |
| [Shared typed Wall Height history (R2)][r2] ([#216 sign-off][r2-sign]) | The B3-composed Bend model and independent history reference agree on complete ordered observations over fresh rosters of distinct maps, for every finite admitted sequence with no fixed call limit. This covers opening a known map and already-delivered valid Wall Height, Undo and Redo requests explicitly naming the current map. Observations include typed results, map-qualified revisions, ordered histories and peers. This is model agreement, not Rust or editor correspondence. |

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

### Typed Project readback

[#217][atomic-pr] checks one synthetic in-memory map below Session. A
single valid 3,000 → 3,375 → 3,000 mm batch returns `Unchanged`,
preserves the authored dungeon and allocation cursors, and adds no Undo
step. The actual pending Redo restores the earlier 3,860 mm snapshot.

The [local receipt note][atomic-local] pins the original test source
(SHA-256 `13bf0dfa…`). Separately, [post-merge master Verify][atomic-verify]
at `31a97f8` ran the [merged, formatted fixture][atomic-fixture]
(SHA-256 `aed547f0…`); the named test passed in both debug and release.

### Private history projections

| Evidence | What was observed |
|---|---|
| [#211 Undo label retention at the cap][cap-labels] | After a changed edit, Session trims excess oldest Undo labels using the kernel's actual retained depth at its existing 50-step cap. The extended Floor fixture checks exact ordered private labels at first eviction and exhaustion, and through Redo and a new branch. |
| [#213 two-map revision order][private-labels] | One below-cap tape directly compares both maps' private current labels and ordered Undo and Redo labels, including for the inactive map. The comparison covers 15 observations across 14 ordinary typed calls. It does not inspect the retained `Dungeon` payloads. |
| [#214 retained authored payloads][retained-payload] | A separate one-map kernel unit reads wall height, door height, and the exact singleton floor from the current dungeon and ordered retained snapshots. The 3,550 mm snapshot is observed while retained in Redo, then the new branch discards it without restoring it. This test does not read Session revision labels. |

### Revision labels and stored snapshots

Three [Wall Height tests][pairs] check the map ID, dimensions, single
floor and absence of boundaries when each revision first appears. They
record the map ID, revision and a clone of the full `Dungeon` at that point.
At each checkpoint they compare the current pair and every retained pair
against the expected order and counts. An [opt-in test observer][observer]
borrows the stored snapshots before restoration. The tests read Undo
from oldest to newest and Redo in replay order.

| Case | What the test checks |
|---|---|
| One map below the cap | Before Undo, the map retains 3,000 and 3,375 mm in order. After Undo, 3,375 mm is current and the 3,550 mm pair waits in Redo. |
| First eviction and a new branch | Edit 51 evicts only the seed from the 50 Undo entries. Undo puts edit 51 in Redo. Edit 52 discards that future and keeps edits 1 through 50 in Undo. |
| Inactive map below the cap | B retains its seed in Undo and its second and third edits in Redo, in that order. A new edit on A clears only its own Redo. The test checks B before and after the branch without reopening it. |

These are separate fixtures. None combines eviction with an inactive peer.
The tests compare Rust values to earlier observations of the same Session.
They do not derive every field independently from a Bend model.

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

The paired checks cover three typed histories. [#217][atomic-pr] checks
the result of replaying Redo in a separate Project fixture. In five logged runs,
the [native Apply pilot][native] observed a commit before the first
frame without the dialog. These runs do not show how the editor routes
later history commands or handles delayed or invalidated requests.
Arbitrary input histories and persistence remain open.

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
[pairs]: ../../crates/editor-model/src/two_map_revision_order.rs
[observer]: ../../src/project.rs
[native]: I160-PILOT-CLOSE-OUT.md
[r2]: ../../verification/typed-height-history-r2/README.md
[r2-sign]: https://github.com/TrainerX493/BDRPG/pull/216#issuecomment-7845988676
[atomic-pr]: https://github.com/TrainerX493/BDRPG/pull/217
[atomic-local]: I161-ATOMIC-NET-ZERO-BATCH.md
[atomic-verify]: https://github.com/TrainerX493/BDRPG/actions/runs/50340342044/job/155290923661
[atomic-fixture]: https://github.com/TrainerX493/BDRPG/blob/31a97f871461ce33983541b4ebddc84b47408368/tests/project_atomic_history.rs
