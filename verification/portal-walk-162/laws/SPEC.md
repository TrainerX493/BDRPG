# PW1: Ordinary Portal-to-Walk and an absent Portal

These laws quantify over one immutable pure Bend snapshot at a time, not
over an arbitrary editor map or path search. Its projection contains three
ordinary flat Tile Space records A, B and C and a single directed authored
Portal record. A is the occupied starting Tile Space. Tile Space IDs and
Transition IDs are differently typed full unsigned 64-bit words. Horizontal
sites represent the signed 32-bit cardinal grid; levels in this model are
labels, not physical heights.

The snapshot is admitted when the Tile Space IDs are pairwise distinct,
A is on a different level from B, B and C share a level and exactly one
cardinal side, and A is neither at nor cardinally adjacent to B or C.
The Portal's recorded endpoints must match A and B. The B/C edge must be
NoBoundary or Opening; Wall and Door are excluded, not treated as openings.
Other boundaries are outside the projection. The laws separately assume
standing at A, B and C, admissible Portal endpoints, a clear B-to-C Walk,
and ordinary play. They do not derive any of those six conditions.

**Ordinary handoff.** For every admitted snapshot with those givens, request
the exact authored Transition ID at A, then the directed Neighbor(B,C)
on the same snapshot. The whole modeled result is two ordered successes,
with the actual selected typed keys, complete link payloads and returned
states matching the independently authored expectation. The first is the
Portal A→B, with returned current B; the second is the Walk B→C, with
returned current C. The Walk consumes the actual Portal-returned state,
not a fresh state initialized to B or a state copied from an expectation.

**Absent full-width Portal.** For every admitted snapshot with those
givens and every full-width Transition ID structurally unequal to the
stored Portal's ID, a separate single request for that exact ID from A
reports MissingLink with the same typed request, no selected link payload,
and unchanged current A. This is not a third step after the handoff. The
inequality is between full typed ID values, not an observation from a
lookup or a comparison of just the low bits.

These are pure-model claims about this typed projection. They do not
establish geometry or standing/clearance, Portal sweeps, access policy,
arbitrary routes or additional movement rules, edits between snapshots,
production Rust correspondence, or editor input or behavior.
