# BDRPG visual reference supplement

This is a reference-only supplement to the existing specification, not a specification replacement or game asset pack. Extract it into `docs/references/visual/` (or another separate reference folder) in the repository. No local repository was accessed. External image binaries could not be downloaded in the preparation environment; the archive includes exact source links, a browser gallery, an optional downloader and two original editable SVG design diagrams.

Open `gallery.html` with internet access. For offline copies, optionally run `python3 fetch_references.py` from this folder. The script downloads only listed image URLs, uses no credentials, skips existing files, checks image signatures and reports failures. Some sites may deny downloads; use the source page manually instead. Check usage rights before redistribution; third-party screenshots and maps are research references, not assets to ship or commit to a public repository.

## Editor interaction research

- [TrenchBroom research and editor reference hierarchy](TRENCHBROOM-RESEARCH.md): Porymap (grid painting), TrenchBroom (spatial manipulation), and Legend of Grimrock 2 (dungeon assembly and playtesting) are the primary editor references. Pokémon DS Map Studio remains a secondary reference for modular 3D tiles and terrain; Pokémon Gen V/VI remain presentation and camera references. This prioritizes research, not a change to approved features or milestones.

## Design decisions to preserve

- Porymap-inspired map list / outliner toggle, paint palette, independent structure and traversal overlays; optional 2D/3D split.
- Etrian Odyssey-style cardinal grid with floors and shared edge walls.
- Wizardry-inspired angled straight segments on the cardinal background. Historical exact-angle illustration. Native directional corridors follow subgrid displacement vectors with nominal compass labels. No general curved construction.
- Discrete elevation indices; independent surface IDs for overlapping paths; graph-controlled dungeon movement and designated free-movement regions.
- Pokémon Gen V specialized circular/spiral traversal deferred, not free-form corridor curves. Camera volumes, independent free-look, no head bob, optional sphere cast and fading.
- EO/Refrain/Galleria research: conditional links, forced movement, movable obstacles, breakable walls, capability gates, hidden surfaces, dynamic portals and runtime overlays are proposed/deferred extensions, not prototype acceptance requirements.
- Original diagrams are illustrative, not implemented UI or game screenshots.

## Image index

- **Porymap main interface** (Editor UI): Map list, tabs, paint palette and toolbar. [Source](https://flathub.org/en/apps/io.github.huderlem.porymap) · [Image](https://dl.flathub.org/media/io/github/huderlem/porymap/9f876fcc8d071c971afdda475620e1de/screenshots/image-1_orig.png)
- **Porymap tileset editor** (Editor UI): Template and tile property editing. [Source](https://huderlem.github.io/porymap/manual/tileset-editor.html) · [Image](https://huderlem.github.io/porymap/_images/tse-open-window.png)
- **Porymap bridge collision overlay** (Elevation): Separate upper and lower routes; numbered elevation paint. [Source](https://huderlem.github.io/porymap/manual/editing-map-collisions.html) · [Image](https://huderlem.github.io/porymap/_images/multi-level-bridge.png)
- **Pokémon DS Map Studio terrain** (3D authoring): Modular terrain, platforms, stairs, trees. [Source](https://projectpokemon.org/home/files/file/4237-pokemon-ds-map-studio/) · [Image](https://projectpokemon.org/home/uploads/monthly_2020_07/PokemonDsMapStudioBW.png.4ab2f7f5bd896a03c89fad545ba0ba48.png)
- **Pokémon DS Map Studio city** (3D authoring): Layered urban structures. [Source](https://projectpokemon.org/home/files/file/4237-pokemon-ds-map-studio/) · [Image](https://projectpokemon.org/home/uploads/monthly_2020_07/ScreenshotPDSMS.png.099a2c233d0ca0d2a9e706fbaefb5b9b.png)
- **CTRMap dynamic camera tool** (Camera): Position, volume dimensions, pitch, yaw, distance, FOV, offsets. [Source](https://ds-pokemon-hacking.github.io/docs/generation-v/guides/bw_b2w2-using_ctrmap/#dynamic-camera-tool) · [Image](https://ds-pokemon-hacking.github.io/assets/images/image-33-b4964a6eb5d79074e89f679418441400.png)
- **Etrian Odyssey HD map interface** (Map drawing): Cardinal floor and wall drawing; markers and first-person view. [Source](https://www.sohu.com/a/680916217_628730) · [Image](https://p2.itc.cn/q_70/images03/20230601/9f6cac274a364e5293a2b62a92e5ae2c.png)
- **Etrian Odyssey Nexus Eastern Shrine** (Map drawing): 3DS drawing tools and map icons. [Source](https://forum.quartertothree.com/t/etrian-odyssey-nexus-party-of-five/140424) · [Image](https://forum.quartertothree.com/uploads/default/original/3X/e/5/e54fdea4f8cb0f9affefefd7b055448aeafaead6.jpeg)
- **Wizardry Fortress B1 community map** (Angled maps): Compare annotated map and in-game automap; exact compass count not verified. [Source](https://shrines.rpgclassics.com/ps2/wtfl/b1-fortress.php) · [Image](https://shrines.rpgclassics.com/ps2/wtfl/maps/b1/b1-fortress.gif)
- **Pokémon Black/White Dragonspiral Tower** (Guided traversal): Circular ring paths and multi-floor transitions; future specialized traversal only. [Source](https://www.pokebip.com/page/jeuxvideo/pokemon_noir_black_blanc_white/guide_des_lieux/tour-dragospire) · [Image](https://www.pokebip.com/pages/jeuxvideo/pokemon_noir_black_blanc_white/guide_des_lieux/maps/tour-dragospire.png)
- **Pokémon X/Y Route 6** (Camera): Third-person framing and scenery. [Source](https://www.pcgames.de/Pokemon-X-und-Y-Spiel-28097/Tipps/Pokemon-X-und-Y-Komplettloesung-mit-Tipps-zu-Items-1110463/8/) · [Image](https://www.pcgames.de/screenshots/662x/2014/02/Pokemon_X_Y_Route_6_1.jpg)
- **Refrain Rosatempus Memoria VI** (Cartography): Map selection, boundaries, floor layout. [Source](https://rrpg.jp/refrain/map.html) · [Image](https://rrpg.jp/refrain/img/map_d6_6.jpg)
- **Galleria corridor screenshot** (Presentation): First-person environmental markers, stone materials. [Source](https://www.rpgsite.net/review/13809-labyrinth-of-galleria-the-moon-society-review) · [Image](https://images.rpgsite.net/image/da49c9a1/122366/original/Labyrinth-of-Galleria-The-Moon-Society_20230216_12.png)

## Further map and technical references

- [Porymap navigation](https://huderlem.github.io/porymap/manual/navigation.html)
- [Etrian I atlas](https://etrian.fandom.com/wiki/Map:EO1)
- [Etrian II atlas](https://etrian.fandom.com/wiki/Map:EO2)
- [Etrian III atlas](https://etrian.fandom.com/wiki/Map:EO3)
- [Etrian III B6F currents](https://etrian.fandom.com/wiki/Map:EO3/B06F)
- [Etrian IV annotated maps](https://privespa.org/sekaiju4/)
- [Etrian V floor guide](https://gamefaqs.gamespot.com/3ds/893659-etrian-odyssey-v-beyond-the-myth/faqs/75397)
- [Etrian Untold atlas](https://etrian.fandom.com/wiki/Map:EOU)
- [Etrian 2 Untold atlas](https://etrian.fandom.com/wiki/Map:EO2U)
- [Nexus full guide](https://gamefaqs.gamespot.com/3ds/236401-etrian-odyssey-nexus/faqs/76915)
- [Nexus Western Shrine](https://gamefaqs.gamespot.com/3ds/236401-etrian-odyssey-nexus/faqs/76915/map-9th-lab-western-shrine)
- [Wizardry all maps](https://shrines.rpgclassics.com/ps2/wtfl/maps.php)
- [Pokémon Gen V map formats](https://ds-pokemon-hacking.github.io/docs/generation-v/resources/bw_b2w2-maps/)
- [Gen VI CTRMap](https://github.com/Rynbo/CTRMap)
- [Refrain map atlas](https://rrpg.jp/refrain/map.html)
- [Refrain floor guide](https://gamefaqs.gamespot.com/pc/232586/labyrinth-of-refrain-coven-of-dusk/faqs/82532)
- [Galleria map atlas](https://rrpg.jp/galleria/map.html)
- [Galleria map collection](https://appmedia.jp/galleria/5772596)
- [Galleria ability guide](https://gamefaqs.gamespot.com/switch/329530-labyrinth-of-galleria-the-moon-society/faqs/80172/the-basics)
