# Architecture

## Proposed ownership

| Area | Responsibility |
|---|---|
| Domain | Authored map records, stable IDs, edit commands, heading and elevation values, serialization |
| Compiler | Validate references and geometry, derive collision, cartography and navigation from a map revision |
| Editor | Brush tools, selection, inspector, diagnostics, map list and outliner |
| Playtest | Run movement against the compiled revision and hold temporary play state |
| Verification | Deterministic fixtures and a standalone Bend experiment |

Candidate Rust workspace crates are `world-core`, `world-editor` and `world-playtest`, with the compiler initially in core. Consider Bevy for rendering and runtime and egui for editor panels. Keep core independent of rendering, UI and Bend to allow headless tests. These are proposals. Choose compatible versions during the spike and record the versions used.

## Edit and runtime flow

Edit command → authored revision → compile and validate → shared map, geometry and graph revision → editor preview and playtest. Show diagnostics with affected IDs. Keep the last playable revision if a new edit cannot compile, and identify the displayed revision. Save authored data and rebuild derived artifacts on load.

The painted map preview and OBJ export share the plan's tile footprints and wall endpoints. In the mesh, the horizontal map axes become X and Z, with Y as height. The current preview uses one floor elevation. The design reference illustrates how independently elevated surfaces can extend this model. [Spatial model](bdrpg-visual-references/diagrams/spatial-model.svg)

Infer ordinary connections from adjacent compatible surfaces and open boundaries. The legacy passage workshop joins open ends by height. Native physical steps require a supported route and clearance within the configured automatic step allowance (default 0.25 m). Use the same join for geometry and navigation. Special transitions carry endpoints, direction and type. Doors control generated gated edges, walls block them, and overlaid surfaces retain separate identities. Ambiguous endpoint matches should produce diagnostics.

In painted maps, check for a wall straight ahead before resolving an angled continuation. A blocked step preserves the player’s position and facing. Manual turns work even when there is no exit in that direction. Commit logical movement at the transition boundary and interpolate presentation independently. Future stateful traversal should compose authored definitions with runtime state, including persistent modifications where applicable. Keep map reveal, visibility, collision and traversal independently expressible.

## Running implementation

The existing root Cargo package builds an rlib and a Wasm cdylib. The native library and the passage workshop share the compass conversion. `spatial` defines integer locations, `dungeon` owns authoritative records and commands, `records` is the checked interchange boundary, and `navigation` compiles a revision. This keeps the headless kernel usable by a game without a Bevy world, editor GUI or Bend installation.

Each ordered batch edits a private candidate. Identity, occupancy and reference checks run on insertion. Stair elevation rules run against the final candidate, allowing both endpoints to move in one transaction. History publishes successful changes and retains up to 50 undo revisions, following the workshop's stroke convention. Undo and redo restore geometry but merge allocation high-water marks forward, so an abandoned branch never reissues its IDs. A rejected or no-op batch preserves the redo branch.

Compilation copies the plan cells and builds boundary plan segments, metric solid blocks, directed links and physical traversal verdicts from the same records. A planned wall yields a full block. A door yields two jambs and a lintel. An opening keeps its plan segment but yields no blocks. Runtime preview borrows this immutable result and owns its current node. Regeneration cannot rewrite authored records or an existing player's compiled revision. Triangulation, collision queries, camera interpolation, and manual geometry overrides are future consumers. The browser painter still uses its own map compiler and persistence.


The native project writer in `src/storage.rs` accepts an encoder and stages its output in the destination directory. It syncs the completed file before renaming it. On Unix it also syncs the parent directory and reports a directory-sync error separately because the new file is already visible. Competing successful saves publish whole revisions in rename order. The native project codec uses this writer to publish the project manifest and all cardinal maps together. A create-only variant publishes the one-time `project.pre-v2.json` migration backup and the `project.unreadable-N.json` recovery sidecars by hard-linking the synced staging file. Where hard links are refused, as on FAT, Linux renames the staging file with `RENAME_NOREPLACE` instead; either way a local filesystem never replaces an existing backup or sidecar. The GUI save action is pending.

Opening a project requires a regular manifest. Unix opens the final component without following symlinks or waiting for a FIFO writer and verifies the opened file type. Saving accepts a regular file or a new path. Saving over a symlink or other special entry returns an error before replacement. Opening the real file path preserves the link. The current writer resolves its staging path by name, so a project directory moved during encoding can retain a staging file after the save reports failure.

### Geometry, physical traversal and permission

`navigation::compile` derives four independent results from one revision: plan boundaries with metric blocks, generated exterior walls, directed graph links, and a physical `Traversal` verdict per link. Graph links come only from authored records: an authored wall removes a neighbor link, doors and openings keep it, and transitions add explicit links. Derived geometry never adds or removes a link; it only produces the separate physical verdict. The physical check sweeps the configured body box (`Dimensions.body_width_mm` × `body_height_mm`) between foot points against every solid: authored wall and door blocks (two jambs and a lintel), generated exterior walls, cardinal and custom surface slabs, and derived stair treads. A walk link that crosses a lower wall, door lintel or overhead surface is reported as `Blocked(Obstruction)` with the authored or generated source. Floors whose standing volume is obstructed cannot start a preview. The sweep lives in a private collision module inside `navigation` (`src/navigation/collision.rs`). `compile` inserts every solid, indexes them once, and asks two questions: what obstructs a body standing at a point, and what obstructs a body following a route. The index buckets each solid, expanded by the body, into the boxes it overlaps, cell-sized squares across and bands of wall plus body height up, so a query evaluates only nearby solids; a solid spanning more than 64 squares is checked by every query, and a solid identical to an earlier one is dropped because it can never be reported. A test compares the index with a full scan on the reported obstruction, and the module's tests exercise only its interface. A blocked route reports the obstruction the body touches first along the path. Equally early contacts go to the solid inserted first: authored boundaries, then generated walls, surfaces and stair treads. Ties are the norm for a standing body and for a route that starts inside or against several solids, where every contact is at the start. Insertion order is therefore part of the contract: an index must report the same obstruction, not only the same verdict.

Stairs are abstract (`AbstractStair`) until `SetStairRun` enables a derived straight cardinal flight. A flight requires endpoints on one cardinal axis (same x or z, any distance) at different levels, at most `MAX_STAIR_RISERS` (1024) risers within the step allowance, and treads of at least the minimum depth; otherwise it reports `InvalidStairRun`. Nothing yet checks support under a flight spanning cells without floors. Automatic exterior walls are generated per level, so a flight between differently leveled neighbors with exterior walls enabled also needs explicit openings on both the lower and upper edges (R1 M4; tested and deferred). Its route and treads are exported in meters for presentation. Portals check only the standing volumes at each end.

`Preview::try_follow` checks, in order: link existence, origin, physical traversal, then a caller-supplied runtime permission closure. A rejection leaves the player in place. Runtime permission (locks, flags) therefore never substitutes for, or is masked by, the physical check.

Legacy passage files also admit exact endpoint joins at sharp turns. The painted workshop has its own shallow-bend and deliberate-turn rules. Porting passage data to the native editor requires a fixture for a 90° corner and a near-reversing join so the importer can diagnose conflicting geometry.
