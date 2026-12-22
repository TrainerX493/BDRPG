# BDRPG Systems Editor

## Run the Rust spatial kernel

The native library can author sparse cardinal maps, compile shared boundaries and walk directed links. The two fixtures run headlessly. The native project codec uses the serde dependencies pinned in Cargo.lock. After fetching those dependencies, run:

```sh
cargo test --workspace --locked --offline
cargo run --example walk -- cardinal 20 30 40
cargo run --example walk -- archive 2 4 5 1
```

The archive starts at node 1. Its door leads to 2 and its return shortcut leads from 5 to 1. Asking for `archive 5` at the start reports a blocked route and exits with status 1. The fixture definitions are in [fixtures](fixtures). To save both fixtures together and reopen the archive in a fresh process, choose a new directory name and run:

```sh
mkdir -p target && cargo run --example walk -- create target/sample-dungeon
cargo run --example walk -- project target/sample-dungeon 2 2 4 5 1
```

The first command creates a directory containing `project.json`. The second selects map 2 and walks nodes 2, 4, 5 and 1. An existing directory is preserved. The native editor lets you build a cardinal map and [walk it in Preview](docs/UI.md#walk-the-map). See the [implementation sequence and status](docs/ROADMAP.md).

## Explore Lantern Abbey in the native editor

From the repository root on Linux, run these lines together. The generator creates a fresh editable graded-format project, and the [native editor](docs/UI.md#native-editor) opens only if creation succeeds. An existing `target/lantern-abbey` is left untouched; choose a new folder name in both Cargo commands.

```sh
mkdir -p target &&
cargo run --example demo_project -- target/lantern-abbey &&
cargo run --release --manifest-path desktop/Cargo.toml -- target/lantern-abbey
```

Take a look around without editing the map:

1. Choose **View → Frame map**. At elevation **0**, look for the passage at the bottom centre. It leads through a door to the square gap in the middle of the abbey.
2. Right-click in **Map View** to open the **Quick Tool Palette** (default shortcut: **P**). Choose **Door**, then hover over a floor edge without a door. A yellow outline shows where the door would go. Don’t left-click the map.
3. Above the map, set **Elevation** to **0.4** (1 m). The raised 3×3 chamber sits over the gap. Set **Elevation** back to **0** to see the two wings again.
4. In **Preview**, choose **Play**. Press **Up** five times, one step at a time. Watch the gold marker pass through the door and walk up the painted ramp to Tile Space #173. Turn **Left**, **Pause**, then **Resume**. Choose **Stop** to clear the marker.

## Record a first-person walk

On Linux, use a clean checkout, Python 3.9+, FFmpeg with libx264 and a graphical session. From the repository root:

```sh
mkdir -p .evidence &&
cargo run --release --locked --example demo_project -- .evidence/abbey &&
cargo build --release --locked --manifest-path desktop/Cargo.toml &&
python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-a
```

Open `.evidence/take-a/tour.mp4`. Watch the gold marker pause at a locked door, pass through on the second attempt, walk up the ramp and stop where there is no link. The editor records the actual compiled map and its first-person dock without changing the project. This is a scripted run, not interactive Play. The [capture guide](docs/agents/z-stack.md#scripted-motion) explains the script, per-frame trace and repeatability check. Use fresh output and sample directories, not an existing map.

## Walk under a bridge and back over it

Culvert Crossing is a small walled culvert with a footbridge across it. The culvert floor under the bridge (#35) and the deck above it (#135) are separate Tile Spaces in the same cell. The deck reads **1.2** in the editor (3 m above the culvert floor). On Linux, from the repository root, use a new folder name:

```sh
mkdir -p target && cargo run --example bridge_project -- target/culvert-crossing
cargo run --example walk -- project target/culvert-crossing 1 32 33 34 35 36 37 38 39 157 119 118 117 116 115 125 135 145 155
```

The walk passes under the bridge at #35, climbs an ordinary ramp from #39 through #157 to #119 (two 0.6 Elevation rises), and crosses back over the same cell at #135. The generator creates a marked editable copy in a fresh folder; it will not replace an existing directory. If it reports that the project was created but parent-folder sync failed, the new copy already exists.

To [record the walk](#record-a-first-person-walk), use the **Culvert Crossing project** you just made, not Lantern Abbey:

```sh
mkdir -p .evidence &&
cargo build --release --locked --manifest-path desktop/Cargo.toml &&
python3 tools/record-tour.py target/culvert-crossing fixtures/bridge-current-tour.json .evidence/bridge-take
```

Open `.evidence/bridge-take/tour.mp4`. The walk starts at #31 and ends at #155. `tests/bridge_current_route.rs` checks the generated map, bidirectional route, side transfer, headroom and marked copy round trip. The previous `fixtures/bridge-tour.json` and `tests/bridge_route.rs` still cover the historical stair fixture, not the current demo.

## Play the browser workshop

Open **target/Passage Workshop.html** in your browser. On the painted sheet, drag the floor brush to make a passage. Paint adjacent rows for a room. Choose **Wall** to draw boundaries and **Marker** to leave a note. Undo removes one stroke. Export the active map to keep it after closing the page.

**Smart Draw** fills a rectangular room. Drag between opposite floor squares to preview it, then release to place its outer walls. Press **G** before dragging for a diagonal room. Extending a room opens shared automatic walls and preserves hand-drawn partitions. **Esc** cancels the preview, and **Undo** removes one completed stroke.

Painting starts in four cardinal directions. Press **G** or choose **Diagonal brush** between strokes to rotate the four directions by 45°. Press again to return to cardinal painting. In **Playtest**, W/S moves forward or back and A/D turns 90° in place. G switches facing between the cardinal and diagonal sets. Forward follows an open, unambiguous shallow bend. At a wall or a square corner, the player stops facing ahead.

### 3D preview and mesh export

Open **3D preview** below the painted map. Drag **View angle** to inspect the floors and walls. **Export 3D mesh (.obj)** produces separate floor and wall objects for a 3D editor such as Blender. Use **Export map** to keep an editable workshop copy, including markers. This first mesh uses one floor level, one world unit per grid square, and walls 1.5 units high.

New diagonal strokes step between the centers of neighboring grid squares. Earlier painted maps retain their authored positions when imported.

### Passage construction

Select **Lantern Galleries** in the map selector to edit the original passage layout or try elevation changes. Choose **Playtest** and press **W** or **↑** to walk from the entry hall to the lookout. Forward follows the angled passage and crosses the steps. **S** or **↓** retraces the route. At the far end, read the inscription.

In **Edit map**, select Lantern walk. Set its elevation to **0** for a level entry, **1** for steps, or **2** to block the entry. The prototype uses one elevation level as its provisional step limit. Set width and length in tiles. Cardinal walls follow grid lines. Changing a heading or length moves the connected run beyond the exit with it. Select a free exit to extend the passage. Undo and Redo let you compare layouts. Export your map before closing the page to keep your edits. Import the JSON file to resume.

## Build from source

Rust, Cargo and Python 3 build the standalone offline HTML file. The Node tests exercise its Wasm and the bundled editor event handlers. The repository pins its Rust toolchain, so rustup installs the right version and targets; [developer setup](docs/development/WORKFLOW.md#developer-setup) covers a user-local install and launching the desktop editor. Build only the workshop, or run the full verification suite:

```sh
python3 editor/build.py    # writes target/Passage Workshop.html
tools/verify.sh
```

## Start here

1. Read [AGENTS.md](AGENTS.md) and the [specification](docs/SPECIFICATION.md).
2. See the [Bend feasibility results](docs/FORMAL-VERIFICATION.md) and the conditions for running the checker.
3. Build the original test map and follow the first prototype sequence in the [roadmap](docs/ROADMAP.md).
4. Use the [test plan](docs/TEST-PLAN.md) to record results and open issues.

| Document | Use |
|---|---|
| [Architecture](docs/ARCHITECTURE.md) | Ownership, compilation and runtime boundaries |
| [Data model](docs/DATA-MODEL.md) | Authored records, logical heading and elevation |
| [Glossary](GLOSSARY.md) | Canonical domain terms |
| [Architecture decision records](docs/adr/) | Settled decisions, rationale and superseded options |
| [Development workflow](docs/development/WORKFLOW.md) | Requirement to integration, independent review, verification suite |
| [Design decisions](docs/DESIGN-DECISIONS.md) | Accepted direction, proposals and open questions |
| [UI](docs/UI.md) | Authoring and playtest workflow |
| [Research](docs/RESEARCH.md) | Games, visual references and deferred ideas |
| [Changelog](CHANGELOG.md) | Documentation and development history |

Source: [DRPG Systems Editor Planning](chatgpt-conversation://6b0f63b6-0be0-83e8-aa83-315920126940). The available history contained five turns, with several long assistant replies truncated. The initial numbered specification was visible through the user's revisions and the assistant's recap. Treat unrecovered details as open. The prototype fixture and acceptance checks are new planning proposals.
