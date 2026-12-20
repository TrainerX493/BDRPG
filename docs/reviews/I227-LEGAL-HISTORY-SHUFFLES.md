# #227 legal two-map Edit, Undo and Redo shuffles

The [typed Session test](../../crates/editor-model/src/two_map_revision_order.rs)
`all_twenty_legal_two_map_history_shuffles_match_authored_frames`
enumerates all 20 orders of six actions that preserve each of two maps'
Edit → Undo → Redo order. The fixture opens a map only as needed between
actions. After each action and map switch it compares both maps against
independently built authored dungeons, ordered retained revision-label /
snapshot pairs, the active map and the shared revision mint count. It
checks empty pre-edit history. Labels for each schedule come from the
order of its first edits, not from observed history or a cross-schedule
equality assumption.

The project must report Saved exactly when both maps match their seeds
in this fixture. The test explicitly witnesses both cases for undoing A:
Saved when B also matches its seed, and unsaved when B remains edited.

The author and an independent reviewer each ran that single exact case
with pinned Rust 1.100.1: one passed, zero failed and 18 filtered out
in each run. The tested runtime tree was
`9a0c1d5fe9993e1506cdefbb371b5fadcba980d5` on base
`a187da4fd64166d22bd3951af8bec7e454f6ad9a`. Refreshing to
`1f50c0de5af48f5a155477d88d5d8e7cd187f736` leaves the exact
test patch and its production inputs unchanged; only the unrelated
kernel traversal test file and its review note differ between bases.

The reviewer separately checked a disposable control that reported dirty
state only for the active map, leaving the test and history operations
unchanged. The same exact test failed at
`schedule 000111, step 3, after Open: Saved`: switching to untouched A
incorrectly left B's unsaved edit out of the project status. No control
change is part of this patch.

This establishes finite typed Rust evidence: one valid height change
per map and its Undo and Redo, with two fixed authored seeds. It does
not establish general histories, native input routing, or a new signed
law. [#227](https://github.com/TrainerX493/BDRPG/issues/227) remains open.
