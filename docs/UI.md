# Editor UI

## Layout

Arrange the workspace like Legend of Grimrock 2's editor ([owner, 2026-12-11](https://github.com/TrainerX493/BDRPG/issues/28#issuecomment-7613144418)), adapted as #42 plans it:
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

`bdrpg-editor PROJECT_DIR` opens the project's first map fitted to the window; `--map ID` opens another and `--elevation N` picks the starting elevation.

The workspace has the columns described under [Layout](#layout). The Preview and Diagnostics are placeholders until later builds, and the Inspector shows the selected map's details. Drag a column's edge to resize it, and drag the line between two panels to share the height. The arrow in a panel's title, a double-click on a column's edge or the View menu hides a column, and the arrow on its thin strip brings it back.

Choose Floor or Erase in Brushes and left-drag to paint at the active elevation. You can edit elevations −12 to 12. A map with floors at other elevations still opens at them and shows them, but the status bar says they can't be edited and no paint reaches them. The drag shows a preview and becomes one undo step when you release it. Esc, switching windows or Ctrl+Z during a drag cancels it. Middle-drag pans and the wheel zooms about the cursor. Ctrl+Z undoes and Ctrl+Shift+Z or Ctrl+Y redoes, on the open map only.

Wall, Door, Opening and Clear paint the cell sides at the active elevation. The side nearest the cursor highlights, faintly where a click would change nothing. A click paints that side. A drag starts at the corner nearest the press and follows the grid lines towards the cursor. A side needs a floor at the active elevation on at least one side of it. Repainting a side keeps its identity, from either side. An opening removes the generated wall on a map's outer edge, and Clear removes whatever you painted, so a generated wall returns. The Exterior walls box turns the generated walls on or off for the map, as one undo step. When the map refuses an edit, the status bar names the reason.

### Projects and maps

Use New project (Ctrl+N), Open (Ctrl+O) or Save As (Ctrl+Shift+S) in the File menu to choose a project folder. If the system picker is unavailable, type the folder path instead. In the path dialog, `~` means your home folder. If the picker gets stuck, choose **Type a folder path** in the editor.

A new project starts with one empty map in a folder that doesn't already hold a `project.json`. In the path dialog, you can enter a folder that doesn't exist yet if its parent exists. Save (Ctrl+S) writes to the current folder. Save As moves the editor to the chosen folder and asks before replacing another project there. Creating, opening or quitting (Ctrl+Q, or closing the window) with unsaved changes asks whether to save them first.

If the project file a save would replace can't be read, the editor names the problem and replaces nothing. Keep a copy and save copies the unreadable file to `project.unreadable-1.json` (or the next free number) and then saves. The first save of a project from an older version keeps the original as `project.pre-v2.json`, and the status bar says so.

The Map List shows each map's ID and name, with the open map in amber. Click a map to show it in the Inspector, and double-click it or press Enter to open it in the Map View. The + button adds a map. Right-click a map to open, rename or delete it, or to add one. Adding, renaming and deleting maps are not undo steps: they reach the project file when you save. A project keeps at least one map, and a deleted map's ID is never reused.

The status bar shows the open map, its revision, whether the project has unsaved changes and whether a preview could start from the map's start floor. Undoing a paint made since the last save still shows unsaved changes, because the painted floor's ID stays used and saving would record that.

## Camera

Proposed defaults are 80° horizontal FOV, ±60° free-look yaw, 65° upward pitch and 45° downward pitch, with smoothed turns and travel, configurable recentering and no roll. No head bob. Provide obstruction modes for sphere cast, fade, both or neither. Let individual objects opt into fading. Preserve collision and graph connectivity when changing visual opacity.
