# BDRPG audit checklist

This is an audit vocabulary, not a replacement glossary or a new feature specification. Use the repository's canonical terminology, ADRs and actual approved milestones to determine NOW/LATER/EXCLUDED/UNSET. Phases listed below are guidance; the roadmap wins. Each bullet is an audit item: identify the mechanism and its test/evidence, not merely a matching symbol. Audit relevant entries only for a focused run; enumerate all for a full run, except the no-row Umbrella terms section at the end.

## Structure (`structure`)
- Construction Grid / Cell / Floor / Structural Component / Structural Tile — authoring coordinates and structural records remain distinct.
- Canonical Boundary and Boundary Face — opposite-side edits share identity; independent faces are possible where supported.
- Explicit Opening / Unassigned Boundary — explicit overrides survive generation, undo and reopen; absence is not an opening.
- Structural dimensions — one authoritative configurable unit system across geometry and traversal.
- Structural painting / Generated Boundary / Boundary Override / Structural Joint — brush operations, explicit overrides, valid joints, regeneration.
- Structural Module / Connector — compatible attachment, invalid replacement diagnostics and repair.
- Alignment Subgrid / Subgrid Position / Directional Segment — exact integer endpoints, allowed displacement multiples, mirrored/reversed/rotated behavior, no silent distortion (P4).
- Loop Closure / Alignment Piece — detect residual offset; suggest valid closure (P4).
- Nominal Heading / Geometric Direction / Displacement Vector — the compass label never determines endpoints; geometry follows the integer displacement vector; workshop headings stay compatibility fixtures (P4; Master §4).
- Guided Corner — predefined route around a direction change, configurable per module; never chooses a branch at an ambiguous intersection (Master §6; P3/P4).
- Doorway / Door — a doorway is an opening through a Canonical Boundary; a door is a separate state-bearing object whose geometry and permission change in order (doorways P1/P2, doors P6).

## Spatial model (`spatial`)
- Surface / Anchor ownership — independent identity at coincident coordinates, move/delete behavior and dangling-reference checks.
- Elevation / Elevation Increment / Supporting Surface / stacked surfaces — independent support and traversal at distinct heights, headroom.
- Surface rescaling — exact conversion or rejected edit without mutation.
- Authored Data / Derived Data — one authority, deterministic compilation and revision isolation.
- Unresolved Authoring — retain validly stored unfinished work, actionable diagnostics, block affected invalid routes or production export.
- Floor Group — organizational storey grouping, distinct from Surface, Layer and Elevation (P4).
- Authored Override — explicit replacement of generated or inherited data; survives regeneration and is visible as an override (P1+).
- Spatial Diagnostic — attached to the relevant elements, actionable, separates errors from advisories (P1+).

## Traversal (`traversal`)
- Navigation Graph / Navigation Node / Navigation Link — directed endpoint integrity; no accidental links from coordinate coincidence.
- Generated Link / Authored Link — derived links regenerate from structure; authored links survive regeneration and report vanished endpoints (P1/P3).
- Topological Validity / Physical Traversal Validity / Runtime Permission — distinct results with diagnostics.
- Collision Profile / Clearance — applicable body shape, continuous route checks and contact policy; endpoint checks for portals rather than a fictitious swept route.
- Automatic Step / Stair — supported paths, landing/headroom/obstruction, configured limits; abstract transitions distinguished.
- Portal — explicit transfer and endpoint validity, no implied physical route.
- Movement Mode (Discrete Movement / Guided Movement / Surface-Constrained Movement) / Traversal Profile / Capability / Logical Heading — the modes stay distinct; entity capabilities and heading.
- Movement intent and ambiguity — no unintended branch or corner cutting; blocked movement stays blocked.
- Logical Step / Traversal Path / distance / timing / path cost — independent quantities and intermediate interactions.
- Movement correspondence with the Browser Workshop — native/runtime and legacy workshop behavior agree where contracts match; differences explicitly recorded.
- Forced Movement / Ice Traversal / Directional Force / Force Assignment — first normal tile entered then stop; simultaneous conflicting forces forbidden on same support (P6).
- Traversal Interruption / Suspended Traversal — suspend, consume event once, revalidate and resume or terminate safely (P6).

## Identity and transactions (`identity`)
- Persistent Identity — distinguish namespaces; preserve identity across rename, move and migration.
- Identity Retirement — deletion and abandoned undo branches never recycle identity; rejected transaction consumes no ID; exhaustion safe.
- Transaction — atomic multi-edit validity, rejected edits unchanged, undo/redo meaningful operations and branch behavior.
- Compiled Map / Revision / Spatial Runtime / Traversal State / preview isolation — authored changes and runtime or debug state cannot silently mutate each other.

## Storage (`storage`)
- Versioned project and map records — independent versions, deterministic round trip, exact IDs, validation before exposure.
- Migration — fixed old/new fixtures, preserved IDs, recoverable backup, no silent incompatible semantics.
- Atomic save — preserve old valid manifest on failure, distinguish post-publication failure; document concurrency limits.
- Recovery — corrupt file and abandoned temporaries, backup fallback, portable filesystem behavior.
- Unknown metadata — opaque optional data retained; required unknown schema rejected or read-only.
- World, Map Folder, Map, Layer, Region — organization distinct from physical structure; connection dependencies (P8).
- Map Variant (Presentation Variant / State Variant / Structural Variant) — base/override semantics and conflicts for each kind (P8).
- Runtime Package — engine-independent export, dependencies, stable references and SDK loading (P8).
- Map Connection / Physical Alignment — authored cross-map relationships independent of shared coordinates; physical alignment validated where claimed (Master §12; P8).
- Map Instance — runtime occurrence of a Map with its own identity and Runtime State (P8).

## Editor (`editor`)
- Native window and pointer input — actual compositor and interaction evidence, not just a compiled probe.
- Maps / Outliner / tabs / layer controls — selection, visibility, editable versus read-only state, inactive resource costs (P2).
- Structural painting interaction — input precedence, stroke grouping, sample, erase, fill, Shift+left directional drawing, no essential numpad (P2/P4).
- Viewport — top-down/3D coordination, cursor zoom, standard view cycling, picking, overlays (P2+).
- Reference Overlay — comparison map alignment and opacity; cannot accidentally edit inactive map (P2+).
- Feedback and discoverability — invalid placement, blocked-route reasons, keyboard focus, scaling, readable controls.
- Exploration Preview / Debug Scenario — selected-anchor start, isolated flags, navigation/clearance overlays, explicit save operations (P3+).
- Detail Placement — independent of structural painting; does not change structure or traversal unless it declares so (Master §7; P2/P5).
- Cartography / Cartographic Discovery — map representation separate from render geometry and the navigation graph; discovery separate from visibility and permission (Master §5, §13; GLOSSARY; P5/P8).

## Assets and presentation (`assets`)
- Asset Workshop — GLB/glTF import, role/origin/material/collider/surface/connector setup, reimport identity (P5).
- Blender starter kit — documented units, axes, origins, export settings and reference dimensions (P5).
- Asset Definition / Asset Library / Prefab / Prefab Instance — pinned versions, local overrides, instance-local behavior, dependency validation (P5/P8).
- Render Geometry / Collision Geometry — separation, meaningful visual previews, no cosmetic change to traversal (P3+).
- Architectural Theme / Presentation Variant — consistent visual choices, materials, lighting and audio where in scope (P5/P8).

## Spatial behavior (`behavior`)
- Spatial Behavior: Trigger / Condition / Action / Response — typed references and deterministic execution (P6).
- Spatial Object / Spatial State / State Scope / State Persistence — correct object, prefab instance, map, region and world scope (P6/P8).
- Event Link / External Event — distinct from navigation/connector, game-specific integration without implementing RPG systems (P6).
- Doors and interaction — explicit/automatic interactions; geometry and permission change in correct order (P6).
- Event safety — cycle detection, bounded queues, reset/persistence semantics (P6).

## Camera (`camera`)
- Camera Rig / Movement Mode — independent configuration and heading (P7).
- Camera Heading — independent of the entity's Logical Heading (P7).
- Free Look / Camera Recenter — limits, recenter policy, blocked direction not redirected incorrectly (P7).
- Terrain-Aligned Camera — smooth slope pitch, stairs, separate up/down limits, no head bob (P7).
- Camera Region / Camera Rail / Camera Transition — surface/elevation-aware selection and deterministic precedence, reversible position-driven transitions (P7).
- Camera Obstruction — collision/fade semantics, actual recordings and matched views (P7).
- Camera State / Runtime State — temporary override and release, debug save explicit (P7).

## Verification and performance (`verification`)
- Regression coverage — fixed fixtures, independent oracles, named cases, fail-before/pass-after tests.
- Rust/Bend correspondence — actual checker version/verdict, proof scope, differential tests, no proof claim from source alone.
- Compile latency — same build/profile/fixture, repeated median/p95 and scaling; spatial-index equivalence including reported obstruction.
- History cost — mixed strokes, undo/redo latency and process memory, distinguish peak from retained memory.
- Viewport cost — measured frame time, render settings and GPU, matching capture state (P2+).
- Reproducibility — pinned toolchain, commands, lockfiles, CI and explicit environment blockers.
- Independent review — reviewer actually runs relevant tests; severity, evidence, fixes and fresh reinspection.
- Issue workflow — canonical issues, dependency graph, glossary and ADR consistency, closure only after review/integration.

## Umbrella terms (no rows)

These glossary terms name whole areas. They get no row of their own; the listed items grade them.

- Geometry / Traversal / Asset — Geometry through Render Geometry / Collision Geometry and Structural dimensions; Traversal through Topological Validity / Physical Traversal Validity / Runtime Permission and Traversal Path; Asset through Asset Workshop and Asset Definition / Asset Library / Prefab.
