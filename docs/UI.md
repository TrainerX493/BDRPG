# Editor UI

## Layout

Arrange the workspace like Legend of Grimrock 2's editor ([owner, 2026-12-11](https://github.com/TrainerX493/BDRPG/issues/28#issuecomment-7613144418)), adapted as #42 plans it:
- **Left column:** a Project panel that switches between **Map List** and **Outliner**, over a Brushes list. Map List selects authored maps, and Outliner lists the contents of the active map. In P5 the Brushes list becomes the asset browser.
- **Centre:** a cardinal-grid Map View, with an aligned angled-architecture overlay and a tool-options bar above it.
- **Right column:** the Inspector over Diagnostics. From P3, a docked preview with play, pause and stop sits above them.

Painting and shortcuts follow Porymap, and the presentation is original.

## Editing workflow

These steps describe the planned workflow. For a tour of the current native editor, [explore Lantern Abbey](../README.md#explore-lantern-abbey-in-the-native-editor).

1. Open a map and select an elevation.
2. Paint floors, walls, doors and erasures with cardinal defaults. In the existing workshop, Smart Draw previews a rectangular area in the active brush orientation and places floors and exposed walls together on release.
3. Shift-drag a directional corridor along a permitted subgrid vector. Preview endpoints, physical slope and the nominal heading. Show residual offsets and offer alignment pieces before commit.
4. Set lower and upper stair anchors. Overlay derived navigation to inspect legal direction and diagnose disconnected endpoints.
5. Place a text marker and open playtest from an anchor. Keep the editor selection and map when returning.

Proposed map layers include footprints, boundaries, elevation coloring, connectors, entities, annotations and an optional graph overlay. Use the inspector to distinguish overlapping surfaces by elevation and ID. A text component may hold literal or localized content, an anchor, display mode and trigger. Start with interaction-triggered text. Proximity, facing, styling and timed dismissal are proposals.

For native controls, use left-drag to paint and right-click for the Quick Tool Palette. Scroll over Map View or middle-drag to pan. Hold Ctrl while scrolling (Cmd on macOS) to zoom around the pointer, or use the + and − buttons beside **Zoom** above the Map View to zoom around its center. Reserve Map View right-click for the palette, except while placing a copy, when it turns the copy a quarter turn right ([owner, #46](https://github.com/TrainerX493/BDRPG/issues/46)). Single-cell and rectangular sampling wait for P5 ([owner clarification](https://github.com/TrainerX493/BDRPG/issues/28#issuecomment-7654200903)). [Comparison overlays](#compare-two-maps) are read-only. Front/Side/Top cycling is still planned. See [Master §7](MASTER-DEVELOPMENT-DIRECTIVE.md#7-editor-workflow).

## Native editor

`bdrpg-editor PROJECT_DIR` opens the first map with about 27 cells across the Map View. The right column opens five cells wider than it otherwise would, so the 3D Preview starts bigger. The view centres on the floors in the active **Band** or on the origin if there are none. Choose **View → Frame map** to fit those floors in the window. If the map is too wide or tall to edit at that scale, zoom in over the area you want to change. The option `--map ID` opens another and `--elevation N` picks the starting height in the original command-line units. For example, `--elevation -0.6` opens at **−0.06** in the editor.

Map View groups floors and sides to the nearest 0.1, rounding halfway away from zero. Band 0.1 covers 0.05 through 0.14, Band 0 covers −0.04 through 0.04 and Band −0.1 covers −0.14 through −0.05. Floors in the next band above appear faint blue and those below appear faint red. **View → Color by elevation** shows all bands, with the active band brighter.

On a stack, the view shows the floor nearest the brush in the active band first, then looks in neighboring bands. Ties go to the lower floor. Sides follow the same rule within the active band. Hover with a brush to check a different height in that band. A floor at 0.14 still leaves the same cell empty at 0.05, even though both appear in Band 0.1.

In **View**, turn **Grid** or **Generated walls** off to see the layout without those lines. Neither option edits the map. The grid also hides when you zoom far out. Hiding generated walls leaves painted walls, doors and openings visible. **Auto Wall** above the Map View changes the map itself.

The workspace has the columns described under [Layout](#layout). The Inspector shows the map you highlight in Map List or the object you select in the Outliner. Preview lets you [walk the map](#walk-the-map) or watch a [scripted recording](agents/z-stack.md#scripted-motion). Drag a column's edge to resize it, and drag the line between two panels to share the height. The arrow in a panel's title, a double-click on a column's edge or the View menu hides a column, and the arrow on its thin strip brings it back.
The Preview dock opens at its usual width; drag its left divider to give it up to 60% of the full window, and drag it right to widen the Map View again.

Choose a tool in Brushes and edit at the active elevation. The brush normally uses tenths from −1.2 to 1.2. Turn on **Exact height** in Brushes to type or drag in hundredths. If a map opens at a fine height, the brush keeps it. Choose a tenth before turning off Exact height. At the default map dimensions, 0.01 is 2.5 cm and 0.1 is 25 cm. Brushes, including Erase and Fill, use the exact elevation, not the band. You can type a height and click the map without pressing Enter. As soon as the height is valid, the band and map preview it without moving the view. With Fill, hover over a cell to see whether it’s empty at that height or which Tile Space the fill would erase. Use the stacked arrows beside Elevation, or Up and Down while typing, to adjust it by 0.1 without rounding hundredths. The first click uses the new height for the stroke or fill. If the number is invalid, the click leaves the map unchanged. The status bar marks other elevations as read-only. Pick Freehand, Line or Rectangle above the Map View. Freehand and Line use a square brush one, two or three cells wide: click the button beside **Draw Size** to step through 1, 2 and 3. A two-cell brush extends east and south from the cursor. Hold Ctrl when you start dragging to lock the stroke to the first axis you move along. Release Ctrl after a brush shortcut before you drag, or the stroke locks too.

With Floor or Fill selected, the new-floor checkbox reads **Steps** when off. Check it to make new floors **Ramps**, which requests a smooth rise on each new Tile Space. This choice follows you across maps and bands until you reopen the project. It never changes existing floors. Use **Smooth uphill** in the Inspector to change a single Tile Space.

A Floor or Erase rectangle covers the area between the start and end cells. Wall and Clear paint cell sides. Freehand follows the grid from the corner nearest the press. A line joins its two nearest corners and a rectangle traces the perimeter of the selected cells. A wider boundary brush paints parallel sides. At least one adjoining cell needs a floor at the active elevation. **Clear** (Ctrl+Shift+C by default) replaces the separate Opening brush. It leaves a saved opening on the side, even if a wall would otherwise be generated there. It can open a painted Wall or Door and leaves other sides alone. Clearing the same opening again does nothing. Existing openings remain open when you load a supported map. Use Wall to close an opening. With **Auto Wall** on, exposed floor edges get walls automatically. An ordinary connection between two side-by-side floors removes the automatic wall along their shared side. An explicit stair flight or portal alone does not remove it. Erasing the last connected neighbor on a side restores the wall on the remaining floor unless an authored side overrides it. The floor edit and its walls undo together. New maps start with this option on. Existing maps keep their saved setting and, at that setting, the same automatic wall positions as before. When the map refuses an edit, the status bar names the reason.

Choose Door and click the highlighted side. The outline stays on that side until you release. Dragging, shape and size cannot add more doors. Click an adjacent side to place another.

Choose Fill in Brushes, pick its mode above the Map View and click an empty cell to add floors, or click a floor to erase. Contiguous follows matching cells that share a side. Boundary-aware stops at painted walls and doors and crosses openings. All matching reaches disconnected floors or enclosed empty pockets on the active elevation. An empty-cell fill starts in a pocket enclosed by floors. If the empty space reaches outside, the status bar explains why the fill was refused.

Each drag previews the edit and commits one undo step when you release. Each fill is one undo step. Esc, switching windows or Ctrl+Z during a drag cancels it. Use two fingers on a touchpad to pan in either direction. A mouse wheel pans on the axis it reports; Shift+wheel pans sideways on a vertical-only wheel. The **+** and **−** buttons zoom around the center of Map View. Ctrl+Z undoes and Ctrl+Shift+Z or Ctrl+Y redoes on the open map.

### Inspect a map

Choose **Outliner** in Project. Click an item in the list or the Map View to see its ID, cell and height in the Inspector. Click the same point again to cycle through objects at that spot, including Tile Spaces on other elevations. Click the center to pick the floor shown. Near a painted edge, that side comes before the Tile Space at the same elevation. Inspecting never changes the elevation you paint on.

To make a grade, turn on **Exact height** in Brushes and paint three neighboring Tile Spaces in a straight row at **0**, **0.06** and **0.12** with default dimensions. Ordinary steps need no special tool. To make a rise smooth, inspect the lower Tile Space and check **Smooth uphill**. Repeat on the middle tile for the second rise. The Inspector explains when no unique ramp can be inferred. The checkbox does not bypass walls, headroom or direction rules. In Preview, face along the row and tap **Up** once to stop on the middle tile. Tap again to reach the top. **Down** takes you back one tile.

The three Tile Spaces keep their own heights and IDs. With both rises smooth, the floor inclines continuously through the middle tile. Your feet rest on the highest part of the slope under you, so the view can be slightly higher than it would be on a flat tile. A low ceiling can still block the way.

Walls and door frames beside a smooth rise follow its angle in Preview and keep the map's wall height above the floor. If you repaint a floor at another elevation, they follow the new slope after **Reload**. A wall between a ramp and a level floor keeps its full height on both sides, and a doorway keeps its shape. Walls beside steps keep level feet, and their tops stay level too, except on an even fine grade with Auto Wall on both sides, where the tops slope.

To find an item by its number, type the ID in **Find by ID** above the list. The list keeps only items with that ID, under their usual headings, so a Tile Space, a door and a portal that share a number stay apart. Typing never changes the selection or runs a shortcut. If the selected item is filtered out, it stays selected and a note says so. Choose **×** to clear the search.

To center the Map View on an item without changing the paint elevation, right-click its row in the **Outliner** and choose **Frame selection**. To move the player's starting point, select a Tile Space and choose **Set start here** in the Inspector. Moving Start to another Tile Space resets its facing to North. Select the **Start** row in **Outliner** to change its facing; its highlighted marker points that way. For either edit, both the active and selected elevations must be editable. Undo can restore the previous Start or facing.

Choose a brush to paint again. Switch to **Map List** to open another map. Each map remembers its own selection while the project is open. If an edit or undo removes the selected item, the selection clears.

### Find a map problem

**Diagnostics** lists problems on the open map. Select a row to inspect it. Right-click to frame the problem or look at a related object, such as the door blocking a path. Choose **Inspect** to pick a marker directly on the map. If several problems share a marker, click it again to cycle through them. A missing start has no location, so its marker appears in the corner. With a brush active, a click still paints.

Use **All kinds** to filter both the list and its markers. **Overlays** controls which kinds get markers without removing their rows. Turn on **Links** to see connections touching the paint elevation. Cyan lines join neighbouring Tile Spaces. Violet arrows follow authored stairs and portals. A connection can still be blocked.

If a custom surface blocks a path, the Inspector shows its ID, bounds and elevation. You can inspect the affected Tile Spaces but cannot yet select the surface itself.

A rejected edit leaves the map unchanged. Its entry lasts until another rejection, a revision change or a map switch. A blocked start and an obstructed Tile Space can share a location: moving the start fixes only the first problem.

### Quick Tool Palette

Right-click in the Map View or press P to open the Quick Tool Palette. The highlighted tool matches Brushes. The separate Opening shortcut is retired; any saved Clear shortcut still works. Hover over a tool for its shortcut. Click to select it. Press Esc or click outside to cancel. The first outside click closes the palette without changing the map or another control. Opening the palette cancels an unfinished stroke. While you place a copy, right-click turns it instead; press P for the palette. Once placing stops, right-click opens the palette again.

### Select, copy and paste

Choose **Select** (Ctrl+M) in Brushes and drag a rectangle in any direction. It takes the floors whose cells lie inside and the painted walls, doors and openings inside it or on its edge, at the active elevation. To take several heights, choose **Range** instead of **Active elevation** above the Map View and set the lowest and highest elevation; every exact height in between counts. **Floors** and **Walls, doors, openings** limit what the rectangle takes. Dragging never edits the map. The selection shows a dashed cyan frame with its size, selected floors in light blue and selected sides in orange. The Inspector gives the size and counts too. The options bar keeps the height of the tallest bar that any brush, Inspect or paste shows at the current width, so choosing another brush, Inspect or paste never moves the Map View; when every one fits on one line, the bar is one line. A selection keeps the heights it was made at, even if you change the active elevation afterwards. A new drag replaces the selection, an empty drag clears it, Esc during a drag keeps the old one, and Ctrl+D (**Edit → Clear Select area**) clears it. Each map keeps its own selection. **View → Frame Select area** fits it in the window. The Select area is separate from the item picked in the Outliner: an Outliner row's **Frame selection** frames that one item.

Copy (Ctrl+C), Cut (Ctrl+X) and Delete are in the Edit menu, the Inspector and the shortcuts. A copy keeps each floor's position, height relative to the lowest copied floor or side (hundredths included) and smooth rise, and each side's kind and orientation. Empty cells inside the frame stay empty. Generated exterior walls are not copied. Stairs, portals, custom surfaces, anchors and the Start stay behind, and the status line says what was left out. A copy can go to another map in the same project.

Cut and Delete remove the selection in one undo step. If that would also remove something you didn't select, such as a wall on a deleted floor, a wall, door or opening of a floor you keep (the rectangle's edge takes those too when it takes floors), the Start or a stair, the editor names it and asks first. Cancel changes nothing.

Paste (Ctrl+V) shows the copy under the cursor, snapped to the grid and centred on it, with green dashed floors and its sides. The readout under it, or over it when the copy reaches the bottom of the Map View, gives the turn, whether it is mirrored (mirroring applies before the turn) and the height its lowest part will land at, which is the active elevation. Type a valid Elevation to preview that height before pressing Enter. A red cell or side marks a clash with existing architecture or a height outside −1.2 to 1.2, and the status line says why. Right-click or R turns the copy a quarter turn right about its centre and H mirrors it east to west. Four turns or two mirrors bring it back. Click to place it: each placement is one undo step with new IDs, and you can keep clicking to place more. A placement that would clash is refused and changes nothing; a matching side already in place is kept rather than doubled, and when everything in the copy is already in place the status line says so and nothing changes. Press Esc or Ctrl+V again to stop pasting. Choosing a brush, opening the palette or switching to Inspect or the Outliner also stops pasting. Ctrl+V starts again with the same copy. While pasting, the bar above the Map View holds **Turn right** and **Mirror**, and the readout beside the copy gives its turn and landing height. Switching windows, opening a dialog or switching maps while the button is down places nothing, and a right-click while it is down doesn't turn the copy. Outside paste mode, R and H still turn and mirror the copy for the next paste, except that R reloads while Preview offers [**Reload**](#walk-the-map), and the status line says how it will land.

Undo and Redo cancel a selection drag or a held paste without changing earlier edits. Pasting doesn't use the system clipboard, and text fields keep Ctrl+C, Ctrl+X, Ctrl+V and Delete. Adding to or subtracting from a selection with a modifier key waits: Shift is reserved for P4 corridors and Ctrl locks a stroke's axis.

### Walk the map

In **Preview**, choose **Play** to begin at Start with its saved facing. Maps without a saved facing start North. To try another location, open **Outliner**, select a Tile Space, then choose **Play here**. You face North unless you chose the Start tile. The button won’t move Start or switch to another tile if there isn’t room to stand.

A key can run each Preview control too, and shows beside it:

| Control | Key | Works when |
|---|---|---|
| **Play** | Space | stopped, with a Start you can stand on |
| **Pause**, **Resume** | Space | playing, paused |
| **Play here** | Shift+Space | stopped, with a Tile Space selected in **Outliner** |
| **Reload** | R or / | the map changed since the walk began |
| **Stop** | not set | playing or paused |
| **Teleport** | not set | paused, with a Tile Space selected in **Outliner** |
| **Lower camera** on or off | not set | any time |
| Next **Preview free-look** choice | not set | any time |
| Next **Preview movement speed** | not set | any time |

Change them, or set the blank ones, in [**Edit → Shortcuts**](#shortcuts). The keys above, and the blank **Stop** and **Teleport**, are the [owner's choice (#327)](https://github.com/TrainerX493/BDRPG/issues/327). A key does what its control does, and nothing while that control is disabled or the right column is hidden. Keys also wait while you type, drag on the map, or have a dialog, a menu or the Quick Tool Palette open. If you moved to a button with Tab, Space presses that button. The keys also work while you hold Shift to run, unless you gave the Shift combination to something else. R also turns a copy: it reloads while **Reload** is on screen and you aren't placing a copy, and / never turns one. If the buttons don't fit with their keys, hover over a button to see its key.

- Press **Up** to step forward and hold it to keep walking. Let go to stop after the current step. **Down** backs up one step and **Left** and **Right** turn a quarter turn, once per press.
- Preview starts with a low camera that shows the floor directly ahead. For the higher view, click the **Preview** heading and uncheck **Lower camera**. This only changes the picture and works before or during Play. The low camera comes back when you open another project or restart the editor.
- Hold the left mouse button in the first-person view and drag to look around. **View → Preview free-look** offers **Off**, **Limited ±60°** (the default) and **Full 360°**. In Full, dragging across one image width turns the view once around. Both enabled modes allow 65° up and 45° down. Release to face forward again, even outside the image. Looking doesn’t turn the gold marker or steer movement. This is an editor preference, not part of the project.
- Hold **Shift+Up** to run forward. Each step or stair climb takes half the usual time to animate. Tap it for one quick step. While you keep Up down, press or let go of Shift to switch between running and walking. The current step always finishes at its own speed first. Pressing any other key or modifier, such as a turn, ends the walk or run, and so does a click, a menu, a dialog, a pause or switching windows: press Up again to go on. Switching works when Forward and Run share a key and differ by one modifier, as they do by default. Otherwise that change stops you, and a fresh press starts the other one. Change **Preview run** and the other keys in **Edit → Shortcuts**. If you already use Shift+Up for another action, Preview shows the alternate key beside **Stop**.
- Choose **View → Preview movement speed** for slower steps and stair climbs (0.5×), normal speed (1×) or quicker travel (1.5×). Changes take effect on the next step. Turns stay the same. A Forward or Run nudge fits the time of a step, so it gets shorter when a step takes less than 0.18 s. A held wall bump repeats at this speed. A step back's nudge stays the same. This setting isn’t saved in the project.
- The gold marker tracks your steps and turns. Preview shows the destination Tile Space, facing and revision. When a step is blocked, the hint shows the direction you tried, not necessarily the way you face. It names the wall or door when known. If there is no directional route and every floor in the next painted column is more than 0.7 Elevation away, the hint explains the step limit instead of saying there is no path; an authored blocking wall still takes priority, and a generated wall still gives its wall-contact cue. Hover for the full message and controls. A blocked step nudges the camera in the direction you tried and settles back without moving the marker, even when there’s no wall. Confirmed wall contact still nudges toward the wall. Keep holding **Up** or **Shift+Up** against a confirmed wall and the nudge repeats once per step at walking or running pace until you let go. Other refusals, such as a missing route without an identified wall, give their usual single cue and end the hold. The hint and marker stay put. Walk only along a single straight connection in that direction, including stairs. Preview won’t guess between routes or follow portals, and it can’t show maps with custom surfaces.
- **Pause** recenters the view and freezes the walk, even mid-step. **Resume** continues from there. Switching windows or hiding the right column pauses the walk. **Stop** clears the player, not the selection. Switching maps or opening a different project also ends the walk.
- Keep walking while you edit the 2D map. Preview stays on the map as it was, with **Map edited** beside **Reload**, until you choose **Reload**. Reload keeps your Tile Space, facing and pause, and finishes any step in progress there. If an edit removed your Tile Space or left no room to stand, Reload pauses on the earlier map and says why in the status bar at the bottom of the window, after the start verdict, such as **Tile Space #10 Removed.** Hover it for the way out: Undo or Redo back to the map you're walking, Teleport to another Tile Space or Stop. The first time you walk, Preview takes the right column down to half the window, so the Inspector starts halfway down. Drag the line between them to change it; the height you choose is kept. Until you Reload, the gold marker shows where you stand on the earlier map, even over cells you've since erased. Undo back to the map you're walking and the offer disappears.
- To jump without walking, **Pause**, select a Tile Space in **Outliner**, check its target number in Preview and choose **Teleport**. You stay paused and face the direction listed under the Preview image. Teleport replaces any unfinished step or turn and checks for room to stand, not whether you can walk there. It always lands on the map as it is now.

Count the intervals where the floor meets the wall. Each interval marks 0.1 elevation (25 cm by default), and stronger marks show whole units. Guides fade when they’re too small to distinguish.

Walking never edits the project or adds an undo step. The status bar's start verdict describes the map’s Start, not whether you can play from a different tile; a refused Reload's reason beside it is about the walk.

### Shortcuts

Brushes use Ctrl and their letter (Cmd on macOS): Floor Ctrl+F, Erase Ctrl+E, Wall Ctrl+W, Fill Ctrl+B and Select Ctrl+M. Door and Clear add Shift (Ctrl+Shift+D and Ctrl+Shift+C), because Ctrl+D clears the Select area and Ctrl+C copies; Ctrl+O still opens a project ([owner, #131](https://github.com/TrainerX493/BDRPG/issues/131)). Brushes, the Quick Tool Palette and **Edit → Shortcuts** show the same keys, and typing in a text field never picks a brush.

Choose **Edit → Shortcuts** to change a key. Choose an action and press the new combination. If another action uses it, try another key or press Esc to stop recording. Under Preview, **Play**, **Pause** and **Resume** can share a key, because only one of them is ever on screen, and **Reload** can share one with **Turn copy right**. While recording a Preview control's key, press Backspace to leave it without one. Save shortcuts applies the changes to all projects for your user account. Cancel discards the draft, including a pending reset to defaults. The keys in this guide are the defaults. If shortcuts you saved before a newer action existed already use its key, that action takes the same key with Shift added, or the next free modifier, and the status line says so each time the editor starts until you save shortcuts. Shortcuts saved before brushes used Ctrl move each brush still on its old letter to its new key, and the status line says so. If another action already uses that key, the brush keeps its letter, both keep working, and the status line names the clash. It says so at each start until you choose **Save shortcuts**, which is offered then even without a change. Saving also writes `shortcuts.format` beside the file, so a plain letter you give a brush afterwards stays. A retired Opening entry in an old shortcut file is ignored, not reassigned to Clear; saved Clear and other actions follow the same migration rules. Startup does not rewrite the file. A brush that kept its letter because of a clash stays on it after you save, until you give it a new key in **Edit → Shortcuts**.

If you click a brush and the map in quick succession, a click may be skipped. An earlier map click won’t switch to the new brush. Check the highlighted brush and the map before clicking again. If Esc, Undo or Redo arrives with the start of a stroke, the editor cancels the stroke and leaves earlier edits alone.

### Projects and maps

Use New project (Ctrl+N), Open (Ctrl+O) or Save As (Ctrl+Shift+S) in the File menu to choose a project folder. If the system picker is unavailable, type the folder path instead. In the path dialog, `~` means your home folder. If the picker gets stuck, choose **Type a folder path** in the editor.

A new project starts with one empty map in a folder that doesn't already hold a `project.json`. In the path dialog, you can enter a folder that doesn't exist yet if its parent exists. For projects in the older format with heights on 0.1 increments and no Smooth preference, Save (Ctrl+S) writes to the current folder. Save As moves the editor to the chosen folder and asks before replacing another project there. Creating, opening or quitting (Ctrl+Q, or closing the window) with unsaved changes asks whether to save them first.

**Save a new copy:** The first Save (Ctrl+S) for a height between tenths (such as 0.01) or a Smooth uphill setting opens a separate copy form. An unrecognized graded project also needs a new copy. Enter an unused folder name inside an existing folder and choose **Create copy**. Your selection and undo history follow you, and the original stays unchanged. Choose **Cancel** to keep editing without saving. Older versions cannot open a new-format copy.

**Save in the copy:** Use **File → Save** (Ctrl+S) to update a graded copy created by the editor, including after you reopen it. It stays in the new format even if you remove all heights between tenths and all Smooth settings. If the copy changed outside the editor since you opened or last saved it, Save shows a pop-up. Nothing is written, your edits stay open, and closing the warning doesn't quit or switch projects. Use **File → Save As** (Ctrl+Shift+S) to keep those edits in a separate, unused folder before reopening the changed copy. Save As from a graded project always creates a fresh folder; if all its data fits the earlier format, the fresh copy uses that format.

If Save, Save As, a save in the copy or **Create copy** writes the project but the system can't confirm that it reached the disk, a pop-up says so and the status bar keeps the warning. When the save was for quitting, creating or opening a project, the pop-up offers to carry on (**Quit**, **Create project** or **Open project**) or to stay. Staying, Esc or a click outside keeps the current project open; after **Create copy**, that is the new copy.

If the project file a save would replace can't be read, the editor names the problem and replaces nothing. Keep a copy and save copies the unreadable file to `project.unreadable-1.json` (or the next free number) and then saves. The first save of a project from an older version keeps the original as `project.pre-v2.json`, and the status bar says so.

The Map List shows each map's ID and name, with the active map in amber. Click a map once to see its details without leaving your current map. Double-click it or press Enter on its row to open it.

To change a map’s wall height, open that map, switch to **Map List**, and choose **Change wall height…** in the Inspector. Enter the height on the same scale as floor elevation and choose **Apply**: in tenths, or in hundredths with **Exact height**, the same switch as in Brushes. As in the elevation field, you can drag the height or click it to type. A drag moves in tenths, or in the finest step the map allows with Exact height. Up and Down while typing, and the arrows beside the field, move it by 0.1. Every change stays within the allowed range, and a refused height doesn't move. At the default map dimensions, 1.2 is 3 m and 0.1 is 25 cm; the Inspector and the dialog show the height in meters too. A wall already between tenths keeps Exact height on, and one between hundredths stays as it is until you apply a new height. The height must exceed the configured door height (2.2 m by default). The change resizes painted and generated walls on that map and may change clearance. Door openings keep their dimensions, other maps stay unchanged, and Undo restores the previous height. New maps still start at 3 m.

When two or more maps are open, their tabs appear above the Map View. Click a tab to return to the same view, paint elevation and selection. Scroll over the tabs to see more. Hover over a shortened name to read it in full.

Click **×** on an inactive tab to close the tab without deleting the map. Closing a tab does not discard edits or undo history. Saving still saves the whole project. Open tabs and camera positions are not written to disk.

The + button adds a map. Right-click a map to open, rename or delete it, or to add one. Adding, renaming and deleting maps are not undo steps: they reach the project file when you save. A project keeps at least one map, and a deleted map's ID is never reused.

The status bar shows the open map, its revision, whether the project has unsaved changes and whether a preview could start from the map's start floor and, after a refused Reload, why Preview kept the earlier map. When the bar is crowded, that reason shortens first. If there’s very little room, keeping part of the reason visible can also shorten the start verdict. Hover the reason to read it whole, with the way out. Undoing a paint made since the last save still shows unsaved changes, because the painted floor's ID stays used and saving would record that.

### Compare two maps

Show another map of the project under the one you're editing, for example the floor above, to line up stairs and rooms. Choose **View → Compare with map** and pick a map by its ID and name, or right-click a row in Map List and choose **Compare with this map**. The reference doesn't need its own tab.

The reference appears in blue, with a diagonal hatch on its floors when you're zoomed in and dashed edges around them. Its fill sits under your own floors, so it shows only where your map has none and never tints them. Its edges and walls sit above your floors and under your walls and brush. Its walls are solid, generated walls dashed, openings dotted and doors marked at each end. A legend in the Map View's lower right names the active map and the reference, in the colours they're drawn in, and which reference heights are shown and where they land.

The **Reference** bar under the tool options controls it:

- **Reference:** swap in another map. The offset resets and the display choices stay.
- **Show** and **Opacity:** hide the reference or fade it, without losing its alignment.
- **X**, **Z** and **Height:** move the reference in whole cells and in elevations to 0.01. **Reset** returns it to the maps' shared origin. Your brush keeps its own elevation.
- **Layers:** turn reference floors or walls, doors and openings off, show floors as outlines only, or hide the legend. Generated walls follow **View → Generated walls**.
- **Heights that land on this band** shows the reference heights that the height offset moves into the band you're viewing. **Reference band** shows one of the reference's own bands instead.
- **×** or **View → Stop comparing** ends the comparison.

The reference is only drawn. Painting, erasing, fills, walls, inspection, Preview and navigation behave as if it weren't there, and changing its settings never marks the project unsaved or adds an undo step. Each map keeps its own comparison while the editor is open, and a tab switch brings it back. Unsaved edits, undo and renames on the reference show at once. Deleting the reference ends the comparison, and opening another project clears all of them. Comparisons are not saved.

If the two maps have different cell widths or elevation steps, the legend names the difference and draws nothing, rather than show the reference at the wrong size. The bar's display controls are greyed out until you choose another reference.

To try it, make the Strata project with `cargo run --example strata_project -- NEW_DIR`. Its B2F Cistern starts at elevation −0.8, and its stairs climb to a landing at 0.4. B1F Gallery starts at 0, so raising it by 0.4 puts its floor on that landing. Its east room is drawn one cell east of the hall it should sit over. Survey Annex uses 3 m cells, so it can't be drawn over either. For a still, add `--compare ID`, and optionally `--compare-offset X,Z,HEIGHT`, `--compare-opacity PERCENT`, `--compare-band follow|N` and `--compare-outline on|off`. Capture flags and comparison sidecars use legacy elevation units, like `--elevation`: enter `--compare-offset 0,0,4` for a displayed offset of 0.4.

## Camera

Preview uses an 80° horizontal field of view and smooths turns and travel. There’s no roll or head bob. Vertical free-look limits are fixed for now. Configurable pitch limits and other recentering modes are planned. Provide obstruction modes for sphere cast, fade, both or neither. Let individual objects opt into fading. Preserve collision and graph connectivity when changing visual opacity.
