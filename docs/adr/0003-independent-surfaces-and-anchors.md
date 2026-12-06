# Spatial coincidence does not imply identity or connectivity

**Surfaces** and **Anchors** carry their own **Persistent Identities**. Two Surfaces may share horizontal coordinates at different **Elevations** (a bridge over an underpass), and two Anchors may sit at the same position. Neither condition merges their identities or creates a **Navigation Link** between them (Master §4). Each Anchor is owned by exactly one Surface and is positioned relative to it, so moving a **Floor** carries its Anchors and deleting it removes them. Elevation changes are connected only through compatible links. Grouping content into a **Layer** or **Floor Group** never grants access.

## Considered Options

- **One walkable location per cell position** (the original cardinal subset). This is still a supported authoring primitive. Independent Surfaces and Anchors were versioned in alongside it rather than replacing it, and existing IDs were preserved on migration (audit A04).
