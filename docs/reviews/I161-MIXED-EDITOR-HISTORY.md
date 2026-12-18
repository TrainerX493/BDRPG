# Wall Height and Start direction mixed history (#161)

The test uses an ordinary in-memory Session with an authored Start and an
untouched peer map. The two public typed edits both succeed: first changing
Wall Height, then changing Start direction. Public Undo twice and Redo twice
must restore the original distinct revision labels and these ordered states:

`3000/East → 3375/East → 3375/South → 3375/East → 3000/East → 3375/East → 3375/South`.

The expectations check the active map and Undo/Redo availability, the complete
authored records including the stable Start ID, and the direction readback at
every step. The peer’s authored data and history stay unchanged. This is a
mixed-command sequence, not another two-height history or a native control
test.

## Review and verification

- Common tested base `cb0ad31113676a1b61f48cdd72bab0b038223bb5`; exact test-only
  tree `9119d59fb3d6a378d7e5896f620c2c15e4546eec`.
- Author and independent Max reviewer ran the same locked/offline selector in
  different scratch builds: **1 passed, 7 filtered** in each. R1: **PASS**.
- Selector: `cargo test --locked --offline -p editor-model --lib height_cursor_readback_probe::wall_height_and_start_facing_keep_ordered_history -- --exact`.

No production changes. This finite public Session readback does not establish
native command dispatch, saved file behavior, arbitrary histories, or a Bend law.
