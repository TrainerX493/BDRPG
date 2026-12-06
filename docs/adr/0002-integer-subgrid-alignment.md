# Exact integer endpoint alignment for directional structures

Ordinary angled corridors are **Directional Segments**: whole-number multiples of permitted integer **Displacement Vectors** on a configurable **Alignment Subgrid** (default ¼ cell = 0.5 m). The candidate first-octant palette (4,0), (5,1), (5,2), (3,2), (4,4), reflected and rotated into 32 nominal directions, still has to be validated before it becomes the default. The Master requires exact endpoint snapping, exact loop-closure arithmetic, and formal laws for lattice membership, reversal, mirroring and rotation (§4, §14). Integer endpoints on a shared lattice make all of these exact comparisons. A **Nominal Heading** labels a segment for display and never determines its geometric endpoint.

## Considered Options

- **Equal-length exact-compass segments** (Initial Directive). Explicitly superseded for ordinary corridors by the approved Master (§4). The record preserves no further rationale. (Derived, not in the record: except on cardinal directions, equal-length segments at exact compass angles do not end on integer lattice points, so integer comparison could not meet the exactness requirements above.)
- **Eight-direction brush trial** (Browser Workshop, authored in 45° increments while preserving geometry saved by an earlier 22.5° prototype). Superseded for native construction. It is retained only as a compatibility fixture of the **Browser Workshop** (see [0015](0015-browser-workshop-compatibility-fixture.md)).
- **Unrestricted curved drawing.** Rejected. Only predefined rounded modules and specialized **Guided Movement** are allowed.

## Consequences

A shared subgrid does not guarantee that a route can close with one cardinal segment. The editor must detect residual offsets and offer explicit **Alignment Pieces** or connecting routes, and must never silently distort authored corridors.
