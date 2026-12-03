# Dungeon design research

These notes consolidate the planning conversation. Treat game observations as leads from that discussion and the design applications as deferred research. Adoptable ideas should be tested in original maps.

## References that shaped the accepted editor direction

| Reference | Design application |
|---|---|
| Etrian Odyssey | The DS player brushes in floors, draws wall lines with a pencil, erases marks and drags event icons onto squares. Memos annotate those icons. In our editor the strokes author the walkable layout. [Nintendo’s guide to the original map creator](https://www.nintendo.com/en-gb/Games/Nintendo-DS/Etrian-Odyssey-270704.html) |
| Wizardry: Tale of the Forsaken Land | Use a cardinal background grid with angled architecture drawn over it. The conversation did not verify the original game's internal direction count. |
| Pokémon generations V and VI | Use structured routes with flexible spatial presentation. Gen V inspired a later guided spiral staircase or curved bridge with explicit endpoints. |
| Porymap | Use familiar paint and toolbar workflows, a map list and a separate object outliner. |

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
