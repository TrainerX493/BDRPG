# Finite two-map mixed-history reference (#161)

The new test compares a typed public in-memory Session with a separate
per-map reference frame tape and cursor. The authored seed and command
choices are inputs to the reference, not outputs from the implementation.

The cases cross two active maps, two kinds of armed future, three outcomes
for an intervening typed edit (changed, equal, refused), and two revisit
orders. That yields 24 deterministic episodes with 22 typed calls and 23
state readbacks each: 528 calls and 552 comparisons altogether. The test
checks per-map authored records and Start facing, active revision and map,
typed results, and both maps' Undo/Redo availability. A reference revision
symbol is bound to its observed per-map label once, including labels from
an abandoned branch; an Undo or Redo must restore the corresponding label.

The changed branch must replace only its target's future. Equal and refused
edits must preserve both. Real public history moves on both maps make these
cases stronger than flags alone and extend #189's linear case and #192's
specific mixed fork. The test compares one typed history projection, not
private history internals or session-global numeric labels.

## Review and verification

- Exact local base `159e4a8280b166dac9c83742c830f5f3fe9a64fb`; exact tested
  tree `b1d0aafdce97cbf2391742ba5c45ea97a08b39a1`.
- Author and independent Max reviewer both ran the exact locked/offline
  test in separate builds: **1 passed, 9 filtered** each. Independent
  R1: **PASS**.
- Selector: `cargo test --locked --offline -p editor-model --lib height_cursor_readback_probe::mixed_history::mixed_history_matches_reference_across_two_maps -- --exact`.

Countermodels for a wrong target or all-no-op dispatcher remain design
controls, not executed mutations. No production code was changed. These
cases do not characterize diagnostics, native input/authorization, saved
state, exhaustion at the history cap, arbitrary histories, or a Bend law.
