# Runtime geometry and companion spatial information are exported engine-independently

A **Runtime Package** exports GLB/glTF geometry together with documented companion spatial data: **Surfaces**, collision, the **Navigation Graph**, cameras, **Regions**, behavior definitions, **Event Links**, states, **Map Connections**, markers and **Cartography** (Master §13). A consuming game never needs the graphical editor, and it is not tied to Bevy. Single-map, selected-map, world and project exports handle their dependencies explicitly. A readable development export comes first.

## Considered Options

- **Engine-specific scene export only.** Rejected, because the editor must also serve future traditional dungeon RPGs on other engines (Master §1, §13). The Bevy integration comes first, and adapters for other engines come later.
