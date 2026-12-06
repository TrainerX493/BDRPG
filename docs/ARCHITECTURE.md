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

Each ordered batch edits a private candidate. Identity, occupancy and reference checks run on insertion. Stair elevation rules run against the final candidate, allowing both endpoints to move in one transaction. History publishes successful changes and retains up to 50 undo revisions, following the workshop's stroke convention. A rejected or no-op batch preserves the redo branch.

Compilation copies the plan cells and builds boundary plan segments, metric solid blocks and directed links from the same records. A planned wall yields a full block. A door yields two jambs and a lintel. Runtime preview borrows this immutable result and owns its current node. Regeneration cannot rewrite authored records or an existing player's compiled revision. Triangulation, collision queries, camera interpolation, and manual geometry overrides are future consumers. The browser painter still uses its own map compiler and persistence.


The native project writer in `src/storage.rs` accepts an encoder and stages its output in the destination directory. It syncs the completed file before renaming it. On Unix it also syncs the parent directory and reports a directory-sync error separately because the new file is already visible. Competing successful saves publish whole revisions in rename order. The native project codec uses this writer to publish the project manifest and all cardinal maps together. The GUI save action is pending.

Opening a project requires a regular manifest. Unix opens the final component without following symlinks or waiting for a FIFO writer and verifies the opened file type. Saving accepts a regular file or a new path. Saving over a symlink or other special entry returns an error before replacement. Opening the real file path preserves the link. The current writer resolves its staging path by name, so a project directory moved during encoding can retain a staging file after the save reports failure.

### Geometry and navigation across elevations

The compiler derives cardinal links using boundaries at the walking surface's level. Vertical wall volumes can extend into another level. With floors at (0,0,0), (0,0,4) and (1,0,4), a wall on the first floor's east edge spans y=0 to 3 m. The upper pair at y=1 m currently has a walk link through that wall. Before collision-aware 3D preview, define how the compiler diagnoses insufficient clearance and which authored changes resolve it. Preserve the independent surface identities and use the same fixture in plan, geometry and traversal checks.

Legacy passage files also admit exact endpoint joins at sharp turns. The painted workshop has its own shallow-bend and deliberate-turn rules. Porting passage data to the native editor requires a fixture for a 90° corner and a near-reversing join so the importer can diagnose conflicting geometry.
