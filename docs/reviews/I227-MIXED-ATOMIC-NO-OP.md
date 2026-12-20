# #227 mixed atomic no-op at the typed Session boundary

The exact case `tests::mixed_net_zero_batch_preserves_revision_saved_and_redo`
is in [the editor-model Session unit tests](../../crates/editor-model/src/lib.rs).
It uses the internal typed commit seam, not a public batch API. Ordinary setup
commits and Undo establish a Saved-equivalent frame with both Undo and Redo.
One batch changes Wall Height and Start Facing and restores both without
allocating anything.

Author and independent reviewer each ran the exact case against base
`2fde84fd6e264ef986ae908bfc79e2e9582cf75b`, tested tree
`66147bd80ca47093ca634874efc86ccfedce1b18`: one passed, none failed,
16 filtered out in each run. The batch returned unchanged. The case checked
the exact authored dungeon and next Tile Space ID, current and last revisions,
ordered Undo and Redo labels, history availability, and Saved state. A real
Redo restored the independently expected 3,860 mm future frame and its
original revision.

In a separate scratch control, omitting only the Start Facing restoration
left a net change. The same case failed as intended at the unchanged-outcome
assertion: observed `Ok(true)`, expected `Ok(false)`. The tested patch was not
changed by that control.

This is one finite in-memory Rust observation. It does not observe intermediate
effects within the batch or establish public API, editor UI or routing, a
formal proof, or general history correspondence.
