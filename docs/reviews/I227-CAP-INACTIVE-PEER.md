# #227 retained history at first eviction with an inactive peer

The [typed Session case](../../crates/editor-model/src/two_map_revision_order.rs)
`inactive_peer_keeps_both_redos_across_other_maps_first_eviction_and_fork`
starts two in-memory maps from independently specified authored frames. B
builds two pending Redos. A makes 51 distinct height changes while B is
inactive, undoes one, and forks. Both maps' exact authored frames and
ordered revision-label/snapshot pairs match expectations through the first
eviction and fork. Both B Redos then restore their expected frames in order
without altering A. Saved is clean at the pre-edit baseline and dirty during
the observed continuation; this is not a coordinated return-to-Saved case.

Author and independent reviewer each ran the single exact test on base
`72fdc6ab03718df1ebea9f7ff9bdec420cb11a2b`, runtime tree
`417e15b3946fd500ff49adafd8a2d5c57522b37f`: 1 passed, 0 failed, 17
filtered out in each guarded run.

A separate scratch observation control removed only B's observed Session
Redo labels immediately after A's fork. Project snapshots and production
logic were not changed. The same test failed as intended at
`B after A fork: Redo label count`: observed 0, expected 2.

This is one finite typed Rust history. It makes no native, input-routing,
authorization, formal-model correspondence, or general history claim.
