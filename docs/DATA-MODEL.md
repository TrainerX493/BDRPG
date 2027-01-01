# Data model

Proposed logical records. Field names and serialization are provisional.

| Record | Fields and relationships |
|---|---|
| World | Schema version, maps and project snap configuration |
| Map | Stable ID, name, floor grouping, grid origin and scale, surfaces, boundaries and entities |
| Surface | Stable ID, outline or module placement, heading and discrete elevation index |
| Boundary | Stable ID, associated surface edges, open/wall/door kind |
| Anchor | Stable ID, owning map and surface, local position, optional facing |
| Transition | Source and destination anchors, walk/ramp/ladder/portal type, directionality and optional gate |
| Entity | Stable ID, surface or anchor reference, components such as displayable text |
| Derived graph | Nodes tied to surfaces or anchors, typed directed edges with provenance |
| Play state | Current anchor and heading, future state overrides and player discovery |

Use a separate floor grouping, surface ID and elevation index. Two surfaces can share horizontal coordinates at different heights, and layout grouping does not grant access between them. One stored whole level represents 0.25 m by default. Ordinary side-by-side floors whose authored heights differ by at most 0.7 on the native Elevation toolbar link through an Automatic Step, subject to boundaries and physical traversal. Larger direct gaps need an intermediate Tile Space or an authored transition.

Use exact integer subgrid endpoints and direction-specific displacement vectors for new corridors. A nominal compass label can use 32 ticks, clockwise from north. Its angle need not equal a segment’s actual slope. Design ordinary pieces as multiples of a permitted vector. See the [decision register](DESIGN-DECISIONS.md) for the candidate palette and alignment rules. Keep movement headings, free look and decorative rotation independent.

Define the coordinate convention, allowed heading domain, endpoint equivalence and tolerance before stabilizing the file format. Prefer exact comparisons for logical IDs, elevation and discrete headings. If angled endpoint matching uses geometric tolerances, report ambiguous matches and test threshold behavior. Keep straight segments, polylines, surface-constrained routes and explicit teleports available as path concepts. Spline-guided modules are deferred. Document the selected persisted representation and versioning before treating fixtures as stable files.

## Cardinal kernel implementation

`Dungeon` owns sparse cells keyed by a typed, map-local 64-bit floor/node ID, an occupancy index, boundaries, directed transitions, an optional starting node, an exact layout, dimensions and allocation state. Callers supply IDs when creating objects. `Allocations` records a committed high-water mark per namespace (nodes, boundaries, transitions; the layout keeps surfaces and anchors). A transaction may create fresh IDs in any order: each must lie above the mark committed before it and be created only once in it, even if the transaction deletes it again. Otherwise the create command fails with `Retired*`/`Unavailable*`. A successful transaction raises each mark to the largest ID it created, so IDs stay retired across deletion, undo branches, redo and reopen. `next_*_id` suggests the next fresh ID. A move preserves the floor ID and its explicit references. The native project allocates map IDs the same way.

New coordinates use a right-handed X/Z plan, east at +X and north at −Z. Cell (0,0) occupies [0,2] × [0,2] meters. Its center is (1,0,1) at level zero. One stored whole level is ten exact ticks. The configured `Dimensions.elevation_mm` is the physical distance represented by one whole level (250 mm by default), so each tick is one tenth of that distance. For a stored tick count `t` (the JSON integer `level_tenths`), [the metric conversion](../src/metrics.rs) gives the physical height as `t * elevation_mm / 10_000` meters, computing `t * elevation_mm` exactly in tenths of a millimeter first. Existing signed 16-bit whole levels retain their meaning. The checked in-memory range is −327680 through 327670 ticks; brushes use only −120 through 120. The [desktop display](../desktop/src/elevation.rs) uses `t / 100`, so those editable heights read −1.2 through 1.2. The `--elevation` argument and scripted output keep their original units (`t / 10`). For example, a 70-tick difference is 0.70 in the desktop, 7 in the legacy argument units, and 1.75 m at the default scale. Neither display nor guide spacing changes project data or physical heights. Matching X/Z at different levels yields distinct cells. One floor per (X,Z,level) is supported in this slice. The sparse domain can grow beyond the proposed 32 × 32 initial camera frame.

A canonical edge contains its sorted integer lattice endpoints and elevation. The endpoints use 64-bit coordinates so the outer edge of the last signed 32-bit cell remains representable. A wall, door or explicit opening on this edge has a separate stable ID. All walls use the same saved Boundary record and ID regardless of manual or automatic placement (#167). Painting from the opposite face updates the same boundary by ID. Side-by-side floors at different levels each keep their own edge, so the edge between them can hold one record per face; painting or clearing one face leaves the other face's record in force. `Open` converts the boundary to an `Opening` record that keeps its ID and preserves a deliberate gap against later Auto Wall placement; `ClearBoundary` removes the record and leaves the edge unassigned. Removing the last supporting floor removes the boundary. Moving a floor leaves a boundary attached to any surviving incident floor. The grouped vertical move used by native ordinary Floor paint (#124) also transfers a boundary to the new level with its live ID and kind when all its original incident floors move together. Retaining any old support leaves it at its old edge. Raw grouped moves still refuse conflicting destination sides. Ordinary Floor authoring first normalizes its whole batch: on each converging edge, a Door or Opening takes precedence over a Wall, otherwise keep the lowest Wall ID; remove only losing Walls by their original sides before the move. Two non-Walls, including same-kind different IDs, refuse atomically. Ordinary Move and primitive edit semantics are unchanged. A door's opening height counts from the highest floor joined through the door, whichever face holds the record ([compiled frame](ARCHITECTURE.md#geometry-physical-traversal-and-permission)). It is derived and never stored. An open doorway currently passes both ways. Stateful gates are deferred.

`Dimensions` (src/metrics.rs) centralizes authored sizes in integer millimeters: 2000 mm cell, 3000 × 200 mm walls centered on the boundary, 250 mm elevation increment, 1200 × 2200 mm doorway, 1650 mm eye and a 500 mm wide × 1800 mm tall body box. `SetDimensions` and loading both validate them: every length is at most 100 000 mm. `step_mm` (250 mm by default, at least 1 mm) stays in the saved format, but walking does not use it since a ramp never closes a step (owner, 2026-12-25). `Layout` (src/layout.rs) stores exact positions in subgrid units: `subdivisions` per cell (default 4, i.e. 0.5 m; even values only), custom rectangular surfaces and anchors. A cardinal floor implicitly owns a surface and anchor namespace under its node ID. Anchors are owned by one surface and carry an offset from its minimum corner, so moving a floor carries its anchors and deleting it removes them. Coincident positions never imply shared identity.

Neighbor link identity is the ordered pair of floor IDs. Explicit links occupy a separate typed ID space. The ordinary native compiler admits side-by-side floors both ways through an inclusive 70 exact elevation ticks (0.7 on the toolbar, 1750 mm at default dimensions). The explicit `compile_with_ordinary_step_mm` entry point accepts a selected physical graph limit for parameterized consumers and bounded comparisons; it does not change stored `Dimensions.step_mm`. The compiler uses no other step height limit, also where a floor is part of a ramp. Every such floor in a stacked column gets its own link and physical verdict. A wall on either face removes the link; otherwise a door on either face gates it (the lower face's door when both have one); otherwise it is a walk. An absent boundary stays absent on compile; the stored Auto Wall preference does not change the graph or produce solids. Authored portals can connect arbitrary endpoints. Each explicit record grants only its declared direction. Erase removes incident explicit transitions, invalidates an erased start and regenerates neighbor links.

Ordinary Floor paint and empty Fill plan automatic boundary edits over the complete final brush batch. For every newly related neighboring floor within the inclusive 70 ticks, including multiple near stacked floors, remove eligible Wall records on the associated faces regardless of the Auto Wall preference. An existing near relation does not itself trigger a join; if its face is shared with a newly related floor, that face may clear for the new relation, not the old pair alone. Unrelated or farther stacked faces, Doors and explicit Openings remain; a later Wall attachment must also prevent automatic removal. This structural join does not resolve an ambiguous finish or choose a route. Join removes a Wall, not creates an Opening. With Auto Wall on, write a new Wall using a fresh ID for each newly exposed missing side of a painted or moved floor, or a surviving neighbor newly exposed by Erase, a Fill that erases, Cut, Delete or relocation. Explicitly removed selection sides are never recreated by that removal; a boundary-only Cut/Delete synthesizes nothing. IDs are allocated in canonical edge order; no internal edge of the same batch or unrelated old gap is filled. Off creates no walls. Preference toggles are setting-only. The complete floor edit and its walls commit or refuse together and Undo/Redo as one edit. Direct floor and side editing remains restricted to editable elevations; indirect newly related/exposed neighboring sides can be outside that range. Exact repaint, Finish-only, primitive commands, record reconstruction, imports and Paste do not synthesize walls. Paste retains matching existing sides and skips a copied Wall at an existing Door or Opening with its original kind and ID; other differing kinds still refuse the whole placement.

The 32-index heading helper accepts exact indices 0–31 and normalizes signed rotations separately. Only indices divisible by four belong to the eight-direction trial. Each brush selects four. Workshop v1 uses 16 counterclockwise indices from east, converted as `(8 - 2 * old) mod 32` for orientation comparisons. Painted workshop v2/v3 also use the existing vector table. Their historical positions, brush snapping and unit scale keep their own interpretation. Native placement follows the [decision register](DESIGN-DECISIONS.md).

`MapRecords` exports authored rows in stable order. Each boundary is emitted once using its lowest-ID supporting floor and a side. Import can use either face and validates IDs, occupancy, endpoints and starts before exposing a map. Derived geometry, navigation, occupancy indexes and play state are reconstructed or transient.

## Native project format

A project is a directory. Its human-readable `project.json` holds the format marker `bendy-dungeon-project`, `project_version` 3, `last_map_id`, `maps` and optional `metadata`. Each map has an `id`, a `name`, `records` and optional `metadata`. [fixtures/project-v3.json](../fixtures/project-v3.json) pins the current format, including explicit Opening versus absence. The historical v2 fixture remains unchanged.

`records` is `MapRecords` ([src/records.rs](../src/records.rs)) as named JSON objects:

| Field | Content |
|---|---|
| `dimensions` | Every length in `Dimensions`, in millimeters |
| `exterior_walls` | Auto Wall preference for future floor painting and removal (Erase/Cut/Delete/relocation), not compile/load or Paste |
| `allocations` | The highest node, boundary and transition ID ever used, or null |
| `floors` | Pairs of a Tile Space ID and its `x`, `z` and `level_tenths` |
| `smooth_uphill` | Legacy requests to infer one uphill ramp, used only on connections without a painted finish |
| `boundaries` | One supporting floor, its side, and the boundary's ID and kind (`wall`, `door` or `opening`) |
| `transitions` | An ID, the Tile Spaces it leaves and reaches, and its kind (`portal`) |
| `start` | The Tile Space and the direction it faces, or null |
| `layout` | Subdivisions, custom surfaces and anchors with their highest IDs |
| `finishes` | Optional list of `[smaller floor ID, larger floor ID, "step" or "ramp"]` |

A finish belongs to one unordered pair of horizontally adjacent floors. Reject reversed, duplicate, missing, self and nonadjacent pairs. Omit an empty list so files without painted connections retain their spelling. The list stores intent only. Vertical moves retain the pair even when the floors become level or too far apart. Erasing or moving a floor horizontally drops its pairs. Copy and Cut take a finish only with both endpoints and paste binds it to the new IDs.

The editor always writes field names. The reader also takes a record as an array of its fields in this order, but other tools should write names.

`level_tenths` is a signed integer, never a float: −6 means −0.6 times the configured elevation increment and displays as −0.06. At the default dimensions 120 is 3 m and displays as 1.2. JSON IDs are exact unsigned 64-bit integers; readers must preserve their full precision. Neighbor links, walls, ramps and everything else derived is never saved.

Loading validates every map before returning a project. Only `metadata` and `finishes` may be absent. Unknown structural fields, duplicate IDs, missing owners and lengths or heights out of range fail the load. Unknown optional JSON belongs in the opaque `metadata` of the project or a map. Saving retains that payload, including out-of-range numeric literals.

Map IDs start at 1 and increase monotonically. Deleting a map retains the high-water mark in `last_map_id`. Exhaustion reports an error.

Projects from before #286 have `project_version` 1, which covered three map schemas, stair flights and editable copies. Version 2 used separate derived exterior walls. This build refuses both earlier versions by number, before reading maps, and changes nothing in their folder. There is no migration (owner decisions [#286](https://github.com/TrainerX493/BDRPG/issues/286) and [#167](https://github.com/TrainerX493/BDRPG/issues/167#issuecomment-8230870299)). Earlier builds still open their supported files and refuse version 3. A JSON-damaged file whose version cannot be read is unreadable, below. The Browser Workshop files are a separate format.

## Saving

Every save replaces one exact version of `project.json`, or creates the file where there was none. All of them go through [`replace`](../src/storage/binding.rs):

1. Open the folder and take an advisory lock on it. If another save holds the lock, this one is refused.
2. Compare the folder, the file and its exact bytes with the version this save may replace. If anything differs, nothing is written and the save reports [`SaveError::Changed`](../src/storage.rs).
3. Write the new file under a temporary name beside the old one, with the old one's permissions, and sync it.
4. Compare again. If nothing changed, rename the new file into place, sync the folder and release the lock. Where there was no file, the rename itself refuses one that has appeared since, and the save reports `Changed` as well.

That is Linux. Other systems take no lock, compare only the bytes (before writing the new file and again after) and always use a plain rename. This is conflict detection on a trusted local filesystem, not a lock against programs that ignore it. Between the final comparison and the rename, one can still change the file being replaced or move the folder. A file it creates in that instant is lost only where the rename can't refuse it: on other systems, and on Linux file systems without `RENAME_NOREPLACE`, such as NFS.

Each kind of save may replace something else:

- **Save:** the version the session opened or last saved. Only the project that opened or saved the file can use its [`Binding`](../src/storage/binding.rs).
- **Save As:** exactly what [`Found::look`](../src/project.rs) found in the folder: nothing, a project that opens, or a file this build cannot read. The editor asks before it replaces a project or an unreadable file. If the folder holds anything else by the time of the save, nothing is written, and the editor looks again and asks about what is there now. In the open project's own folder, Save As is a Save.
- **New project and `Project::create_new`:** nothing. A folder that already holds a `project.json` is refused, and `create_new` refuses any existing folder.
- **`Project::save`:** whatever project it finds, without asking. The editor doesn't use it.

Save As, New and `create_new` make the folder if its parent exists, sync it into that parent, and remove it again if the save fails, unless another program is saving there. No save replaces a manifest this build cannot read without a copy:

- One from an earlier version is refused outright.
- Any other, such as a truncated file or one with a broken record, is refused by every save but Save As, which names the file and the problem. The user can then choose to keep it: `Project::save_as` first publishes the exact bytes it is about to replace as `project.unreadable-N.json`, with the lowest free N starting at 1, and then saves. A taken name fails and the next number is tried, so recovery never replaces an earlier sidecar and concurrent recoveries never claim the same one. If the sidecar cannot be published and synced, the manifest is not replaced. A directory or symlink holding a sidecar name also stops the recovery. On Linux it needs a mounted `/proc`; without one, **Keep a copy and save** is refused and nothing is written.
- A manifest that is a symlink or another special file, or that cannot be opened, has no recovery.

A failed sync of a folder is a warning about a file that is already visible, not a failed save.
