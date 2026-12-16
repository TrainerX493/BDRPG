# Dungeon design research

These notes consolidate the planning conversation. Treat game observations as leads from that discussion and the design applications as deferred research. Adoptable ideas should be tested in original maps.

## References that shaped the accepted editor direction

If you have access, sync or download the private Dropbox folder `/BDRPG Visual References/`, then open `Gallery - Updated.html`. Start with `05 - Structural Architecture` and `08 - Camera and Movement`. The images are visual references, not licensed project assets.

| Reference | Design application |
|---|---|
| Etrian Odyssey | The DS player brushes in floors, draws wall lines with a pencil, erases marks and drags event icons onto squares. Memos annotate those icons. In our editor the strokes author the walkable layout. [Nintendo’s guide to the original map creator](https://www.nintendo.com/en-gb/Games/Nintendo-DS/Etrian-Odyssey-270704.html) |
| Wizardry: Tale of the Forsaken Land | Use a cardinal background grid with angled architecture drawn over it. The conversation did not verify the original game's internal direction count. |
| Pokémon generations V and VI | Use structured routes with flexible spatial presentation. Gen V inspired a later guided spiral staircase or curved bridge with explicit endpoints. |
| Porymap | Use familiar paint and toolbar workflows, a map list and a separate object outliner. |
| Legend of Grimrock 2 editor | The main workspace layout reference (owner, 2026-12-11): project and asset lists on the left, the map in the centre, a docked preview with play, pause and stop over an inspector on the right. Its inspector-based interaction workflow guides P6. |
| TrenchBroom | Direct manipulation, selection, viewports and issue browsing. See the [research note](bdrpg-visual-references/TRENCHBROOM-RESEARCH.md). |

## Researched editor features and their placement

The owner's 2026-12-10 guidance and the [TrenchBroom note](bdrpg-visual-references/TRENCHBROOM-RESEARCH.md) raised these features. The lead evaluated them in #28. None is mandatory until its milestone's specification adopts it.

| Feature | Fit | Milestone |
|---|---|---|
| Sweep Tool (straight, arc and S-bend previews; segmentation, rotation, taper, snap) | Fits as a constrained recipe for directional corridors that edits endpoints and segments, never meshes. Curves only as predefined rounded modules or guided routes (Master §4); spiral stairs as a specialized module. | P4 study; curved and spiral parts P9 |
| Scaling handles, rotation pivots and angle increments, clipping, parametric shapes | Fit only as edits of structural parameters (wall extent, floor height, ramp slope, corridor endpoint) with a preview | P4 |
| Command repetition (repeated arrangements, spirals) | Each repeat allocates fresh IDs and validates as normal | P4/P5, if useful |
| Diagnostic quick fixes | Only where a safe rule exists; previewed, undoable, never silently deleting data | P3 onward |
| Transparent special-purpose volumes | Force and event volumes (P6), camera volumes (P7) | P6/P7 |
| Direct and transitive relationship views | Event and connector links, kept apart from walk links (the P2 links overlay covers navigation) | P6 |
| Single-cell and rectangular sampling ([owner clarification](https://github.com/TrainerX493/BDRPG/issues/28#issuecomment-7654200903)) | Explore an Eyedropper or configurable shortcut alongside reusable brushes. Consider sampled patterns for filling and prefab editing. Reserve Map View right-click for the palette. | P5 |
| Linked groups and instance relationships; named reusable brushes; prefab painting with selective cells; asset usage inspection; tileset/asset workshop; component properties; material replacement and alignment | Prefab, asset and material workflows | P5 |
| Ghosted neighbouring-map alignment | With the read-only comparison overlays | P4 |
| Independent ceiling editing | Needs a ceiling record first | P3 |
| Integrated preview and preview teleport ("explore from here") | Exploration Preview | P3 |
| Editor-only annotations; event connectors with target and action; runtime inspection | Text markers, event links, debugging | P6 |
| Outdoor terrain and water | No Master requirement yet; research lead only | Unplaced |
| Blockout look: muted dark developer materials, distinct wall, floor, ceiling and component colours, grid markings in metres and elevation, recognisable doors, arches, pillars, stairs and ramps, simple lighting, a separate diagnostic colour mode | The P2 plan canvas uses the muted palette now; the 3D blockout palette is chosen by visual evaluation | P3 |
| Kenney Building and Prototype Kits (CC0) | Possible temporary test assets; no dependency | P3/P5, if needed |
| Etrian Odyssey 3DS-era architecture; Potato Flowers in Full Bloom first/third-person switching; Cyclopean II dungeon camera movement (undocumented research lead) | Presentation and camera references | P3 look; P7 camera |

## Etrian Odyssey map survey recovered from the conversation

Each entry pairs a representative floor with a design prompt. These are historical research notes. Exact game-specific behavior is a follow-up verification item.

| Game | Floors and design prompts |
|---|---|
| I | Emerald Grove B1F, branching and map objectives. Primitive Jungle B6F, checkpoints. Azure Rainforest B12F, patrol paths. Sandy Barrens B16F, conditional shortcuts and warps. Lost Shinjuku B21F, powered elevators. Claret Hollows B26F, nonlocal links gated by deeper progress. |
| II | Ancient Forest 4F, traversal profiles. Auburn Thicket 6F, map visibility independent of actor presence. Frozen Grounds 11F, facing-dependent detection. Petal Bridge 16F, timed routes. Heavenly Keep 21F, wall text and machinery. Forbidden Wood 26F, scheduled destinations and inter-floor unlocks. |
| III | Waterfall Wood B3F, water-separated routes. Undersea Grotto B6F, forced currents. Molten Caves B9F, hazardous terrain. Abyssal Shrine B13F, linked switches. Porcelain Forest B17F, conditional barriers and further map interference. Cyclopean Haunt B21F, interaction and activation by proximity. Consider separate world-map and dungeon-map contexts. |
| IV | Lush Woodlands B2F, actors modifying obstacles. Misty Ravine B1F, wraparound edges. Golden Lair B1F, environmental heat controls. Echoing Library B1F, detection and linked alarms. Forgotten Capital B1F, return routes between areas. Hall of Darkness B1F, looping connections. Consider networks of smaller maps. |
| V | Tutelary Forest 4F, movable objects and hidden routes. Jagged Reach 6F, restricted mountain paths. Fetid Necropolis 12F, environmental state and time. Lucent Hollows 17F, breakable crystals and directional teleports. Untamed Garden 23F, alternate gravity. Empyreal Bridge 26F, movement-relative warp offsets. |
| Untold I | Emerald Grove B1F, revised introductory layouts and recovery. Primitive Jungle B6F, scenery interactions. Azure Rainforest B11F, effects across areas. Sandy Barrens B16F, shifting sands and hidden links. Lost Shinjuku B21F, distinct elevator stops. Claret Hollows B26F, revised teleports. Gladsheim Area 1, shared power state for lights, doors and machinery. |
| Nexus and Untold II | Both were requested in the survey. The returned comparison ends during Untold I. Recover or verify the floor-by-floor entries before treating the requested one-map-per-stratum coverage as complete. |

## Labyrinth of Refrain and Labyrinth of Galleria

- **Refrain.** Cobalt Campanula suggests breakable boundaries and revisits. Astrom Kingdom suggests authored hops over obstacles. Melm suggests deliberate drops with explicit destinations. Verdant Phenom suggests nonlocal links and traversal capabilities. Three Towers of Umbra suggests region-dependent mapping. Rosatempus Memoria suggests event-controlled routes and restricted exits. Amadeus Necropolis, Deep Cobalt Campanula, Dusken Tanis and Unclean Ornit provide leads for interlinked, revisited and remixed spaces. Mud Exits suggest runtime-created exit and return anchors with placement permissions and persistence.
- **Galleria.** Narthex and Apse suggest hidden architecture, breakable boundaries and jumps. Yellow and Crimson Transept suggest ability-gated routing. Indigo Transept suggests underwater links, oxygen budgets and replenishment. Chancel, Galleria Manor, Uru Manor and Grand Corridor suggest interconnected late-game and multi-floor layouts. Appartement, Quartier Vita and Grand Cathedral suggest mixing authored and generated layouts with explicit checkpoints. Shine Light and Dark Light suggest alternate perception that can affect what is shown or discoverable independently of collision.
- Preserve authored boundary identity when its runtime state changes. Evaluate appearance, collision, navigation and map reveal as separate channels. Design jump, hop and drop as explicit actions with eligible departure and landing anchors. Treat jump arcs as presentation for traversal, within the restriction on general curved construction.
- For exposure-limited regions, distinguish traversability from the resource budget and model replenishment points. For future moving architecture, distinguish stable authored identities from runtime placement. Prototype forced movement, temporary portals, relative or scheduled warps, and stateful reachability individually.

The conversation supplied floor-guide leads for [Refrain](https://gamefaqs.gamespot.com/pc/232586/labyrinth-of-refrain-coven-of-dusk/faqs/82532) and [Galleria](https://rrpg.jp/galleria/map.html). These links are carried over from the discussion. The recovered Galleria response ends during exposure-limited regions. [Planning conversation](chatgpt-conversation://6b0f63b6-0be0-83e8-aa83-315920126940).
