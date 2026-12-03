# Data model

Proposed logical records. Field names and serialization are provisional.

| Record | Fields and relationships |
|---|---|
| World | Schema version, maps and project snap configuration |
| Map | Stable ID, name, floor grouping, grid origin and scale, surfaces, boundaries and entities |
| Surface | Stable ID, outline or module placement, heading and discrete elevation index |
| Boundary | Stable ID, associated surface edges, open/wall/door kind |
| Anchor | Stable ID, owning map and surface, local position, optional facing |
| Transition | Source and destination anchors, walk/stair/ramp/ladder/portal type, directionality and optional gate |
| Entity | Stable ID, surface or anchor reference, components such as displayable text |
| Derived graph | Nodes tied to surfaces or anchors, typed directed edges with provenance |
| Play state | Current anchor and heading, future state overrides and player discovery |

Use a separate floor grouping, surface ID and elevation index. Two surfaces can share horizontal coordinates at different heights, and layout grouping does not grant access between them. Example prototype unit is 0.25 m per elevation index with signed values. Height scale is a proposal. Link elevation changes only through compatible transitions.

A candidate heading representation uses integers modulo 32, each worth 11.25°. In this proposed encoding the eight prototype headings would be four units apart. N, NNE, NE and E would be 0, 2, 4 and 8. Opposite adds 16. This encoding is a proposal and does not authorize the intermediate headings for construction. Keep building snap, movement heading, player turn increments, free look and decorative rotation separate.

Define the coordinate convention, allowed heading domain, endpoint equivalence and tolerance before stabilizing the file format. Prefer exact comparisons for logical IDs, elevation and discrete headings. If angled endpoint matching uses geometric tolerances, report ambiguous matches and test threshold behavior. Keep straight segments, polylines, surface-constrained routes and explicit teleports available as path concepts. Spline-guided modules are deferred. Document the selected persisted representation and versioning before treating fixtures as stable files.

## Cardinal kernel implementation

`Dungeon` owns sparse cells keyed by a typed, map-local 64-bit floor/node ID, an occupancy index, boundaries, directed transitions and an optional starting node. Callers supply IDs when creating objects in this slice. A move preserves the floor ID and its explicit references. The project allocator and on-disk schema are pending.

New coordinates use a right-handed X/Z plan, east at +X and north at −Z. Cell (0,0) occupies [0,2] × [0,2] meters. Its center is (1,0,1) at level zero. Signed 16-bit levels scale by 0.25 meters. Matching X/Z at different levels yields distinct cells. One floor per (X,Z,level) is supported in this slice. The sparse domain can grow beyond the proposed 32 × 32 initial camera frame.

A canonical edge contains its sorted integer lattice endpoints and elevation. The endpoints use 64-bit coordinates so the outer edge of the last signed 32-bit cell remains representable. A wall or door on this edge has a separate stable ID. Painting from the opposite face updates the same boundary by ID. Opening an edge removes its boundary. Removing the last supporting floor removes the boundary. Moving a floor leaves a boundary attached to any surviving incident floor. An open doorway currently passes both ways. Its 2 m wall segment has a 1.2 m wide, 2.2 m high opening. Stateful gates are deferred.

Neighbor link identity is the ordered pair of floor IDs. Explicit links occupy a separate typed ID space. Cardinal neighbors link on the same level through open boundaries and doors. Authored stairs require a level change. Authored portals can connect arbitrary endpoints. Each explicit record grants only its declared direction. Erase removes incident explicit transitions, invalidates an erased start and regenerates neighbor links.

The 32-index heading helper accepts exact indices 0–31 and normalizes signed rotations separately. Only indices divisible by four belong to the eight-direction trial. Each brush selects four. Workshop v1 uses 16 counterclockwise indices from east, converted as `(8 - 2 * old) mod 32` for orientation comparisons. Painted workshop v2/v3 also use the existing vector table. Their historical positions, brush snapping and unit scale keep their own interpretation. Denser authoring remains an open decision.

`MapRecords` exports authored rows in stable order. Each boundary is emitted once using its lowest-ID supporting floor and a side. Import can use either face and validates IDs, occupancy, endpoints and starts before exposing a map. Generated geometry, navigation, occupancy indexes and play state are reconstructed or transient. These records currently round-trip in memory.
