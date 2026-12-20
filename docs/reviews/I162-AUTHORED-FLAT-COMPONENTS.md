# Reciprocal walks from two authored Starts in a flat map (#162)

The fixture contains eight ordinary flat tiles on today's four-way grid:
a six-tile fork with two multi-link arms, and a two-tile wing separated by an
authored empty cell. It has no wall geometry or special transitions. Literal
expected component memberships and walk orders come from the authored
coordinates, not the compiled link set used by the report.

With Start in each component, the test compares the exact reachable,
unreachable, and no-return sets. One real Preview from that Start follows the
expected directed walks without resetting, visits both fork arms or both wing
tiles, and returns. From the correct floor nearest either side of the gap, a
direct unavailable link returns `MissingLink` and leaves the actor in place.

## Review and verification

- Exact local base `4a36cea6dcd3bbb2961eefde8ab45b89970b1a1f`; exact tested
  tree `863f89fb8a142fa682357a04e4940b3006a8ed25`.
- Author and independent Max reviewer each ran the exact locked/offline test
  on separate builds: **1 passed, 13 filtered**. Independent R1: **PASS**.
- Selector: `cargo test --locked --offline -p bdrpg --test reachability authored_flat_fork_and_separate_wing_have_reciprocal_walks -- --exact`.

This checks observed component membership and these committed walks. It does
not establish the complete adjacency graph within either component, route
geometry in general, any restriction on future angled links, or a Bend-to-Rust
correspondence. No production or native changes.

## Integration baseline

After the independent #192 history test merged, the integration baseline is
master `8d0ae5613592852cfae7aee803034a70c33cd2f8`. The local receipts above
retain the actual original test base. This note does not change the tested
fixture or the scope of the current four-way grid.
