# A mixed editor history fork preserves the peer map's Redo (#161)

The new test uses the public in-memory Session on two authored maps. In the
target map it moves Start from #7 to #9, changes #9's requested direction, and
undoes the direction edit. The peer has its own genuine Start-direction edit
waiting in Redo. A new typed Wall Height edit forks the target history. The
test checks that the new branch preserves Start #9 and its still-current
direction and that the abandoned target direction is no longer reachable
through Redo.

The test actually Redoes the peer's earlier edit and checks its original
revision and direction. It then uses real target Undo/Redo to restore the
earlier Start identity, revisit the retained Start move, and replay only the
replacement height. Expected snapshots are built from the authored seed and
literal intended field changes; revision labels are compared to the originally
observed labels, not inferred from their numeric difference. This checks more
than the linear two-edit sequence in #189 and the height-only branch tests.

## Review and verification

- Exact local base `4a36cea6dcd3bbb2961eefde8ab45b89970b1a1f`; exact tested
  tree `01ec8898ecef586ad1f64226ff67dd3e423dd7a9`.
- Author and independent Max reviewer each ran the named locked/offline test
  in a separate build: **1 passed, 8 filtered**. Independent R1: **PASS**.
- Selector: `cargo test --locked --offline -p editor-model --lib height_cursor_readback_probe::wall_height_fork_replaces_only_its_maps_start_facing_future -- --exact`.

One finite typed history trace. No production changes, native dialog or input
claim, persistence, arbitrary-history correspondence, or Bend proof.
