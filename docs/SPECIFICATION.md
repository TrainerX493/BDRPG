# Systems editor specification

## Accepted direction

- **S1. Restricted exploration.** Use Option B, a grid-assisted navigation graph. Ordinary dungeon movement follows graph connections. In the painted dungeon the player normally faces a cardinal direction. Forward follows an open shallow bend. A wall stops the player in place with facing preserved, even if a side exit is available. Surface-constrained free movement may be used in designated areas such as villages. Retain path definitions for navigation and future guided movement.
- **S2. Structural construction.** Paint floors and draw walls directly on the grid. Start with N/E/S/W brush strokes. G rotates that set by 45° to NE/SE/SW/NW and toggles back. Use straight cardinal or angled construction with discrete structural headings and selectable elevation points. Where two open ends meet, the editor joins them automatically at equal height and forms traversable steps across a small height difference. Use eight structural headings in the current prototype. The earlier 22.5° structural snap is a longer-term design consideration. The request also says “32 point,” which implies a different angular step under standard compass naming. The exact meaning remains open.
- **S3. Cartography.** Align cardinal footprints to the underlying square grid. Connect angled pieces through a shared opening where their walls meet. The map takes its inspiration from Wizardry. Map and world should reflect the same authored architecture.
- **S4. Camera.** Omit head bob. Offer occluder fading and sphere casting. Fading affects presentation only.
- **S5. Entities.** Generic entities can carry displayable text for signs, descriptions and environmental messages.
- **S6. Editor layout.** Use drawing and toolbar patterns familiar from Porymap, with a separate Map List and Outliner selectable in the left panel.
- **S7. Scope.** No combat. No general curved construction. Specialized authored curved traversal such as a spiral stair, inspired by Pokémon Gen V, is deferred.

## Proposed prototype behavior

Paint cardinal floors and boundaries, put an angled segment on the default snap, and connect two discrete elevations with an explicit stair. Derive graph and map from the same edit. Save and reload, inspect diagnostics and walk the valid routes. Use one map with overlapping surfaces and one text marker. The first slice exercises dungeon movement. Rich editing, village movement and camera obstruction modes are subsequent slices. See the [roadmap](ROADMAP.md).
