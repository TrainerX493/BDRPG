# BendyDungeonMaker — Master Development Directive

## 1. Mission

Act as the lead software architect, development coordinator, implementation engineer and final integration authority for BendyDungeonMaker.

Repository:

[TrainerX493/BDRPG](https://github.com/TrainerX493/BDRPG)

BendyDungeonMaker is a standalone, reusable 3D dungeon and world editor. It is intended initially for a cozy, non-combat exploration game, but must also support future traditional dungeon RPGs.

The editor must remain independent of any particular game's combat, inventory, quests, character progression, dialogue systems and other game-specific mechanics.

Build a durable world-authoring application, not a disposable prototype tied to one game.

## 2. Existing implementation

Do not assume this is an empty repository.

Begin by reading AGENTS.md, existing specifications, current development reports, research documentation, source code, test fixtures and visual references.

Inspect Git status and preserve existing user changes.

Establish what is actually implemented and working. Distinguish functional code from placeholders, incomplete systems and aspirational documentation.

Perform an architectural gap analysis against the requirements below.

Do not restart or rewrite working systems unnecessarily. Recommend a substantial replacement only when supported by concrete technical evidence and independent review.

The latest explicitly approved project decisions take precedence over earlier proposals.

## 3. Technology and architecture

Use Rust as the primary implementation language and Bend 2 for selected formally verified discrete structural operations.

Bevy and egui remain the preferred rendering and desktop UI stack. Investigate compatible versions and document any justified alternatives.

Keep the authoritative world model independent of transient ECS entities, GUI state and rendering state.

Separate the authoritative model, transactions, validation, geometry generation, navigation, asset pipeline, editor UI, runtime, serialization, compiler and verification responsibilities.

Use stable persistent identifiers, deterministic generated identities where practical, human-readable project files and versioned schemas.

The central architectural principle is:

The construction grid assists authoring. The navigation graph determines permitted movement. Geometry determines physical space. The camera determines presentation.

Do not conflate these responsibilities.

## 4. Spatial kernel

Use a cardinal construction grid with grid-assisted embedded navigation graphs, independent walkable surfaces and connected straight directional segments.

Initial configurable defaults:

- Construction cell: 2 × 2 meters.
- Standard corridor: one full construction cell.
- Optional narrow and wide corridor presets.
- Walls: 3 meters tall and 0.2 meters thick.
- Walls centered on canonical shared boundaries.
- Elevation increment: 0.25 meters.
- Ordinary native neighboring-floor links: admit a height difference of up to 0.70 inclusive on the Elevation toolbar (70 exact ticks, 1.75 meters at the default scale), replacing the original 0.25-meter allowance ([owner decisions, #126](DESIGN-DECISIONS.md)). This is only graph admission: boundaries, support and clearance still govern traversal; the stored `step_mm` has no effect on ordinary walking. See [elevation units](DATA-MODEL.md#cardinal-kernel-implementation).
- Player eye height: 1.65 meters.
- Right-handed coordinates, Y-up, north negative Z.
- Logical positions and discrete elevation represented exactly where practical.

Support overlapping walkable surfaces at different elevations.

### Directional construction correction

The original equal-length exact-compass approach has been superseded for ordinary directional corridor construction.

Use a configurable integer alignment subgrid, with a quarter-cell default of 0.5 meters.

Directional segments should be defined by permitted integer displacement vectors, with direction-specific base lengths and permitted length multiples.

A candidate first-octant palette is:

- (4,0)
- (5,1)
- (5,2)
- (3,2)
- (4,4)

Reflections and cardinal rotations produce a 32-direction palette with angles approximately corresponding to compass headings.

These are candidate rational slopes, not verified Wizardry geometry. Validate their practical behavior before finalizing the default palette.

Distinguish the actual geometric direction from the nominal compass direction displayed in the UI.

Provide alignment assistance, exact endpoint snapping, loop-closure suggestions and an optional strict full-cell alignment mode.

A shared subgrid does not guarantee that arbitrary routes can close using one cardinal segment. Detect residual offsets and offer explicit valid alignment segments or connecting routes.

Do not silently distort previously authored corridors.

Define how shorter alignment pieces and manual length overrides are represented without violating the ordinary snapped-vector rules.

Do not introduce unrestricted curved structural drawing. Predefined rounded-corner modules and specialized guided curved traversal are permitted.

## 5. Structural construction

Support ordinary Etrian Odyssey-style floor, wall, ceiling and door painting.

Allow automatic exterior wall placement and manual boundary overrides. Automatic and hand-painted walls are the same saved Wall record (#167).

A shared logical boundary may have independent visual faces.

Support automatic architectural joints, with manual overrides.

Provide reusable components, structural tiles, specialized modules and complete prefabs.

Modules may contain visual geometry, collision, surfaces, connectors, navigation anchors, cartography, placement restrictions and behavior definitions.

Connector mismatches should suggest appropriate transition pieces.

Allow incompatible module replacement as a marked unfinished authoring operation. Disconnect invalid navigation relationships safely and provide repair tools.

Support adjustable architecture dimensions and map- or region-specific ceiling settings.

Implement per-tile elevation first, with per-corner elevation later.

Support ramps, steps, stairs, bridges, underpasses and independently traversable overlapping surfaces.

Staircase movement can follow physical steps or use a smoothed trajectory, with smooth movement as the default.

## 6. Navigation and movement

Primary dungeon movement is traditional discrete graph-constrained DRPG movement.

Support ordinary traversal across permitted grid cells and designer-authored routes.

Use grid-to-grid diagonal movement where explicitly permitted, with appropriate collision and corner-cutting checks.

Ordinary turns are relative 90-degree turns. Angled or specialized corridors may automatically adjust logical heading.

Guided corner following is configurable per module. Do not automatically choose a branch at an ambiguous intersection.

Keep physical travel distance, animation duration, logical step cost and pathfinding cost separate.

Support adjustable movement speed, interpolation and a dedicated run input. Running increases speed without skipping logical steps or intermediate interactions.

Retain specialized guided routes and designated surface-constrained free movement for environments such as villages.

Camera perspective must not automatically determine the movement mode.

## 7. Editor workflow

Porymap is the primary interface and interaction reference.

Use a Maps/Outliner toggle, map tabs, task-specific workspaces, structural and asset palettes, property inspectors, layers, a top-down workspace and optional 3D viewport.

Retain the two-pass structure-first and free-form detailing workflow.

Adapt Porymap's familiar painting, sampling and shortcut conventions.

Required preferences:

- Left click and drag for ordinary painting.
- Shift + left click for directional corridor construction.
- Right click and drag for sampling.
- Middle mouse panning.
- Cursor-centered zoom.
- Configurable shortcuts.
- Numpad-independent 3D controls.
- Front, Side and Top view cycling button; start at Front if outside those standard views.
- Multiple map tabs.
- Read-only comparison overlays with adjustable alignment and opacity.
- No dedicated side-by-side map comparison requirement.
- Quick brush popup.
- Resizable and collapsible panels.

Provide cell, boundary and directional-segment painting; brush shapes; matching-tile and boundary-aware fill; selection filtering; copy, paste, rotation, mirroring and prefab tools.

Support individual, line, scatter and patterned object placement.

Each painting stroke or meaningful editing operation should be one coherent undo transaction.

Keep inactive map documents lightweight. Do not allocate full 3D rendering and simulation resources for every open map.

## 8. Asset pipeline

Blender is the primary external modeling tool.

Prioritize GLB/glTF importing and an Asset Workshop for configuring structural roles, origins, materials, collision, walkable surfaces, connectors, navigation and behaviors.

Support individual components, complete structural modules, room imports, prefabs and advanced full-map imports.

Editor-defined anchors come first. Blender-defined Empties and custom-property conventions may be supported subsequently.

Retain simple generated placeholder geometry.

Provide an approachable Blender starter kit, reference dimensions, sample models, beginner instructions and export presets.

Support simple automatically generated collision, simplified geometry and imported custom collision meshes.

Preserve persistent asset identities across compatible reimports.

Support architectural themes, deterministic visual variants, per-instance overrides and reusable asset libraries.

Visual appearance should remain independent of traversal behavior.

## 9. Environmental interactions

Implement configurable spatial behavior components using typed triggers, conditions, actions, states and responses.

Provide inspector-based authoring and visual event links inspired by Grimrock 2.

Distinguish structural connectors, navigation links and event links.

Support doors, switches, pressure plates, movable obstacles, conditional traversal, text, hidden passages, portals and other approved spatial behaviors incrementally.

Support explicit interaction, location-triggered interaction and automatic boundary interaction.

Prefab state should be instance-local by default.

Provide controlled event queues, deterministic ordering, cycle detection and execution limits.

Game-specific systems interact through external conditions, events, typed properties and capability interfaces.

Do not implement a general RPG gameplay engine.

### Forced movement

Ice and authored directional forces are distinct behaviors.

Ice preserves the incoming movement direction. Continue until obstructed or until entering the first normal tile. The player must enter and stop on that normal tile, not the last ice tile.

Wind, streams and conveyors impose an authored movement direction.

Prevent overlapping simultaneously applicable force behaviors on the same supporting surface.

Separate vertical surfaces and demonstrably mutually exclusive environmental states may have different forces.

Cutscenes, enemy encounters and other external events may suspend forced movement. Preserve the pending traversal context, wait for the event to resolve, revalidate the continuation and resume where valid.

Do not repeatedly trigger the same event merely because traversal resumes.

The editor must provide external interruption interfaces without implementing combat.

## 10. Camera system

Support independent camera and logical player headings.

Include first-person, terrain-aligned first-person, third-person follow, fixed, guided, orbit and overhead cameras.

Free-look modes:

- Disabled.
- Limited horizontal cone.
- Full 360-degree horizontal freedom.
- Independently configurable upward and downward pitch limits.

Default recentering is on release of look input.

Also support manual and movement-triggered recentering.

When movement-triggered recentering is active and total horizontal look range is at least 90 degrees, allow forward movement to snap the player's logical heading toward the viewed direction using the permitted local navigation headings.

Do not redirect movement into an unrelated passage when the player looks toward a blocked direction.

Provide configurable terrain-relative pitch following for slopes and stairs, using the facing-direction slope or appropriate authored traversal inclination.

Support smooth slope transitions, independent pitch limits and terrain-relative recentering.

No head bob.

Provide surface- and elevation-aware camera regions, position-driven transitions by default, distance and time transitions, event-driven camera control and independent camera rails.

Camera region overlaps are permitted with explicit priority and deterministic resolution.

Support camera collision, eligible-object fading and hybrid obstruction handling.

Provide configurable third-person orbit and player-model fading during perspective transitions.

## 11. Exploration preview and debugging

Use the same reusable spatial runtime intended for consuming games wherever practical.

Provide traditional remappable DRPG controls, running, free-look and interaction.

Include:

- Explore from selected navigation anchor.
- Temporary teleportation.
- Navigation, collision and heading overlays.
- Typed state and flag debugger.
- Capability overrides.
- Saved debug scenarios.
- Blocked-route explanations.
- Reachability and return-route analysis.
- Live camera tuning.

Camera debugger presets must include default forward, terrain-aligned, third-person follow, overhead and authored camera.

Allow saving adjusted cameras to existing rigs, new rigs, location anchors, region overrides and keyframes as appropriate.

Ordinary debug changes must not modify the authored project.

Explicitly saving camera configuration creates an undoable authoring transaction.

## 12. Project organization and storage

Separate the BendyDungeonMaker application repository from projects authored using it.

Support multiple worlds, folders, maps, layers, spatial regions and runtime map instances.

Support physically aligned maps and logical portal connections.

Provide presentation variants, spatial state variants and structural map variants using inherited base data and explicit overrides.

Support built-in, personal shared and project-local asset libraries.

Pin shared library versions by default, with optional live development mode.

Use human-readable directory-based projects and portable archive packaging.

Keep authoritative data distinct from generated caches, recovery snapshots and workspace preferences.

Use coordinated recoverable saving, autosave recovery, automatic snapshots and migration backups.

Track native schema, export, library, behavior and runtime versions separately.

Preserve unknown optional metadata and reject unsafe edits to unsupported required data.

## 13. Export and reusable runtime

Export engine-independent GLB/glTF geometry with documented companion spatial data.

Companion data includes surfaces, collision, navigation, cameras, regions, behavior definitions, event links, states, map connections, markers and cartography.

Support single-map, selected-map, world and project exports with explicit dependency handling.

Implement readable development export first.

Provide a reusable Rust spatial runtime and Bevy integration first, with other engine adapters later.

Support namespaced typed game-specific properties and optional schemas.

Provide on-demand map loading with optional preloading.

Plan headless validation, export, testing, migration and packaging tools.

Do not require the graphical editor to be present in the consuming game.

## 14. Formal verification

Bend 2 is a significant architectural requirement.

Investigate its actual proof system, supported operations and Rust interoperability. Do not confuse it with the original Bend parallel programming language.

Start with a small verified discrete reference model.

Maintain an explicit law catalog covering:

- Stable and unique identities.
- Reference integrity.
- Graph operation correctness and preservation.
- Canonical boundaries.
- Integer lattice membership.
- Valid displacement vectors.
- Reversal, mirroring and cardinal rotation.
- Exact loop-closure arithmetic.
- Connector ownership and compatibility.
- Surface references.
- Atomic transaction validity.
- Rejected-command immutability.
- Undo and redo.
- Instance-local state isolation.
- Typed events and actions.
- Exclusive force assignments.
- Forced movement suspension and resumption.
- Export reference integrity.

Do not weaken laws to make proof checking easier.

Do not claim Rust correctness solely because a separate Bend reference implementation has been verified.

Use differential tests and investigate stronger integration where feasible.

Distinguish formal proof, runtime validation, numerical geometry testing, integration testing and unverified assumptions.

If the Bend toolchain or integration is blocked, document the precise limitation and continue independent Rust work where safe.

## 15. Lead agent responsibilities

The lead agent owns:

- Architectural contracts and authoritative data model.
- Requirement reconciliation.
- Shared interfaces and transaction semantics.
- Dependency and schema decisions.
- Task decomposition.
- Subagent coordination.
- Cross-system integration.
- Final code acceptance.
- Documentation consistency.

Delegate bounded research, implementation, testing and specialist work when it provides a meaningful benefit.

Give every subagent explicit scope, owned files, interface contracts, acceptance criteria and reporting requirements.

Avoid overlapping foundational file ownership.

Do not delegate trivial work unnecessarily.

Do not allow subagents to independently replace major architectural decisions.

## 16. Mandatory independent review

Every coherent implementation task must receive an independent critical review before being considered complete.

Use a separate review subagent that did not implement the change.

For substantial UI or rendering changes, review actual screenshots or running behavior where available.

Review requirements:

- Functional correctness and edge cases.
- Compliance with approved specifications.
- Architectural quality.
- Code readability and maintainability.
- Unnecessary complexity and duplication.
- Data integrity and security.
- Performance and resource management.
- Test adequacy and regression coverage.
- Accuracy of formal verification claims.
- User experience and visual details.
- Constructive criticism and better alternatives.

The reviewer should challenge the implementation rather than merely summarize it.

Require findings to include severity, evidence, affected files or locations, consequences and suggested remediation.

Critical and high-severity findings block integration.

Medium findings require correction or explicit documented justification for deferral.

Low findings and suggestions should be evaluated proportionately.

After corrections, have the reviewer verify that the issues have been resolved.

Use additional specialist review where necessary, especially for formal proofs, foundational spatial mathematics and significant visual changes.

The main agent remains responsible for resolving disagreements and final acceptance.

If genuine subagent functionality is unavailable, disclose the limitation. Never claim an independent review that did not occur.

## 17. Development process

For each implementation task:

1. Read applicable specifications.
2. Define scope and acceptance criteria.
3. Identify dependencies and ownership.
4. Decide whether to delegate.
5. Implement a coherent change.
6. Execute relevant tests and verification.
7. Obtain independent review.
8. Resolve findings.
9. Re-run relevant checks.
10. Obtain review of corrections.
11. Update documentation.
12. Record a recoverable development checkpoint.

Avoid unnecessary rewrites, speculative abstractions and large unreviewed changes.

Do not install system-wide packages or perform destructive repository operations without permission.

Never fabricate compilation results, test results, proof results, screenshots or runtime behavior.

## 18. Implementation roadmap

Reconcile the roadmap with the actual existing repository before proceeding.

Suggested milestone sequence:

P0: Repository audit, toolchain feasibility and documentation consolidation.

P1: Authoritative spatial kernel, exact coordinates, graph invariants, transactions, serialization and initial Bend verification.

P2: Porymap-inspired editor shell, map documents, structural painting and undo/redo.

P3: Generated geometry, navigation and functional first-person exploration.

P4: Integer-subgrid directional architecture, alignment assistance, elevation and overlapping surfaces.

P5: Imported assets, structural modules, Asset Workshop, themes and prefabs.

P6: Environmental states, event links, doors, portals, forced movement and debugging.

P7: Advanced camera authoring, terrain alignment, perspective transitions and live capture.

P8: Project libraries, variants, recovery, runtime export and reusable SDK.

P9: Advanced modules, optimization, packaging and additional engine adapters.

These are dependency-oriented milestones, not a requirement to complete every feature in one session.

Preserve working functionality and adjust sequencing based on the actual implementation.

## 19. References

Retain the existing research and visual references.

Primary game inspirations:

- Etrian Odyssey I through V, Nexus, Untold and Untold 2.
- Wizardry: Tale of the Forsaken Land.
- Pokémon Generations V and VI.
- Labyrinth of Refrain: Coven of Dusk.
- Labyrinth of Galleria: The Moon Society.

Primary editor inspirations:

- Porymap.
- Legend of Grimrock 2 Dungeon Editor.
- Grid Cartographer.
- Dungeon Craft.
- Pokémon DS Map Studio.
- CTRMap.
- Cosmic Forge.
- Editor Strikes Back.
- Return to Chaos.
- Bt Builder.
- Epoch Mapper.

Use these as design references, not a requirement to duplicate proprietary implementations or assets.

Preserve source attribution and distinguish observed gameplay behavior from verified internal technical details.

## 20. Immediate execution directive

Begin with an independent repository and architecture audit.

Have a separate review subagent assess the existing implementation against the approved requirements.

Consolidate the updated specifications into repository documentation, explicitly marking superseded decisions.

Establish the mandatory review policy in AGENTS.md or the appropriate referenced instruction files.

Identify the earliest incomplete foundational milestone.

Proceed with implementation where technically feasible.

Do not stop at another purely conceptual planning document. Produce measurable progress toward a working application.

At the end of each development checkpoint, report implemented functionality, changed files, tests and proof checks actually executed, independent review findings, corrections, remaining limitations, technical decisions and the next concrete implementation task.

Build BendyDungeonMaker incrementally, correctly and with independent scrutiny.
