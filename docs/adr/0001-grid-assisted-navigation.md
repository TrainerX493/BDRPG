# Construction grid and navigation graph are independent

The **Construction Grid** assists authoring, the **Navigation Graph** determines permitted movement, and geometry determines physical space (Master §3). Painting a **Cell** does not by itself permit movement: ordinary **Generated Links** come from adjacent compatible **Floors** and the authored **Canonical Boundaries** between them, while vertical and noncardinal movement uses explicit **Authored Links**. Designated surface-constrained regions are a later extension: a separate **Movement Mode** in designated areas (S1; decision register; glossary). How they relate to the **Navigation Graph** is not yet decided.

## Considered Options

- **Other exploration models.** The planning record accepted "Option B, a grid-assisted navigation graph" (S1), restricting dungeon movement to valid links, with designated surface-constrained movement as a separate mode. The other options and the reasons for rejecting them were not preserved.

## Consequences

Geometry never adds or removes a **Navigation Link**. It produces only a separate physical verdict (see [0006](0006-traversal-validity.md)).
