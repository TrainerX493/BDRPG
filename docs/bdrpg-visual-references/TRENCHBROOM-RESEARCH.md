# TrenchBroom: editor interaction research for BDRPG

**Research note · December 2026 · Proposal, not an approved specification or implementation claim.**

## Executive summary

Use three primary editor references: Porymap for fast grid painting and map management; TrenchBroom for direct spatial manipulation and inspection; Legend of Grimrock 2 for dungeon assembly and playtesting. Keep Pokémon DS Map Studio as a secondary reference for 3D tile assembly, terrain and model imports. This is a proposed reference hierarchy, not a removal of previously approved functionality or a change to the Master Development Directive.

TrenchBroom is a cross-platform Quake-family level editor with 2D/3D editing, snapping, selection, brush manipulation, groups, materials and live diagnostics. Its interaction design is valuable, but its brush-solid model is not BDRPG's authoritative spatial model. Adopt the interaction patterns, not its data representation or engine assumptions.

## Findings and proposed adaptations

The feature names below refer to sections of the [TrenchBroom 2026.2 reference manual](https://trenchbroom.github.io/manual/latest/) and the [official repository](https://github.com/TrenchBroom/TrenchBroom). Milestones are suggested entry points; existing requirements and owner decisions take precedence.

| TrenchBroom feature | BDRPG adaptation | Suggested milestone |
|---|---|---|
| Configurable one-to-four viewport layout; cycle views; maximize/restore focused viewport | Start with a single plan; add synchronized perspective and orthographic views, active-view maximize/restore, frame selection and orientation indicators. Preserve existing Front → Side → Top cycling and no-numpad controls. | P2/P3; additional panes when justified |
| Selection drilling through overlapping geometry | Cycle candidate authored elements beneath the pointer; show identity, elevation and type. Combine with selection filters, Outliner synchronization and hide/lock/ghost controls. | P2 for plan selection; P4 for richer overlapping surfaces |
| Object movement with grid snapping, axis/plane constraints and visual guides | Edit authored positions using allowed lattice coordinates, dimensions and connector alignment. Show candidate positions and residual offsets before committing. | P2 cardinal operations; P3/P4 spatial transforms |
| Face extrusion, edge/vertex editing, clipping and brush shaping | Drag structural parameters: corridor endpoint, wall extent, floor height, ramp slope or permitted corner shape. Preview derived geometry and diagnostics. Avoid unrestricted editing of generated meshes. | P4; general modeling optional in Asset Workshop |
| Selection by spatial relationship and grouping | Basic rectangle selection, copy/paste, rotation/mirror of supported cardinal structures. Expand to component/module selection as the model grows. | P2/P4, not dependent on prefab libraries |
| Live issue browser with filtering, selection and contextual fixes | Spatial Diagnostics panel linked to map markers and inspector. Focus offending IDs; display obstruction, invalid references, alignment and clearance. Offer explicit transactional repair when a safe rule exists. | P2 onward |
| Repetition of recent commands | Lightweight repeat operation for duplication, translation and rotation. Each repetition allocates fresh IDs and validates normally; reset history of repeatable actions when the selection changes or on explicit reset. | P4/P5 if useful |
| Linked groups and protected entity properties | Visual workflow for synchronized prefab instances, identifying linked siblings and protecting instance overrides. BDRPG retains authoritative versioned definitions, stable IDs, explicit overrides and detach. | P5 |
| Material browser, face editing, sampling, replacement and UV tools | Assign materials to authored surfaces; sample and replace materials; preserve texture alignment across adjacent structure. Theme changes must not change traversal or collision. | P5 |
| Filtering, hiding, isolation, locking, groups and layers | Non-destructive visibility and selection controls; ghost neighboring elevations; isolate a selection; hide ceilings for interior inspection. Keep editor visibility independent from runtime state. | P2/P4 overlays; full authored layer management when needed |
| Spatial entity link visualization with direct/transitive filtering | Separate structural connector, navigation and event overlays. Highlight selected source/target and optional reachable event relationships; avoid confusing event edges with walkable routes. | P2 navigation diagnostics; P6 event links |
| Compile/launch tools and inspection-friendly viewport | Fast generated geometry preview and return from Exploration Preview to the same editing context. Add diagnostics and neutral materials independent of final environment art. | P3 |

### Non-negotiable boundaries

- BDRPG remains Y-up, X/Z horizontal; TrenchBroom's Z-up coordinates are not adopted. Keep the approved integer alignment subgrid and elevation increments.
- UI input proposes authored Edit commands. Transactions validate and commit; compile derives render/collision/navigation; preview consumes immutable compiled revisions. Do not turn generated mesh edits into a second authoritative model.
- Keep topological validity, physical traversal, runtime permission and visual presentation separate. A hidden wall remains an obstruction unless an explicit authored/runtime rule changes it.
- Respect canonical boundaries, independent surfaces and anchors, stable identities, undo/redo, exact directional vectors and non-destructive alignment assistance. Repairs require preview/consent where applicable and must be undoable. Do not silently stretch structures or delete authored data to make a diagnostic disappear.
- TrenchBroom's linked-group synchronization is not a reason to replace BDRPG's prefab definition/instance design. Its unlimited undo does not override the approved BDRPG history budget.
- TrenchBroom is GPLv3+; this note proposes independently implemented interaction ideas, not source copying. Check licenses and attribution before reuse.

## Visual reference collection

Extend `docs/bdrpg-visual-references/` using the existing gallery/index and attribution conventions. Prefer operation-specific images over generic finished-map screenshots. Suggested manual subjects: window and pane layouts; maximize/restore; selection drilling; movement guides; axis constraints; snap/rotate handles; extrusion; vertex/edge selection; clipping; linked-group highlighting; hide/lock/isolate; issue browser and fixes; material browser, UV alignment and sampling; direct/transitive entity links; neutral developer-texture blockouts and cutaways.

For BDRPG WIP environments, use readable wall/floor/ceiling materials, subtle scale markings, neutral lighting, clear openings and optional diagnostic overlays. Retain a distinction between untextured blockout, structural-kit/material preview and finished environment. Capture the same original fixture/viewpoint at multiple stages once those features exist. Keep external screenshots and concept mockups separate from actual Z-Stack implementation evidence. Index source, feature, lesson, limitations, milestone and usage rights. Do not imply third-party images are assets we can ship.

## Reference hierarchy

| Role | Reference | Reason |
|---|---|---|
| Primary | [Porymap](https://huderlem.github.io/porymap/manual/navigation.html) | Map organization, tile painting, sampling, brush tools, collision/elevation visualization |
| Primary | [TrenchBroom](https://trenchbroom.github.io/manual/latest/) | Direct manipulation, spatial selection, multi-view editing, inspection, material workflows |
| Primary | [Legend of Grimrock 2 editor](https://www.grimrock.net/modding/) | Dungeon-specific authoring, modular environments, level management, puzzles and playtesting; not its combat systems |
| Secondary | [Pokémon DS Map Studio](https://github.com/Trifindo/Pokemon-DS-Map-Studio) | Tilemap-like assembly of 3D models, terrain and collision tools, imported 3D tiles; a useful hybrid workflow example, not a fourth general UI authority |
| Secondary | CTRMap, Blender and other existing technical references | Camera volumes, asset production and specialized workflows |

Retain Pokémon Gen V/VI, Etrian Odyssey, Wizardry: Tale of the Forsaken Land, Refrain and Galleria as game/environment references. Demoting DS Map Studio does not demote the Pokémon games or remove any approved feature. DS Map Studio's hybrid 2D-to-3D workflow is particularly relevant when generated structural geometry and imported modular kits meet (P3/P5). Consult it then instead of loading its documentation for every editor task.

## Technical lead: Bevy integration

[bevy_trenchbroom](https://github.com/Noxmore/bevy_trenchbroom) and its [manual](https://docs.rs/bevy_trenchbroom/latest/bevy_trenchbroom/manual/index.html) describe loading Quake-family MAP/BSP data and generating FGD entity definitions from registered Rust types. Research opportunities include convex brush hull conversion, materials and typed entity schemas. A future importer could expose geometry for BDRPG authoring, but would still require surface/anchor authoring, spatial validation, identity handling and explicit unit/axis conversion. Verify version compatibility and licensing before proposing a dependency. No import adapter or required dependency is recommended for P2.

## Immediate manager action

Read this note rather than repeating the research. Use it to refine issue #28 where relevant (especially selection, diagnostics and basic manipulation). Do not hold up P2 for advanced 3D tools or collecting every reference. Apply existing Z-Stack demo/review rules for unresolved choices. Record approved changes in the appropriate specification or issue; avoid mass ticket creation or reopening settled decisions. Keep this note as research, not a new binding specification.

## Sources and verification scope

- [TrenchBroom official manual, 2026.2](https://trenchbroom.github.io/manual/latest/): view layout, selection, brush editing, materials, groups, layers, entity properties, command repetition, issue browser.
- [TrenchBroom source repository](https://github.com/TrenchBroom/TrenchBroom).
- [Porymap tile editing](https://huderlem.github.io/porymap/manual/editing-map-tiles.html) and [collision/elevation](https://huderlem.github.io/porymap/manual/editing-map-collisions.html).
- Grimrock 2 [modding guides](https://www.grimrock.net/modding/), [levels/export](https://www.grimrock.net/modding/levels-and-exporting/) and [outdoor environments](https://www.grimrock.net/modding/outdoor-environments-and-water/).
- [DS Map Studio source](https://github.com/Trifindo/Pokemon-DS-Map-Studio) and [feature listing](https://projectpokemon.org/home/files/file/4237-pokemon-ds-map-studio/).
- [bevy_trenchbroom documentation](https://docs.rs/bevy_trenchbroom/latest/bevy_trenchbroom/).

Research is documentation-based. No editors were executed, no source implementation audit was performed, and no Bevy compatibility test was run. All proposed BDRPG features/milestone placements remain subject to existing owner approval and implementation verification.
