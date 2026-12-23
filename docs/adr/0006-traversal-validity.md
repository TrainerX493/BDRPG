# Separate topology, physical validity and runtime permission

A **Traversal** is decided by three independent checks, in this order:

1. **Topological Validity**: the **Navigation Link** exists from the current node.
2. **Physical Traversal Validity**: the entity's **Collision Profile**, swept along the **Traversal Path**, clears every solid and is supported.
3. **Runtime Permission**: locks, flags and game **Capabilities** allow it.

The physical verdict is **Derived Data** of the compiled **Revision**. Permission comes from the running game and is never stored in the **Map**. Keeping the three apart means a locked door is never mistaken for a wall, a geometrically blocked walkway is never "fixed" by granting permission, and a game can explain why a move failed.

## Considered Options

- **Topology only.** This was the earlier kernel. A walk at 1 m crossed a lower 3 m wall (audit A02).
- **Folding permission into links.** Rejected; the [decision register](../DESIGN-DECISIONS.md) (Traversal) validates link existence, the physical route and runtime permission separately. (Inferred, not in the record: folding them together would let runtime state rewrite derived navigation and leak game rules into authored data.)

## Consequences

A **Portal** checks only the standing space at each end.

## Amendment, 2026-12-23 (#286)

This used to add that a stair was not walkable until its physical flight was derived. Stairs are [retired](../DESIGN-DECISIONS.md): every climb is a Walk between neighboring floors.
