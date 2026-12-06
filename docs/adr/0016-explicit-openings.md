# An explicit opening is a boundary record, not an absent one

Opening an edge writes an **Explicit Opening**: a **Boundary Override** that keeps the edge's **Persistent Identity** and suppresses any **Generated Boundary**. Clearing an edge returns it to an **Unassigned Boundary**, where automatic generation may apply again. Absence and openness therefore mean different things, so authored overrides survive regeneration, undo and reload.

## Considered Options

- **Open = remove the boundary.** This was the earlier behavior (audit A08). It was rejected because a later exterior-wall regeneration silently closed the designer's opening, and the edge's identity was lost.

## Consequences

Cardinal v1 files cannot contain openings, and a v1 reader that finds one rejects the file.
