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

## Native editor

`bdrpg-editor PROJECT_DIR` opens the project's first map fitted to the window; `--map ID` opens another and `--elevation N` picks the starting elevation.

The workspace follows Legend of Grimrock 2's editor. The left column holds the Project panel over the Brushes list. The centre holds the Map View, with its tool options (elevation and exterior walls) above it. The right column holds the Preview, Inspector and Diagnostics, which arrive in later builds. Drag a column's edge to resize it, and drag the line between two panels to share the height. The arrow in a panel's title, a double-click on a column's edge or the View menu hides a column, and the arrow on its thin strip brings it back.

Choose Floor or Erase in Brushes and left-drag to paint at the active elevation. You can edit elevations −12 to 12. A map with floors at other elevations still opens at them and shows them, but the status bar says they can't be edited and no paint reaches them. The drag shows a preview and becomes one undo step when you release it. Esc, switching windows or Ctrl+Z during a drag cancels it. Middle-drag pans and the wheel zooms about the cursor. Ctrl+Z undoes and Ctrl+Shift+Z or Ctrl+Y redoes, on the open map only.

Wall, Door, Opening and Clear paint the cell sides at the active elevation. The side nearest the cursor highlights, faintly where a click would change nothing. A click paints that side. A drag starts at the corner nearest the press and follows the grid lines towards the cursor. A side needs a floor at the active elevation on at least one side of it. Repainting a side keeps its identity, from either side. An opening removes the generated wall on a map's outer edge, and Clear removes whatever you painted, so a generated wall returns. The Exterior walls box turns the generated walls on or off for the map, as one undo step. When the map refuses an edit, the status bar names the reason.

### Projects and maps

The File menu creates, opens and saves projects: New project (Ctrl+N), Open (Ctrl+O), Save (Ctrl+S) and Save As (Ctrl+Shift+S). Type the project's folder; `~` means your home folder. A new project starts with one empty map, in a new folder or an empty one. Save As moves the editor to the new folder, and asks before replacing another project there. Creating, opening or quitting (Ctrl+Q, or closing the window) with unsaved changes asks whether to save them first.

If the project file a save would replace can't be read, the editor names the problem and replaces nothing. Keep a copy and save copies the unreadable file to `project.unreadable-1.json` (or the next free number) and then saves. The first save of a project from an older version keeps the original as `project.pre-v2.json`, and the status bar says so.

The Map List shows each map's ID and name, with the open map in amber. Click a map to show it in the Inspector, and double-click it or press Enter to open it in the Map View. The + button adds a map. Right-click a map to open, rename or delete it, or to add one. Adding, renaming and deleting maps are not undo steps: they reach the project file when you save. A project keeps at least one map, and a deleted map's ID is never reused.

The status bar shows the open map, its revision, whether the project has unsaved changes and whether a preview could start from the map's start floor. Undoing a paint made since the last save still shows unsaved changes, because the painted floor's ID stays used and saving would record that.

## Camera

Proposed defaults are 80° horizontal FOV, ±60° free-look yaw, 65° upward pitch and 45° downward pitch, with smoothed turns and travel, configurable recentering and no roll. No head bob. Provide obstruction modes for sphere cast, fade, both or neither. Let individual objects opt into fading. Preserve collision and graph connectivity when changing visual opacity.
