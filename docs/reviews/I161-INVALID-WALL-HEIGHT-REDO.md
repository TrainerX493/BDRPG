# Invalid Wall Height preserves Redo (#161)

This test adds a rejected-edit row to the existing in-memory Session readback
tests. Two authored maps each have a real, distinct Wall Height edit and then
Undo. The target has a separate earlier diagnostic. A typed 100,001 mm request
is above the documented upper bound and returns `InvalidDimensions`, rather
than succeeding or being classified as an unchanged height.

The test checks that both authored readbacks, active revision, Undo/Redo
availability, Unsaved, the prior diagnostic and the compiled/playability
readbacks remain unchanged by the invalid request. It then actually uses Redo
in each map and checks that the respective original revision label and
authored height return. The test does not access private history internals.

## Review and verification

- Exact local test base: `9fea002cee9bf4ec36af0cddfa5e9def925ffdc8`; tested
  test-only tree: `abcfc310fce4a03a977ef8fb3133eef7055ffb38`.
- Author and independent Max reviewer each ran the exact locked/offline test
  on separate builds: **1 passed, 6 filtered**. Independent R1: **PASS**,
  no findings. The change is test-only.
- Selector: `cargo test --locked --offline -p editor-model --lib height_cursor_readback_probe::wall_height_rejection_preserves_both_maps_redo -- --exact`.

This is one bounded observation at a typed Rust Session boundary. It does not
claim behavior at every height, native dialog routing, project persistence,
full history correspondence or a Bend proof. No production code or formal
declaration changed.
