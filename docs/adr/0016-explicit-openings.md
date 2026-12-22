# An explicit opening is a boundary record, not an absent one

Opening an edge writes an **Explicit Opening**: a **Boundary Override** that keeps the edge's **Persistent Identity** and suppresses any **Generated Boundary**. The kernel operation `ClearBoundary` returns an edge to an **Unassigned Boundary**, where automatic generation may apply again. The editor's **Clear** brush uses `Open`, so it preserves an intentional gap rather than leaving the edge unassigned. Absence and openness therefore mean different things, so authored overrides survive regeneration, undo and reload.

## Considered Options

- **Open = remove the boundary.** This was the earlier behavior (audit A08). Audit A08 replaced it with an explicit opening record so that absence and openness differ. (Inferred, not observed: with removal, a later exterior-wall regeneration could close the designer's opening, and the edge's identity would be lost.)

## Consequences

Cardinal v1 files cannot contain openings, and a v1 reader that finds one rejects the file.
