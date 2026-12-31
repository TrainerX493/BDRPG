# #161 editor transaction correspondence and coverage

[Issue #161][issue] · Initial inventory at [master `91093646`][baseline]

This records what is signed in Bend and what was separately observed in
in-memory Rust Session and kernel checks. It includes the [D2 Shared18][d2-public]
and [D2 Disjoint][d2-disjoint] comparisons and three checks that pair
revision labels with stored snapshots. Since 2026-12-25 it also has
checks of [generated histories](#generated-histories), four of which ask the
Bend models themselves. These finite observations do not
establish [production refinement][boundary].

## Signed model scope

| Signed result | What it proves |
|---|---|
| [OrdinaryNoInspectComponent][ordinary] ([#183 sign-off][ordinary-sign]) | For every admitted fresh finite map roster and finite command sequence, the two history models agree on every ordered observation. The commands are known Open and already-bound, current-active Wall Height, Undo and Redo. The comparison includes both history directions, all maps and retained frames, and distinct invalid, unchanged and exhausted results. A changed branch only evicts the oldest past frame when the 50-step Undo budget is already full. Frame identity and revision are separate fields but share a mint ordinal. |
| [MixedTypedTwoMapHistory (M4 D2)][mixed] ([#196 sign-off][mixed-sign]) | For either of two fixed two-map seed profiles, either initially open map and every admitted tape of up to 24 synchronous typed calls, the editor model and the independent reference agree on the initial row and every subsequent row. The commands also include Set Start and Set Start Facing. The subject selects from its own open map, including when both maps have a Tile Space #18. The comparison includes actual selected map, typed result and exact retained histories with map-qualified symbolic identities and revisions. This slice does not allocate IDs or reach the cap. |
| [Shared typed Wall Height history (R2)][r2] ([#216 sign-off][r2-sign]) | The B3-composed Bend model and independent history reference agree on complete ordered observations over fresh rosters of distinct maps, for every finite admitted sequence with no fixed call limit. This covers opening a known map and already-delivered valid Wall Height, Undo and Redo requests explicitly naming the current map. Observations include typed results, map-qualified revisions, ordered histories and peers. This is model agreement, not Rust or editor correspondence. |

Signed on 2026-12-29 ([comment][mh1-sign]): [MH1][mh1], "every map keeps its own
work". For every project, every finite list of steps and every map of a Bend
model, it says what the map holds and what Undo and Redo can bring back there.
The steps are opening a map, a change of any kind, a drag, a question with its
Yes and No, Undo and Redo. What a tool draws is given, not proved.

Signed on 2026-12-30 ([comment][id1-sign]): [ID1][id1], "a number is never given
twice". For every finite list of steps on one map of a Bend model, no two things
ever get the same number, the next free numbers always work, and a thing is
there only with a number that a change asked for, no more often than a change
asked for it. The last is an upper limit: a thing that gets lost doesn't go
against it. The steps are changes, Undo, Redo, and saving and opening again.
What a change asks for is given, not proved.

Proved, and not signed yet: [NL1][nl1], "nothing gets lost". For every map and
every finite list of steps on it in a Bend model, only an Erase takes something
away, and then only what was picked and what needs something that is gone. All
the other tools leave each thing as it was or change it in the one way that was
asked for. What was picked is gone, everything has what it needs and a place of
its own, and Undo, Redo and opening bring back exactly what was there. The steps
are requests to a tool, Undo, Redo, and saving and opening again. Which cells
and sides a brush, a fill or a selection covers is given, not proved. The laws
know a thing by its number, so they need ID1 beside them.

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

### Generated histories

Since 2026-12-25. Everything above this is histories written by hand, except
#193's 24 episodes. These seven checks make their histories from fixed seeds.
Six run in the normal suite and the editor's own routing in the desktop tests.
A group of edits is compared once, at its end. The others compare after every
step.
Each test lists the steps, results and refusals that it tells apart, and fails
when one of them never comes up.

| Check | Histories | Compared with |
|---|---|---|
| [The signed models][g-models] | 2,524 of Open, Wall Height, Undo and Redo, 1,000 of them also with Start and facing. 1 to 4 maps, up to 200 steps. The 24 long ones all go past the 50 steps that Undo keeps | The [pinned answers][g-answers] of #183, R2 and #196: what each step did, everything on every map, its revision, and at the end every kept Undo and Redo step |
| [Every kind of edit][g-mixed] | 30 of 300 steps on 1 to 5 maps, 3 at the start: brushes dragged over a rectangle, fills, moved floors, [Steps and Ramps](PR358-shared-finishes.md) painted on new, moved and existing floors, Smooth uphill, copy, cut, paste and turns, removals with their question, settings, Undo, Redo, Save, and adding, renaming and deleting maps. Also refused edits, abandoned drags and late answers. Not yet Floor's "Finish only" (#389) | A reference written in Rust that never calls the kernel to edit. It takes only the IDs of new records from the editor, and checks that they are the next free ones. Compared are all records and IDs of every map, the Step or Ramp of each painted pair of floors, the map's revision, whether it has Undo and Redo, used IDs, and Unsaved. At the end every kept Undo and Redo step is taken and compared. Not checked: the preview while a brush is dragged, and the slope that Preview makes of a Ramp |
| [The model of MH1][g-mh1], since 2026-12-28 | 24 more of the same kind, of 250 steps on three maps, without adding, renaming and deleting maps. A question ends a drag first, as in the editor | The [pinned answers][g-mh1-answers] of MH1's model: which map is open, everything on every map but IDs, whether it has Undo and Redo, and at the end every kept Undo and Redo step. What a change would make of a map comes from the reference of the row above, never from the `Session` |
| [The model of ID1][g-id1], since 2026-12-30 | 20 more of the same kind, of 260 steps, with adding, renaming and deleting maps. In between the project is closed, with saving and without, and opened again. And [16 of requests][g-id1-requests], of 200 steps and more on two maps, to `Project::edit_map`: all five kinds of numbered things, also Custom Surfaces and anchors, and numbers that are taken, were used, come twice, are skipped or come in the other order | The [pinned answers][g-id1-answers] of ID1's model: every number on every map, what has it, which change made that, and the next free number of each kind. What a tool draws comes from the reference of "Every kind of edit", never from the `Session` |
| [The model of NL1][g-nl1], since 2026-12-30 | 16 of 240 steps by a generator of its own, on up to five maps, the first with 60 more changes at the end and then every Undo and Redo that there is, twice, the second with other things between a change, its Undo and its Redo: freehand and line strokes with every brush size, rectangles, both also with Ctrl, "Finish only", fills, Smooth uphill, copy, cut, paste and turns, removals, the Start, settings, Undo, Redo, and adding and deleting maps. In between the project is closed, with saving and without, and opened again. Also refused edits and abandoned drags | The [pinned answers][g-nl1-answers] of NL1's model: every single thing on every map. What a tool is used on comes [from the pointer, the brush and the selection][g-nl1-pointer], and from the map as the model has it, never from the `Session` |
| [A group of edits][g-batches] | 8,000 groups of up to 8 edits of every kind that the kernel has, right and wrong ones | The same edits one at a time: the same map, or the same refusal and nothing changed. The one difference is that new IDs in a group may come in any order. One that comes after a higher one has to do what the next free ID does alone. 757 of the groups have such an ID. When the group takes that record away again, its ID stays used |
| [The editor's own routing][g-routed] | 12 of 50 steps on two maps: clicks, keys and menus for Open, tabs, the Wall Height dialog, Apply, Cancel, Undo, Redo and Save | An expectation written in Rust, with its own table of heights: both maps and their revisions, the open and the shown map, the height in the Inspector, Unsaved, and the dialog with its text. Of the buttons, whether Apply and "Change wall height…" are on, and Undo and Redo in the Edit menu when a step opens it. A control sends chosen steps to the other map and fails at the first of them. Not checked: which of its earlier texts the height field goes back to on its own Undo or Redo |

They found no bug in the editor. [The evidence][g-evidence] has the deliberate
breaks that each one notices, [MH1's][g-mh1-evidence] those of the third,
[ID1's][g-id1-evidence] those of the fourth and [NL1's][g-nl1-evidence] those of
the fifth.
They are samples: a rarer mistake can still slip through. The checks of every
kind of edit and of the routing are only as right as their references, which
nobody has signed. No signed law says what painting, erasing, walls or the other
edits draw. NL1, which isn't signed yet, says what they may take away or change,
but not that they do all that was asked for. MH1 says, for its model, that the
result goes to the open map only, as one step to undo. ID1 says for its model
that a number which something had on the map never goes to another thing, and
that a thing is there only with a number that a change asked for. It doesn't
cover a number that one change gives out and takes back itself:
[the groups of edits][g-batches] check that. It doesn't say that nothing gets
lost.

#### Reviews

Of [PR #363][g-pr], which added the generated histories.

| Round | Reviewed | Verdict | Fixed |
|---|---|---|---|
| R1 | `e4896071` | [CHANGES REQUIRED][g-r1]: one Medium, five Low, one suggestion | The Medium: a group whose new IDs come out of order was accepted without a look at the map. Now it is compared whole. The other six are fixed too |
| R1b | `c8939a30` | [PASS WITH FOLLOW-UPS][g-r1b]: one Low, two suggestions | The Low: a group never asked for a late ID whose record it had taken away again. Now it does, for all five kinds of ID. Both suggestions are taken: twice as many histories with the editor's edits and routing, and the routing test says that it also takes the revisions from the editor |
| R1c | `58d71ed2` | [PASS WITH FOLLOW-UPS][g-r1c]: one Low, three suggestions | The Low: the test of every kind of edit didn't see a finish whose two floors are stored the wrong way round. Now it does. The suggestions are taken: floors 0.71 apart, groups that name a floor which they have erased themselves, and a clearer count in the evidence |
| R1d, by Codex, from the source and the evidence | `3e7f14c4` | [PASS WITH FOLLOW-UPS][g-r1d]: one suggestion | Taken: a clearer comment, and a test of a group that sets the Start on a floor it has erased, which 8,000 generated groups don't come to |

R1c covers the fixes after R1b, and the painted Steps and Ramps of #358 in the
reference and in the groups. R1d covers the fixes after R1c. Nothing was
deferred. The last fix, after R1d, has had no review of its own.

Of [PR #387][g-mh1-pr], which added MH1 and the comparison with its model.

| Round | Reviewed | Verdict | Fixed |
|---|---|---|---|
| R1 | `436cbec1` | [PASS WITH FOLLOW-UPS][g-mh1-r1]: five Low, two suggestions | The Low: three wordings on the law's page, a line of the PR text, and broken models for Redo, of which there were none of its own. There are nine new ones now, six of them Redo's. The suggestions: one long history now ends with a change after Undo at the limit of 50. Three comments in the files to sign are exact now, which gave the files new hashes and changed nothing else |
| R1b, by Codex, from the source and the evidence, after the owner signed | `1c1f6377` | [PASS WITH FOLLOW-UPS][g-mh1-r1b]: two Low, one suggestion | The Low: words in three documents and in this table. The generated histories don't have every kind of edit, and a late Yes can still count. The suggestion: what the desktop test says about Redo is exact now |

One half of a suggestion was left: a Yes after a change that the kernel finds to
be equal. The test fails for that fault already, by its reference and not by the
model's answers. R1b covers the fixes after R1. The last ones, after R1b, change
only words and have had no review of their own.

Of [PR #403][g-id1-pr], which added ID1 and the comparison with its model.

| Round | Reviewed | Verdict | Fixed |
|---|---|---|---|
| R1 | `94ddeb03` | [PASS WITH FOLLOW-UPS][g-id1-r1]: four Low, two suggestions | The Low: the comment above the third law, in a file to sign, said a little more than the law. The law's page didn't list that a refused change could half-happen. A number in the evidence counted something else too, and a link in the PR text was broken. The suggestions: the page says what cut and paste gives, which law ADR 0007 decided already, and which two other edits take things along |
| R2, by Codex, from the source and the evidence, after the owner signed | `f988101b` | [PASS WITH FOLLOW-UPS][g-id1-r2]: two Low, one suggestion | The Low: words in three documents. They called every number that was used up covered by the first law, which goes by what was on the map, and one count in the evidence had too narrow a name. The suggestion: the test now fails for two floors in one place, of which it saw only one |

Every other comment in the two files to sign was read against its code once more
after R1. Two said something wrong: the one above the second law left out that all
the new things are of one kind, and the model's list of used numbers doesn't keep
the latest first after Undo. Both are right now, so both files have new hashes. No
code in them changed. R2 covers the fixes after R1. The last ones, after R2, change
words and add that one check to the test, and have had no review of their own.

Of [PR #429][g-nl1-pr], which added NL1 and the comparison with its model.

| Round | Reviewed | Verdict | Fixed |
|---|---|---|---|
| R1 | `b8331103` | [PASS WITH FOLLOW-UPS][g-nl1-r1]: two Low, three suggestions | The Low: after 50 Undos the comparison took only 5 Redos, so a Redo that forgets steps went unnoticed. Now it takes all of them, twice, and does other things before an Undo and before a Redo. It notices the review's two faults and 14 more that the old test missed. And the law's page was wrong about two near floors of which one can't be edited. The suggestions: a comment in a file to sign says what the law says, the page and the package name the largest Fill, which has a test by hand now, and the page no longer says that you draw portals |

Every other comment in the two files to sign was read against its code once more
after R1. Two more said something wrong. The one above `in_order` said that
nothing is on top of something else, but floors at other heights may be. In the
model, the one above `is_side` named a second answer that it doesn't give. All
three are right now, so both files have new hashes. No code in them changed, and
what the kernel checks is the same byte for byte. The fixes after R1 have had no
review of their own.

## Open correspondence boundary

The two D2 comparisons match Rust against finite public projections of
the signed model: exact typed results, the open map, both maps' current
authored records and history availability, and the active revision's
map-qualified identity. They do not compare private retained frames,
inactive revision labels, or dispatch receipts, and do not establish
correspondence for other tapes. The [generated histories](#generated-histories)
compare the first two for many more tapes, still not for all.

The Shared18 tape contains no Wall Height call. The Disjoint tape uses
only valid typed heights and supplies the checked open map explicitly.
[Rust Wall Height takes an explicit map argument][typed], while D2's
subject uses its own open map. The Disjoint comparison assumes that
mapping at the typed boundary; it does not show how the editor supplies
the argument or establish actual editor routing.

The paired checks cover three typed histories. [#217][atomic-pr] checks the
result of replaying Redo in a separate Project fixture. In five logged runs,
the [native Apply pilot][native] observed a commit before the first frame
without the dialog. These runs do not show how the editor routes later history
commands or handles delayed or invalidated requests. The generated mixes
through the editor's routing show the first in memory, for Wall Height only:
not for brushes, the clipboard or other dialogs, and without the running
editor's window and frame order. Late answers to a removal are checked below
the UI, and that No, Escape and a click outside the question change no map and
keep Redo in [a desktop test][no-test]. Arbitrary input histories and
persistence remain open. [UW1][uw1] covers which version a save may replace.

[g-models]: ../../crates/editor-model/src/bend_histories.rs
[g-answers]: ../../verification/production-161/README.md
[g-mixed]: ../../crates/editor-model/tests/mixed_map_histories.rs
[g-mh1]: ../../crates/editor-model/tests/map_work/mod.rs
[g-mh1-answers]: ../../verification/map-work-161/README.md#the-model-and-the-real-code
[g-mh1-evidence]: evidence/2026-12-28-i161-map-work/README.md
[mh1]: ../../verification/map-work-161/laws/MH1.md
[id1]: ../../verification/given-numbers-161/laws/ID1.md
[nl1]: ../../verification/nothing-lost-161/laws/NL1.md
[g-nl1]: ../../crates/editor-model/tests/nothing_lost/mod.rs
[g-nl1-pointer]: ../../crates/editor-model/tests/nothing_lost/pointer.rs
[g-nl1-answers]: ../../verification/nothing-lost-161/README.md#the-model-and-the-real-code
[g-nl1-evidence]: evidence/2026-12-30-i161-nothing-lost/README.md
[id1-sign]: https://github.com/TrainerX493/BDRPG/pull/403#issuecomment-8209624406
[g-id1]: ../../crates/editor-model/tests/given_numbers/mod.rs
[g-id1-requests]: ../../crates/editor-model/tests/given_numbers/requests.rs
[g-id1-answers]: ../../verification/given-numbers-161/README.md#the-model-and-the-real-code
[g-id1-evidence]: evidence/2026-12-30-i161-given-numbers/README.md
[mh1-sign]: https://github.com/TrainerX493/BDRPG/pull/387#issuecomment-8202274461
[no-test]: ../../desktop/src/workspace/tests/selection.rs
[g-mh1-pr]: https://github.com/TrainerX493/BDRPG/pull/387
[g-mh1-r1]: https://github.com/TrainerX493/BDRPG/pull/387#issuecomment-8168265865
[g-mh1-r1b]: https://github.com/TrainerX493/BDRPG/pull/387#issuecomment-8202668986
[g-id1-pr]: https://github.com/TrainerX493/BDRPG/pull/403
[g-id1-r1]: https://github.com/TrainerX493/BDRPG/pull/403#issuecomment-8208547958
[g-id1-r2]: https://github.com/TrainerX493/BDRPG/pull/403#issuecomment-8209884232
[g-nl1-pr]: https://github.com/TrainerX493/BDRPG/pull/429
[g-nl1-r1]: https://github.com/TrainerX493/BDRPG/pull/429#issuecomment-8238147387
[g-batches]: ../../tests/edit_batches.rs
[g-routed]: ../../desktop/src/dialogs/wall_height/routed.rs
[g-evidence]: evidence/2026-12-25-i161-mixed-histories/README.md
[g-pr]: https://github.com/TrainerX493/BDRPG/pull/363
[g-r1]: https://github.com/TrainerX493/BDRPG/pull/363#issuecomment-8079192403
[g-r1b]: https://github.com/TrainerX493/BDRPG/pull/363#issuecomment-8083987385
[g-r1c]: https://github.com/TrainerX493/BDRPG/pull/363#issuecomment-8133186224
[g-r1d]: https://github.com/TrainerX493/BDRPG/pull/363#issuecomment-8133865295
[uw1]: ../../verification/unseen-work-163/README.md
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
