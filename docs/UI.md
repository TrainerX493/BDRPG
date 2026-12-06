# Editor UI

## Layout

Provide a left panel switch between **Map List** and **Outliner**. Map List selects authored maps. Outliner lists contents of the active map. Use a central cardinal-grid drawing canvas with an aligned angled-architecture overlay, a toolbar for map editing and a selection inspector for properties and diagnostics. A preview can show the same scene in 3D. Borrow familiar workflows from Porymap while using original presentation.

## Editing workflow

1. Open a map and select an elevation.
2. Paint floors, walls, doors and erasures with cardinal defaults. In the existing workshop, Smart Draw previews a rectangular area in the active brush orientation and places floors and exposed walls together on release.
3. Shift-drag a directional corridor along a permitted subgrid vector. Preview endpoints, physical slope and the nominal heading. Show residual offsets and offer alignment pieces before commit.
4. Set lower and upper stair anchors. Overlay derived navigation to inspect legal direction and diagnose disconnected endpoints.
5. Place a text marker and open playtest from an anchor. Keep the editor selection and map when returning.

Proposed map layers include footprints, boundaries, elevation coloring, connectors, entities, annotations and an optional graph overlay. Use the inspector to distinguish overlapping surfaces by elevation and ID. A text component may hold literal or localized content, an anchor, display mode and trigger. Start with interaction-triggered text. Proximity, facing, styling and timed dismissal are proposals.

For native controls, use left-drag to paint, right-drag to sample, middle-drag to pan and cursor-centered zoom. Provide configurable shortcuts, map tabs, lightweight inactive documents, aligned read-only comparison overlays and Front/Side/Top cycling. See [Master §7](MASTER-DEVELOPMENT-DIRECTIVE.md#7-editor-workflow).

## Camera

Proposed defaults are 80° horizontal FOV, ±60° free-look yaw, 65° upward pitch and 45° downward pitch, with smoothed turns and travel, configurable recentering and no roll. No head bob. Provide obstruction modes for sphere cast, fade, both or neither. Let individual objects opt into fading. Preserve collision and graph connectivity when changing visual opacity.
