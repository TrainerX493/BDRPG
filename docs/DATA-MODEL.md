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

Use a separate floor grouping, surface ID and elevation index. Two surfaces can share horizontal coordinates at different heights, and layout grouping does not grant access between them. The configurable default is 0.25 m per signed elevation index. Link elevation changes only through compatible transitions.

Use exact integer subgrid endpoints and direction-specific displacement vectors for new corridors. A nominal compass label can use 32 ticks, clockwise from north. Its angle need not equal a segment’s actual slope. Design ordinary pieces as multiples of a permitted vector. See the [decision register](DESIGN-DECISIONS.md) for the candidate palette and alignment rules. Keep movement headings, free look and decorative rotation independent.

Define the coordinate convention, allowed heading domain, endpoint equivalence and tolerance before stabilizing the file format. Prefer exact comparisons for logical IDs, elevation and discrete headings. If angled endpoint matching uses geometric tolerances, report ambiguous matches and test threshold behavior. Keep straight segments, polylines, surface-constrained routes and explicit teleports available as path concepts. Spline-guided modules are deferred. Document the selected persisted representation and versioning before treating fixtures as stable files.

## Cardinal kernel implementation

`Dungeon` owns sparse cells keyed by a typed, map-local 64-bit floor/node ID, an occupancy index, boundaries, directed transitions, an optional starting node, an exact layout, dimensions and allocation state. Callers supply IDs when creating objects. `Allocations` records a committed high-water mark per namespace (nodes, boundaries, transitions; the layout keeps surfaces and anchors). A create command rejects any ID at or below that mark with `Retired*`/`Unavailable*`, so IDs stay retired across deletion, undo branches, redo and reopen. `next_*_id` suggests the next fresh ID. A move preserves the floor ID and its explicit references. The native project allocates map IDs the same way.

New coordinates use a right-handed X/Z plan, east at +X and north at −Z. Cell (0,0) occupies [0,2] × [0,2] meters. Its center is (1,0,1) at level zero. Signed 16-bit levels scale by 0.25 meters. Matching X/Z at different levels yields distinct cells. One floor per (X,Z,level) is supported in this slice. The sparse domain can grow beyond the proposed 32 × 32 initial camera frame.

A canonical edge contains its sorted integer lattice endpoints and elevation. The endpoints use 64-bit coordinates so the outer edge of the last signed 32-bit cell remains representable. A wall, door or explicit opening on this edge has a separate stable ID. Painting from the opposite face updates the same boundary by ID. `Open` converts the boundary to an `Opening` record that keeps its ID and suppresses a generated exterior wall; `ClearBoundary` removes the record and leaves the edge unassigned. Removing the last supporting floor removes the boundary. Moving a floor leaves a boundary attached to any surviving incident floor. An open doorway currently passes both ways. Stateful gates are deferred.

`Dimensions` (src/metrics.rs) centralizes authored sizes in integer millimeters: 2000 mm cell, 3000 × 200 mm walls centered on the boundary, 250 mm elevation increment and step allowance, 1200 × 2200 mm doorway, 1650 mm eye, a 500 mm wide × 1800 mm tall body box and a 150 mm minimum stair tread. `SetDimensions` and loading both validate them: every length is at most 100 000 mm and the step allowance at least 1 mm. The stair limit is a constant applied when a map is compiled, not a stored field: at most 1024 risers per flight (`InvalidStairRun` beyond it). Changing it changes which stored flights derive. Compatibility change (#9): compile no longer limits risers per map, so every valid stored run derives its flight, including runs that used to report `StairBudgetExceeded`. Their treads are new solids and can obstruct other links and standing floors. Stored records are unchanged. `Layout` (src/layout.rs) stores exact positions in subgrid units: `subdivisions` per cell (default 4, i.e. 0.5 m; even values only), custom rectangular surfaces and anchors. A cardinal floor implicitly owns a surface and anchor namespace under its node ID. Anchors are owned by one surface and carry an offset from its minimum corner, so moving a floor carries its anchors and deleting it removes them. Coincident positions never imply shared identity.

Neighbor link identity is the ordered pair of floor IDs. Explicit links occupy a separate typed ID space. Cardinal neighbors link on the same level through open boundaries, openings and doors. Authored stairs require a level change. `SetStairRun` marks a stair for a derived physical flight; an unmarked stair stays an abstract transition that preview refuses. Authored portals can connect arbitrary endpoints. Each explicit record grants only its declared direction. Erase removes incident explicit transitions and stair-run marks, invalidates an erased start and regenerates neighbor links.

The 32-index heading helper accepts exact indices 0–31 and normalizes signed rotations separately. Only indices divisible by four belong to the eight-direction trial. Each brush selects four. Workshop v1 uses 16 counterclockwise indices from east, converted as `(8 - 2 * old) mod 32` for orientation comparisons. Painted workshop v2/v3 also use the existing vector table. Their historical positions, brush snapping and unit scale keep their own interpretation. Native placement follows the [decision register](DESIGN-DECISIONS.md).

`MapRecords` exports authored rows in stable order. Each boundary is emitted once using its lowest-ID supporting floor and a side. Import can use either face and validates IDs, occupancy, endpoints and starts before exposing a map. Generated geometry, navigation, occupancy indexes and play state are reconstructed or transient. Cardinal v2 adds a required `spatial` object (allocations, dimensions, exterior-wall flag, stair runs, layout records). A v1 payload has no `spatial` object and may not contain `opening` boundaries; it migrates to default dimensions, an empty layout and allocations derived from its IDs.

## Native project v1 with cardinal map v2

A project is a directory. Its human-readable `project.json` contains the format marker `bendy-dungeon-project`, `project_version`, `last_map_id` and `maps`. Each map has its own `id`, `name`, `cardinal_version` and `records`. The project version is 1. The writer emits cardinal version 2. The reader accepts cardinal v1 (without `spatial`) and v2 (with `spatial`) and rejects other combinations. Before the first save over a manifest that still contains a v1 map, the writer publishes the untouched original as `project.pre-v2.json` with create-only semantics. An existing backup with different bytes, or an unsupported destination version, aborts the save before replacement. IDs are preserved through migration.

Floor rows pair a node ID with integer x, z and level. Boundary rows identify one supporting floor, its side and the boundary's ID and kind. Transitions identify their source and destination by node ID. The optional start selects a floor. Loading validates every map before returning a project. Generated geometry, graph links and preview state are rebuilt. JSON IDs are exact unsigned 64-bit integers. Readers must preserve their full precision.

Map IDs start at 1 and increase monotonically. Deleting a map retains the high-water mark in `last_map_id`. Exhaustion reports an error. Unknown optional JSON belongs in the opaque `metadata` field on the project or a map. Saving retains that payload, including out-of-range numeric literals. Unknown structural fields and unsupported versions cause load failure. The native format and the browser workshop use separate readers.

The writer emits named JSON objects for the project, maps and structured records. The reader also accepts those records in Serde's positional field order and normalizes them to named objects on save. Use the named form for interchange and future migration fixtures. The independent [v1 sample](../fixtures/cardinal-project-v1.json) pins v1 wire spellings for a door, wall, stair and portal and is the migration fixture.
