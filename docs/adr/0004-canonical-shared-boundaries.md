# One logical boundary with independently configurable faces

A shared edge between **Cells** holds at most one **Canonical Boundary**, located by its sorted endpoints and **Elevation** and carrying its own **Persistent Identity**. Authoring from either side updates the same Boundary. Its **Boundary Faces** may differ in appearance (Master §5). Walls are centered on the canonical edge. A single record means connectivity, collision and cartography cannot disagree about whether two sides of the same wall exist.

## Considered Options

- **Separate opposing walls per cell side.** Rejected; the record preserves no rationale beyond Master §5's "shared logical boundary". (Inferred, not in the record: the two halves could diverge, and the edge would have two identities.)

## Consequences

Removing the last supporting **Floor** removes the Boundary. Moving a Floor leaves the Boundary attached to any surviving neighbour. An unassigned edge differs from an **Explicit Opening** (see [0016](0016-explicit-openings.md)).
