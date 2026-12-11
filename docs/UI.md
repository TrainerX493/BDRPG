# Editor UI

## Layout

Arrange the workspace like Legend of Grimrock 2's editor ([owner, 2026-12-11](https://github.com/TrainerX493/BDRPG/issues/28#issuecomment-7613144418)):
- **Left column:** a Project panel that switches between **Map List** and **Outliner**, over a Brushes list. Map List selects authored maps, and Outliner lists the contents of the active map. In P5 the Brushes list becomes the asset browser.
- **Centre:** a cardinal-grid Map View, with an aligned angled-architecture overlay and a tool-options bar above it.
- **Right column:** the Inspector over Diagnostics. From P3, a docked preview with play, pause and stop sits above them.

Painting and shortcuts follow Porymap, and the presentation is original.

## Editing workflow

1. Open a map and select an elevation.
2. Paint floors, walls, doors and erasures with cardinal defaults. In the existing workshop, Smart Draw previews a rectangular area in the active brush orientation and places floors and exposed walls together on release.
3. Shift-drag a directional corridor along a permitted subgrid vector. Preview endpoints, physical slope and the nominal heading. Show residual offsets and offer alignment pieces before commit.
4. Set lower and upper stair anchors. Overlay derived navigation to inspect legal direction and diagnose disconnected endpoints.
5. Place a text marker and open playtest from an anchor. Keep the editor selection and map when returning.

Proposed map layers include footprints, boundaries, elevation coloring, connectors, entities, annotations and an optional graph overlay. Use the inspector to distinguish overlapping surfaces by elevation and ID. A text component may hold literal or localized content, an anchor, display mode and trigger. Start with interaction-triggered text. Proximity, facing, styling and timed dismissal are proposals.

For native controls, use left-drag to paint, right-click for the Quick Tool Palette, middle-drag to pan and cursor-centered zoom. There is no sampling: right-click only opens the palette ([owner decision](https://github.com/TrainerX493/BDRPG/issues/28#issuecomment-7613204546)). Provide configurable shortcuts, map tabs, lightweight inactive documents, aligned read-only comparison overlays and Front/Side/Top cycling. See [Master §7](MASTER-DEVELOPMENT-DIRECTIVE.md#7-editor-workflow).

## Native editor

`bdrpg-editor PROJECT_DIR` opens the project's first map fitted to the window; `--map ID` opens another and `--elevation N` picks the starting elevation. Choose Floor or Erase and left-drag to paint at the active elevation. The drag shows a preview and becomes one undo step when you release it. Esc, switching windows or Ctrl+Z during a drag cancels it. Middle-drag pans and the wheel zooms about the cursor. Ctrl+Z undoes, Ctrl+Shift+Z or Ctrl+Y redoes and Ctrl+S saves every map in the project.

Wall, Door, Opening and Clear paint the cell sides at the active elevation. The side nearest the cursor highlights, faintly where a click would change nothing. A click paints that side. A drag starts at the corner nearest the press and follows the grid lines towards the cursor. A side needs a floor at the active elevation on at least one side of it. Repainting a side keeps its identity, from either side. An opening removes the generated wall on a map's outer edge, and Clear removes whatever you painted, so a generated wall returns. The Exterior walls box turns the generated walls on or off for the map, as one undo step. When the map refuses an edit, the status bar names the reason.

The status bar shows the map, its revision, whether it has unsaved changes and whether a preview could start from its start floor. Undoing a paint made since the last save still shows unsaved changes, because the painted floor's ID stays used and saving would record that. The editor still uses a provisional top bar. The workspace layout above arrives with #42.

## Camera

Proposed defaults are 80° horizontal FOV, ±60° free-look yaw, 65° upward pitch and 45° downward pitch, with smoothed turns and travel, configurable recentering and no roll. No head bob. Provide obstruction modes for sphere cast, fade, both or neither. Let individual objects opt into fading. Preserve collision and graph connectivity when changing visual opacity.
