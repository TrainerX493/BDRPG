# Authoritative authored data is distinct from compiled artifacts

The authoritative world model holds only **Authored Data**. It is plain Rust data, independent of Bevy ECS entities, GUI state, rendering state and the Bend toolchain (Master §3, §12). Every authored change is an ordered **Transaction** that either produces a new **Revision** or is rejected with no effect. **Generated Boundaries**, collision geometry, the **Navigation Graph**, **Traversal** verdicts and any caches are **Derived Data**, compiled from one Revision into a **Compiled Map**. They are never saved as authority, and they are rebuilt on load. Exploration consumes an immutable Compiled Map, so regeneration can never rewrite authored records or move an entity that is mid-exploration. Undo and redo restore whole Revisions, one for each stroke or meaningful edit.

## Considered Options

- **ECS components as the source of truth.** Not adopted, because consuming games and headless tools must work without the editor (Master §13). It would also tie validation and persistence to transient engine state.

## Consequences

Undo currently keeps up to 50 whole-map snapshots per **Map**. That cost is measured and tracked as audit A09, not decided.
