# Authored four-way minimum moves across a fixed board (#162)

The test admits all 511 nonempty occupancy masks of an ordinary same-level
3×3 four-way board, with one Start at each occupied cell (2,304 Starts).
It has no authored or generated boundaries, custom surfaces, special links or
transitions. The fixture uses distinct full-width tile IDs.

Independently construct expected directed links and shortest logical
movement counts from the authored occupied cells, using one-unit cardinal
separation and integer shortest paths. The runtime comparison explores
using actual Preview moves: try authored destination IDs rather than
enumerating links obtained from the compiler, and observe the tile actually
committed after each accepted move. Compare exact compiled keys and payloads
as a separate check, and compare the smallest successful number of moves
(or absence of a route) to every occupied destination. Equivalently, this
compares the sets reachable in **at most k logical moves**, not routes of
exactly (k) moves or every path. The literal fork requires two moves around
the corner rather than one, the empty gap separates components, and the
isolated wing is itself walkable.

## Review and verification

- Exact local base `159e4a8280b166dac9c83742c830f5f3fe9a64fb`; exact tested
  tree `8f10a641ea1d74d433cbf77506e6333a3f5fc9f8`.
- Author and independent Max reviewer both ran the exact locked/offline
  focused selector in separate builds: **1 passed, 0 filtered** each.
  Independent R1: **PASS WITH FOLLOW-UPS** (one Low wording note; no blocking findings).
- Selector: `cargo test --locked --offline -p bdrpg --test flat_reachability ordinary_four_way_preview_matches_authored_minimum_moves -- --exact`.

Finite comparison for this current four-way fixture family only. This does
not rule out angled links in future modes, check continuous body support or
clearance, prove native input or permissions, or establish a Bend-to-Rust
refinement. No production behavior or law changed.

## Integration baseline and wording note

The integration baseline advanced to master `cf09081279521c5b3214f17982e7bf3f223721fd` after #193. The local receipts above retain their actual source base and the tested Rust file is unchanged. R1's Low note clarifies that minimum counts mean reachable in **at most k** logical moves, not exactly k or every route trace; the wording of the claim here uses that interpretation.
