# BendyDungeonMaker (BDRPG)

BendyDungeonMaker is a standalone dungeon and world-layout editor for first-person exploration games and dungeon RPGs. Draw rooms and passages, connect floors at different heights, inspect the resulting 3D architecture and walk through your dungeon without leaving the editor.

It takes inspiration from the exploration of **Etrian Odyssey** and **Wizardry: Tale of the Forsaken Land**, and the editing workflows of **Legend of Grimrock 2**, **Porymap** and **TrenchBroom**. It is intended to be reusable across games, independent of combat and other game-specific systems.

**Early alpha:** the native editor is available as a source build on Linux. Cardinal dungeon construction, generated geometry and playable first-person exploration work today. Angled architecture, asset authoring and advanced world tools are still in development. The current native build reads project format v3 only; older native versions are refused, not migrated. Keep important projects backed up as the format evolves. The earlier browser Workshop is a separate prototype.

[Try it](#try-it) · [Feature overview](#feature-overview) · [Editor controls](docs/UI.md#native-editor) · [Roadmap](docs/ROADMAP.md)

## Try it

Clone the repository with Git. The [pinned toolchain and setup guide](docs/development/TOOLCHAIN-SETUP.md) explains the Rust/Cargo installation, C linker and other prerequisites.

```sh
git clone https://github.com/TrainerX493/BDRPG.git
cd BDRPG
```

### Explore Lantern Abbey in the native editor

Use a Linux graphical session (Wayland or X11) with Bevy's Linux system dependencies installed as described in the setup guide. From the repository root:

```sh
mkdir -p target &&
cargo run --locked --example demo_project -- target/lantern-abbey &&
cargo run --release --locked --manifest-path desktop/Cargo.toml -- target/lantern-abbey
```

Choose a different folder in both Cargo commands if the sample already exists; the generator will not overwrite an existing project. The first release build takes time. See [developer setup](docs/development/WORKFLOW.md#developer-setup) for the guarded build command used in development.

In the editor, choose **View → Frame map**. Set paint Elevation to **0.4** (1 m) to target the raised central chamber; return to **0** for its lower floors. The visible band can include both heights. Choose **Play** in Preview and walk up the ramp toward the middle of the abbey. To try authoring, stop the walk and choose a brush in **Pencil** mode.

### Play the browser workshop

**Earlier prototype:** you can also try the original, standalone Passage Workshop. With Python 3 and the pinned Rust toolchain including its Wasm target:

```sh
python3 editor/build.py
```

Open `target/Passage Workshop.html` in a browser. It works offline and offers its own room and diagonal brushes, playtest and exports. Its files and movement conventions are separate from the native editor; diagonal painting in this prototype does not mean native directional construction is available. [More on the browser Workshop](#browser-workshop-details).

## Feature overview

These categories follow the ten development phases. **Available** means usable today, **In development** means some capabilities have shipped, and **Planned** identifies future work. These labels describe feature availability rather than formal milestone acceptance.

| Category | Phase | Status | What you can do |
| --- | --- | --- | --- |
| [Dungeon editing](#dungeon-editing) | P2 | Available | Paint rooms, walls and doors; select, transform and organize maps. |
| [3D geometry and exploration](#3d-geometry-and-exploration) | P3 | In development | Walk the dungeon in the docked Preview, inspect geometry and check routes. |
| [Directional architecture and elevation](#directional-architecture-and-elevation) | P4 | In development | Build at different heights, connect steps and ramps, compare maps and inspect overlapping surfaces. |
| [Assets and structural modules](#assets-and-structural-modules) | P5 | Planned | Import assets, build reusable modules, create prefabs and apply themes. |
| [Environmental interactions](#environmental-interactions) | P6 | Planned | Author environmental states, events and interactions. |
| [Camera and presentation](#camera-and-presentation) | P7 | Planned | Author camera regions, viewpoints and perspective transitions. |
| [Project libraries and runtime export](#project-libraries-and-runtime-export) | P8 | Planned | Reuse project content, manage variants and export to a runtime or SDK. |
| [Advanced modules and distribution](#advanced-modules-and-distribution) | P9 | Planned | Expand construction modules, optimize and package the editor and runtime. |
| [Technical feasibility](#technical-feasibility) | P0 | Complete | Established the prototype and toolchain; Bend research continues. |
| [Spatial kernel and persistence](#spatial-kernel-and-persistence) | P1 | Complete | Authoritative spatial model, transactional edits and native storage. |

## Dungeon editing

*P2 · Available*

Build a dungeon on a top-down construction grid. The workspace has a Map List and Outliner, Brushes, a canvas, and docked Preview, Inspector and Diagnostics panels.

- **Pencil** paints floors, walls and individually placed doors, with freehand, line, rectangle and fill tools as appropriate. **Pointer** inspects objects and cycles through overlapping targets. **Move** pans without editing the map.
- Hold the right mouse button for the radial marking menu, drag toward a brush and release to select it. A short right-click inspects the target. With **Auto Wall**, newly exposed eligible sides receive ordinary saved Walls which can be edited like hand-painted Walls.
- Select a rectangular region, copy or cut it, then place a transformed copy in the same or another map. Short right-click during paste placement rotates it; mirroring is also available.
- Switch between maps, undo and redo structural changes, inspect authored objects and save or reopen a native project. Customize shortcuts and resize or collapse panels.

![Seven-sector native marking menu with the Pencil, Pointer and Move modes visible](docs/showcase/radial-marking-menu.png)

*Development capture: the radial marking menu and diagnostics in a test map; the workspace continues to evolve.*

[Editor controls](docs/UI.md#native-editor) · [Shortcuts](docs/UI.md#shortcuts) · [Selection and clipboard](docs/UI.md#select-copy-and-paste)

## 3D geometry and exploration

*P3 · In development; playable Preview and read-only Geometry available*

Walk through generated dungeon geometry in the editor. Preview uses the compiled map to check navigation, surface support and collision.

- Choose **Play** at Start or **Play here** from an inspected Tile Space. Use W/S or Up/Down to move, A/D or Left/Right to turn, Q/E to strafe, and hold Shift to run. Pause, resume and stop without leaving the editor.
- Drag in the picture to look around, adjust camera height, and inspect the objects that block movement.
- Edit a map while walking. **Reload** validates the player's position against the new revision rather than mixing revisions.
- With Preview stopped, open **Geometry** for Front, Side, Top and fixed isometric inspection. Pan, zoom, fit the map or frame supported selected objects.
- Use Diagnostics to inspect spatial problems and analyze reachability and return routes from Start under the supported route assumptions.

![Lantern Abbey's map with the player's position and the docked first-person view of its raised chamber](docs/showcase/lantern-abbey-preview.png)

*Development capture: Lantern Abbey during a scripted native tour. The interface and rendering have changed since this recording.*

**Not yet supported:** Preview follows ordinary unambiguous cardinal connections and does not follow portals or play maps containing independent custom surfaces. Geometry is a read-only inspection view, not a general-purpose 3D modeler. Broader 3D inspection and ceiling construction remain planned.

[Walk the map](docs/UI.md#walk-the-map) · [Inspect the geometry](docs/UI.md#inspect-the-geometry) · [Find a map problem](docs/UI.md#find-a-map-problem)

## Directional architecture and elevation

*P4 · In development; elevation and comparison tools available*

Build beyond a single flat level. Authored elevations remain exact; whole-number visibility bands organize Map View without rounding the stored heights.

- Paint exact floor elevations and connect adjacent floors with steps or ramps, subject to traversal constraints. Paint just the connection with **Finish only**, or edit one existing rise in the Inspector when the connection is unambiguous and the selected and active elevations are editable.
- Inspect separate Tile Spaces occupying the same horizontal cell at different heights. [Culvert Crossing](#walk-under-a-bridge-and-back-over-it) demonstrates walking beneath a bridge and returning over its deck.
- Compare another map as a read-only overlay, with adjustable opacity, X/Z offsets, vertical alignment and elevation filtering. To try it, generate the Strata sample with `cargo run --locked --example strata_project -- target/strata` (using a new directory), open it in the native editor and follow the [comparison guide](docs/UI.md#compare-two-maps).
- Inspect independent custom surface footprints and their exact identities in Map View, Outliner and Geometry. General custom surface authoring remains unfinished.

![Shaded blue comparison overlay aligning a second dungeon floor with the active Strata map](docs/showcase/strata-comparison.png)

*Development capture: the read-only Strata reference, in an earlier interface and elevation display. Reference geometry is not part of the active map.*

![Isometric Geometry showing an inspected independent custom surface highlighted in amber](docs/showcase/selected-custom-surface-iso.png)

*Development capture: selecting the exact authored surface in an inspection fixture; no playable traversal is implied.*

**Still planned:** native integer-subgrid directional construction, exact angled endpoints, loop alignment, angled geometry and playable directional movement. The provisional direction palette has been tested, but native angled corridor authoring and traversal are not yet a supported workflow.

[Compare two maps](docs/UI.md#compare-two-maps) · [Long-term direction](docs/MASTER-DEVELOPMENT-DIRECTIVE.md#18-implementation-roadmap)

## Assets and structural modules

*P5 · Planned*

Create reusable construction kits and turn blockout architecture into themed environments.

- Import compatible 3D assets through the planned Blender/glTF workflow.
- Configure connector-aware walls, corners, doors and other modules in the Asset Workshop.
- Apply materials and themes independently of spatial layout, create prefabs and brush patterns, sample cells or regions, and place decoration without making presentation geometry authoritative for movement.

## Environmental interactions

*P6 · Planned; basic structural doors already exist*

- Configure environmental states, doors, portals, triggers and event relationships.
- Add text markers and interaction-driven environmental storytelling.
- Create forces and movement effects such as ice, wind and flowing water; inspect state changes and traversal consequences.

## Camera and presentation

*P7 · Planned; basic exploration camera already exists*

- Author camera regions, viewpoints, free-look limits and terrain-aware pitch.
- Configure reversible position-driven camera transitions, including first-person exploration and third-person interaction framing.
- Preview and capture the resulting camera behavior in the editor.

## Project libraries and runtime export

*P8 · Planned; native project saving already exists*

- Organize shared project libraries, presentation variants and authored state variants.
- Expand recovery and content-management workflows.
- Export engine-independent geometry and companion spatial data, and support a reusable runtime/SDK.

## Advanced modules and distribution

*P9 · Planned*

Expand the construction library with specialized curved or spiral architecture modules and improve performance and distribution as the editor matures. Additional engine adapters and packaging are later goals.

## Technical foundations

### Technical feasibility

*P0 · Complete; Bend research continues*

The project uses Rust and a native Bevy/egui desktop application. Bend 2 is used to develop independent mathematical specifications and checked laws for important spatial and editor behaviors. Built-in Bend integration is deferred.

[Formal verification](docs/FORMAL-VERIFICATION.md) · [Verification strategy](docs/VERIFICATION-STRATEGY.md)

### Spatial kernel and persistence

*P1 · Complete; additional verification and deferred work continue*

Authored spatial records, stable identities and transactions are the source of truth. Geometry and navigation are derived from those records, and camera presentation does not determine spatial validity.

The native project codec stores authored maps. Independent Bend model proofs and Rust correspondence tests cover selected authoring, traversal and persistence contracts. They do **not** establish a universal proof of the production Rust application.

[Architecture](docs/ARCHITECTURE.md) · [Data model](docs/DATA-MODEL.md) · [Glossary](GLOSSARY.md) · [Production correspondence](docs/reviews/I97-PRODUCTION-CORRESPONDENCE.md)

## Samples and development tools

### Record a first-person walk

<details>
<summary>Lantern Abbey: scripted native tour</summary>

Use a Linux graphical session, Python 3.9+ and FFmpeg with libx264. From the repository root, use new sample and output directories:

```sh
mkdir -p .evidence &&
cargo run --release --locked --example demo_project -- .evidence/abbey &&
cargo build --release --locked --manifest-path desktop/Cargo.toml &&
python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-a
```

Open `.evidence/take-a/tour.mp4`. The gold marker pauses at a closed game door, passes through on the second attempt, walks up the ramp and stops where there is no link. This is a scripted recording of the compiled map and first-person dock, not interactive Play. See the [capture guide](docs/agents/z-stack.md#scripted-motion).

</details>

### Walk under a bridge and back over it

<details>
<summary>Culvert Crossing: route, clearance and recording</summary>

The culvert floor (#35) and bridge deck (#135) occupy one horizontal cell at different heights. The deck reads 1.2 in the editor (3 m above the culvert floor).

```sh
mkdir -p target && cargo run --locked --example bridge_project -- target/culvert-crossing
cargo run --locked --example walk -- project target/culvert-crossing 1 32 33 34 35 36 37 38 39 157 119 118 117 116 115 125 135 145 155
```

The route passes beneath the bridge, climbs two 0.6 Elevation ramp sections and crosses back over the same cell. Use a new folder if the project already exists.

To [record the route](#record-a-first-person-walk), use the generated Culvert Crossing project and a new output directory:

```sh
mkdir -p .evidence &&
cargo build --release --locked --manifest-path desktop/Cargo.toml &&
python3 tools/record-tour.py target/culvert-crossing fixtures/bridge-tour.json .evidence/bridge-take
```

Open `.evidence/bridge-take/tour.mp4`. The walk starts at #31 and ends at #155. [The bridge route tests](tests/bridge_route.rs) check route, clearance and persistence.

</details>

### Run the Rust spatial kernel

<details>
<summary>Headless fixtures and project round trip</summary>

After fetching the pinned Cargo dependencies:

```sh
cargo test --workspace --locked --offline
cargo run --locked --example walk -- cardinal 20 30 40
cargo run --locked --example walk -- archive 2 4 5 1
mkdir -p target && cargo run --locked --example walk -- create target/sample-dungeon
cargo run --locked --example walk -- project target/sample-dungeon 2 2 4 5 1
```

Archive starts at node 1. Its door leads to 2 and its one-way shortcut leads from 5 to 1. Asking for `archive 5` at the start reports a blocked route. The create command requires an unused directory and writes `project.json` with both fixtures. See [fixtures](fixtures).

</details>

### Browser Workshop details

<details>
<summary>Earlier prototype: painting, passage construction and mesh export</summary>

Open `target/Passage Workshop.html` after [building the browser Workshop](#play-the-browser-workshop). This section describes its historical controls, not the native editor.

Use Floor to paint a passage, Wall to draw boundaries, Marker to leave a note and **Smart Draw** to fill a rectangular room. Press G between strokes to choose diagonal or cardinal painting. In Playtest, W/S moves forward or back, A/D turns 90° and G changes the facing set. Forward follows an open, unambiguous shallow bend. The original Workshop files keep their authored positions when imported.

#### 3D preview and mesh export

Open **3D preview** below the painted map, drag View angle, and choose **Export 3D mesh (.obj)** to export separate floor and wall objects. This mesh uses one floor level, one world unit per square and walls 1.5 units high.

#### Passage construction

Select **Lantern Galleries**, choose Playtest and walk from the entry hall to the lookout. In Edit map, select Lantern walk and set its elevation to 0 for a level entry, 1 for steps or 2 to block the entry under the prototype's step limit. Set width and length in tiles, change heading, extend from a free exit or undo a layout change. Export the active map before closing; import its JSON file to resume editing in the Workshop.

</details>

## Build from source

Rust, Cargo and Python 3 build the offline Workshop; its automated browser tests also use Node.js. The native editor requires the additional Linux system packages described in the [setup guide](docs/development/TOOLCHAIN-SETUP.md). For contributing, read [AGENTS.md](AGENTS.md) and [the development workflow](docs/development/WORKFLOW.md), fetch the pinned dependencies, then run:

```sh
tools/verify.sh
```

The [workflow](docs/development/WORKFLOW.md#full-verification-suite) describes the desktop checks and the verification requirements. See [formal verification](docs/FORMAL-VERIFICATION.md) for the Bend checker and its limitations.

## Start here

| Document | Purpose |
| --- | --- |
| [Master Development Directive](docs/MASTER-DEVELOPMENT-DIRECTIVE.md) · [Roadmap](docs/ROADMAP.md) | Overall direction, milestones and remaining scope |
| [Specification](docs/SPECIFICATION.md) · [Editor UI](docs/UI.md) | Functional requirements and current controls |
| [Architecture](docs/ARCHITECTURE.md) · [Data model](docs/DATA-MODEL.md) · [Glossary](GLOSSARY.md) | Ownership, compilation and authored records |
| [Formal verification](docs/FORMAL-VERIFICATION.md) · [Test plan](docs/TEST-PLAN.md) | Checked laws, test coverage and limitations |
| [Decision records](docs/adr/) · [Design decisions](docs/DESIGN-DECISIONS.md) | Settled and open engineering decisions |
| [Research](docs/RESEARCH.md) · [Visual references](docs/bdrpg-visual-references/README.md) | Game and editor inspirations |
| [Changelog](CHANGELOG.md) | Development and documentation history |

[Showcase screenshot provenance](docs/showcase/README.md).
