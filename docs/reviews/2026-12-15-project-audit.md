# Project audit and implicit state machines (2026-12-15)

Read on master 9310136, then read again in a second pass on master 625431f (see [Second pass](#second-pass-on-master-625431f)). Scope: the Rust kernel (`src/`), the editor model (`crates/editor-model`), the native editor (`desktop/`), the browser workshop (`editor/`), `tools/`, CI and the docs that describe them. Line numbers before the second pass are on 9310136; line numbers in the second pass are on 625431f, except in `desktop/src/dialogs.rs` and `desktop/src/dialogs/copy.rs`, which this branch changes; those are on this branch.

At the first pass, open pull requests #114 (selection and clipboard), #115 (comparison overlay) and #91 (shortcut and Outliner draft) touch `desktop/src/{main,canvas,workspace,dialogs,shortcuts,input,palette,capture,bench}.rs`, `desktop/src/workspace/inventory.rs`, `crates/editor-model/src/{lib,stroke}.rs`, `src/navigation.rs` and several docs. Findings in those files are listed, not fixed, so the open work doesn't conflict.

## What was checked

- Every desktop source file, the editor model, the passage model and Wasm exports, `dungeon.rs`, `spatial.rs`, `chunked.rs`, `records.rs`, `metrics.rs`, all of `navigation/` (`collision`, `exact`, `grade`, `profile`, `seam`), `layout.rs`, `project.rs`, `project/graded.rs`, `storage.rs`, `storage/{copy,create}.rs`, the workshop scripts and `tools/`.
- `tools/verify.sh` (kernel tests, examples, walk routes, workshop tests, scratch cleanup) passed on this branch.
- `cargo test --locked` in `desktop/`: 197 passed on master. Clippy runs with `-D warnings` in CI, so there are no lints to clean up. Clippy doesn't flag public items that only tests use; those are listed below.
- Every dependency in the three manifests is used. Every relative link in the Markdown docs resolves. Every tool in `tools/` is referenced.

## Fixed in this pull request

Only two small things were certain enough to change without a decision from you:

- `src/project.rs:70`: `Manifest` derived `Deserialize` with `deny_unknown_fields` and marked `metadata` `#[serde(default)]`, but it is only ever written. Reading goes through `CopyManifest`, `Versions` and `Header`. The derive and both read-only attributes are removed; saved bytes are unchanged.
- `src/navigation/exact.rs:3`: the module comment said profile legs divide Y by the cell width. `Profiles::den` (`profile.rs:151`) divides by twice the cell width. The comment now says so.

The second pass added two more:

- `desktop/src/dialogs.rs` (S2-D1): **Save** on the "Save changes?" prompt asked for a new folder on a bound graded copy, though Ctrl+S saves that copy in place. It now saves in place, as Ctrl+S does, and then quits, opens or creates. If the copy is busy or changed outside the editor, nothing else happens and the edits stay open; the changed-outside message, for Ctrl+S too, now adds "Use Save As to keep your edits in a new folder", as `docs/UI.md` advises. If the save can't confirm the disk sync, the pending step still runs and the warning goes to the status message, as for an ordinary Save. Three desktop tests in `dialogs/copy.rs` cover the busy, changed-outside and clean cases with a pending Quit, New and Open; all three fail without the fix. Before and after screenshots of the real editor, driven over remote control on a virtual display, are in [evidence/2026-12-16-audit-unsaved-copy-save](evidence/2026-12-16-audit-unsaved-copy-save/README.md). The unconfirmed-sync case has no test, because the kernel offers the desktop crate no way to make a sync fail.
- `.github/workflows/desktop.yml` (S2-P1): the desktop workflow didn't run when only `fixtures/` changed, though `desktop/src/preview/route.rs:189` compiles `fixtures/door_and_shortcut.rs` into the desktop tests. `fixtures/**` is now one of its paths.

On the first pass, every other candidate that looked broken on a first read turned out to be unreachable or deliberate on a closer one, changes behavior, or sits in a file an open pull request is changing. The items below are the ones a decision or a test should settle.

Identifiers start with PA- (project audit) so they don't clash with the `docs/reviews/I*.md` review series. Once you decide on an item, it can get a row in `docs/AUDIT-FOLLOW-UP.md`.

## Broken

PA-B2, PA-B3 and PA-B4 can happen today. PA-B1 can't be reached yet; nothing enforces that.

| # | Where | What | Why it matters |
|---|---|---|---|
| PA-B1 (latent) | `crates/editor-model/src/lib.rs:516` with `src/dungeon.rs:463` | `Session::commit` always takes a new revision and pushes the old one onto `Revisions::undone`, but `UndoLog::commit` adds no undo step when the batch leaves the map unchanged. | If an edit batch ever changes nothing, the revision changes while the history doesn't, and the next undo pops the wrong revision. Today every caller filters no-op batches first (the comment at line 515 says so), so I found no way to reach it. A debug assertion or comparing the map before and after would make the contract hold by itself. Second pass: worse than this. Commit, Undo, then such a batch, then Redo panics at the `expect` in `redo` (`lib.rs:717` on 625431f): the kernel keeps its redo step because the map didn't change (`src/dungeon.rs:463`–`:469`), but `Session::commit` has cleared `redone` (`lib.rs:684`), and since #114 the revision numbers also guard selection removal (`lib.rs:628`, `:661`). Still unreachable. |
| PA-B2 | `desktop/src/main.rs:362` (`guard_close`) with `desktop/src/dialogs.rs:153` | Closing the window calls `dialogs::request(After::Quit)`, which replaces whatever dialog is open. | With unsaved map edits, an open Save As path, Recover choice, Delete confirmation, folder picker (its portal request is dropped) or Shortcuts dialog is replaced by the unsaved-changes prompt, and Cancel returns to no dialog. With no unsaved map edits, the app quits at once, losing unsaved changes in the Shortcuts dialog. |
| PA-B3 | `src/storage/copy.rs:171`, `:172`, `:213`, `:221` | Any I/O error while checking the bound copy (too many open files, EIO, permission denied) becomes `CopySaveError::Changed`. | The user is told the copy "changed outside the editor" when it hasn't. Reachable only on an I/O failure, and nothing is lost: the save is refused. |
| PA-B4 | `tools/capture-native.sh:139` | The `CAPTURE_SIZE` resize request isn't checked afterwards (the float request is, at `:145`). | A capture at the wrong window size isn't refused: the script exits 0, though its JSON records the actual size (`:186`). |

## Inconsistent

| # | Where | What |
|---|---|---|
| PA-I1 | `desktop/src/dialogs/copy.rs:114` vs `desktop/src/dialogs.rs:253` | After Save with an unconfirmed disk sync, the pending Quit, New or Open still runs and the warning goes to the status message (or stderr when quitting). After Create copy with an unconfirmed sync, the warning dialog shows and the pending Quit, New or Open is dropped, so the user has to ask again. One rule should cover both. |
| PA-I2 | `desktop/src/workspace.rs:517`, `:525`, `:532` | In the Map List context menu, **Open** checks `inventory::allowed` (focus, no dialog, no rename, palette closed, no blocked map press), but **Rename**, **Delete…** and **Add map** don't, and none of them cancels a stroke in progress. |
| PA-I3 | `desktop/src/workspace.rs:920` | The status bar's last arm prints `Start unavailable: {err:?}`, Rust debug text. `try_preview` only returns `MissingStart` or `Blocked`, which have their own arms, so it can't show today. A plain sentence would keep it safe if `FollowError` grows. |
| PA-I4 | `desktop/src/preview/panel.rs:338` | A step takes 0.24 s ÷ speed and a stair 0.44 s ÷ speed, but a turn always takes 0.16 s, whatever the **Preview movement speed**. Second pass: deliberate. A test pins it (`preview/panel/tests.rs:300` on 625431f), so this is a design note, not a fault. |
| PA-I5 | `desktop/src/diagnoses.rs:23` | The Diagnostics filter and Overlays menus list kinds in `Kind::ALL` order, with **Start** last. The list itself puts start problems second, after a rejected edit (`Session::diagnostics`). |
| PA-I6 | `desktop/src/bench.rs:84`, `:247` | `--bench fill` and `--bench pan` measure history with paint strokes and report "paint strokes". Pan pays for that measurement at startup without needing it. |
| PA-I7 | `src/spatial.rs:75`, `:206` | `Elevation::meters` and `Cell::center_meters` always use `Dimensions::default()`, so they give wrong heights on a map with custom dimensions. Only tests call them; the compiled map uses `Dimensions` from the map. Already recorded as architecture candidate 5 in `docs/development/MANAGER-HANDOFF.md`. |
| PA-I8 | `desktop/src/main.rs:174`, `:408` | `Editor::was_focused` is written just before it's read each frame, so it means "focused this frame", not "was focused". |
| PA-I9 | `desktop/src/main.rs:222` with `desktop/src/shortcuts.rs:399` | Opening another project keeps the shortcuts loaded for the first project. Second pass: the risk was overstated. Saving shortcuts checks the folder against the project open at that moment (`shortcuts.rs:805`, `check_directory`), so a shortcuts file can't be written into the second project. What's left is only that the load-time check ran for the first project. |
| PA-I10 | `src/navigation/grade.rs:89` | `floor_extent` multiplies by `subdivisions` and then divides by it, so the parameter has no effect except a small float error when `cell_mm / subdivisions` isn't exact. It is threaded through `Rise::new`, `walk_route`, `step_risers` and `CompiledMap::walk_route` (`navigation.rs:727`). |
| PA-I11 | `src/navigation.rs:759`, `:761` | `try_preview_at` returns `FollowError::MissingStart` for a chosen floor that doesn't exist, which isn't a missing start. `desktop/src/preview/live.rs:88` tells the two cases apart with `at.is_none()`, so the caller has to know how the error is produced. |
| PA-I12 | `src/navigation.rs:498`, `profile.rs:36` | A ramp that conflicts with a stair flight is marked `LegacyFlight` before junctions are removed. A ramp that is both is reported as `LegacyFlight`, and removing it can leave its perpendicular partner as an `Inferred` ramp that would otherwise have been a `Junction`. The order may be intended; nothing documents it (entry 35). |
| PA-I13 | `src/navigation.rs:345` | The exact solid heights for door sections are worked out again with an `i == 2` (lintel) index check, which depends on the order the sections are listed in `boundary_blocks` (`:90`). |
| PA-I14 | `src/navigation.rs:511` with `collision.rs:12` | The exact scene adds inclined floor halves after all flat surfaces, while the legacy scene's documented tie-break order is boundaries, walls, surfaces, treads. When two contacts tie, the two solvers can name different causes. |
| PA-I15 | `src/storage/copy.rs:251`, `:291` vs `src/storage.rs:178` | A save inside a bound copy recreates `project.json` with mode 0600; every other save keeps the existing file's mode. Second pass: wider than that. Every newly created project file, sidecar and backup is 0600 (`src/storage.rs:66`). New folders differ: Create copy makes its folder 0700 (`src/storage/create.rs:93`), while New and Save As create theirs with the umask (`crates/editor-model/src/lib.rs:152`, `:809`). |
| PA-I16 | `editor/app.js:416` | In paint mode the workshop ignores keys typed into an input, select or text area; in passages mode it doesn't, so Ctrl+Z undoes the passage map and W/S/arrows walk while an inspector `<select>` has focus. |
| PA-I17 | `tools/capture-native.sh:28` | The script checks for Hyprland and grim but not for Python 3.11, which `hashlib.file_digest` needs; an older Python fails only after the PNG is written. |
| PA-I18 | `tools/verify.sh:34` | The comment `walk STATUS EXPECTED ARGS...` sits above `run_example`, not `walk`. (#115 also changes this file.) |

## Inefficient

| # | Where | What |
|---|---|---|
| PA-E1 | `crates/editor-model/src/lib.rs:299`, `:697` | Every map switch recompiles that map from scratch, and switching back recompiles it again. Keeping the compiled map in the tab state would make tab switches instant on large maps. |
| PA-E2 | `desktop/src/workspace.rs:687`, `desktop/src/canvas.rs:587`, `:848` | `Diagnostics::refresh` runs three times per frame. It returns early when nothing changed, so the cost is small. Second pass: four call sites on 625431f (`canvas.rs:728`, `:1031`, `workspace.rs:745`, `workspace/diagnostics.rs:225`). |
| PA-E3 | `src/chunked.rs:96` | `Chunked::len` sums every bucket. The Map panel calls it twice per frame for the floor and boundary counts. Cheap at today's sizes. |
| PA-E4 | `src/navigation.rs:331`, `:375`, `:487` | When a map has any smooth-uphill tile, compile builds exact shapes for every boundary, wall and tread, plus `Profiles`. If no ramp survives (all `NoRise`, `Junction` or `LegacyFlight`), `precise` is `None` (`:510`) and that work is thrown away on every compile. |
| PA-E5 | `tools/record-tour.py:73` | A `--compare` key mismatch is reported only after the ffmpeg encode, which wastes the encode and leaves a partial output folder. |
| PA-E6 | `editor/painter.js:312` | `cancel()` calls `apply()`, rebuilding the 3D model when nothing was committed. |
| PA-E7 | `crates/editor-model/src/lib.rs:112` with `src/dungeon.rs:464` | `Revisions::undone` is never capped, while the undo log keeps 50 steps, so past 50 commits stale revision numbers pile up (8 bytes per commit). |

## No longer needed

| # | Where | What |
|---|---|---|
| PA-N1 | `src/spatial.rs:75`, `:206` | See PA-I7. Outside tests nothing uses these, and the default-dimension behavior is a trap for new callers. |
| PA-N2 | `desktop/src/workspace.rs:920` | See PA-I3: an unreachable match arm. |
| PA-N3 | `src/navigation/grade.rs:231` | In `infer`, the two `legacy_faces.contains` checks are implied by the `legacy_landings` checks right after them, because every face in `legacy_faces` belongs to a stair-run endpoint. `step_risers` still needs `legacy_faces`. |
| PA-N4 | `src/storage.rs:108` | The `SaveError::Unreadable` arm in `create_snapshot` can't match: `publish` only returns `BeforeReplace` or `AfterReplace`. |
| PA-N5 | `src/navigation.rs:202` | The `allowance == 0` check can't fire: `Dimensions::validate` (`metrics.rs:67`) rejects a zero step. |
| PA-N6 | `src/layout.rs:257`, `:279` | `Layout::surfaces_at` and `anchors_at` scan every floor and anchor per query and are only called from tests. |
| PA-N7 | `tools/clean-scratch.sh:133` | The `-L $wt/.evidence` branch can't help: `find` doesn't follow a symlinked start point, and in practice git status already keeps a worktree whose `.evidence` is a symlink (it shows as untracked). |

I found no unused dependencies, files, tools, fixtures or docs links.

### Latent, not reachable today

- `src/navigation/seam.rs:33` uses `links.range(..LinkId::Transition(TransitionId(0)))` to mean "every neighbor link". That only holds while `Neighbor` is declared first in `LinkId` (`navigation.rs:19`); reordering the variants would silently drop every seam walk.
- `src/navigation/exact.rs:56`: `half_mm` checks for half-integer input with `debug_assert` only; every current input is a half-integer.
- `src/navigation/profile.rs:88`: `Profiles::new` must run after `remove_junctions`, or a tile could hold two axes. Only a `debug_assert_eq!` enforces it.
- `src/project.rs:376` with `src/storage.rs:107`: if the unreadable-manifest sidecar is published but the directory sync fails, a retry writes a second identical `project.unreadable-N.json`.

## Implicit state machines

Each entry gives the state, where it lives, how it changes, and any gap.

### Native editor (`desktop/`)

1. **Dialog flow** (`dialogs.rs:19` `Dialog`, `:74` `After`, `:49` `Purpose`; `dialogs/copy.rs:6` `NewCopy`). States: none, Unsaved(After), ChooseFolder → Picking(task) → Path(text, error), Replace, Recover, CreateCopy(then), CopySyncWarning, Delete, Shortcuts. Transitions: `request` → Unsaved when the session has unsaved edits, otherwise `perform`; Unsaved → save → `perform(After)`; Save on a graded project → CreateCopy(then). Gaps: PA-B2 (window close overwrites any state), PA-I1 (the unsynced copy drops `then`), Save before replace with a pending `then` reports only a message. Second pass: Save on Unsaved for a bound copy now saves in place and then carries on (S2-D1, fixed). Entry 49 follows the pending step through the dialogs.
2. **Quit** (`main.rs:186` `quit`). false → true only through `perform(After::Quit)`; read by the exit system. One-way.
3. **Map rename** (`main.rs:189` `Rename { id, text, started }`). None → Some on Rename or Add map; commit when the field loses focus; Escape cancels. If the renamed map disappeared while renaming, the state would stay and block shortcuts; Delete is a modal dialog, so I found no path to it.
4. **Map List vs Outliner** (`main.rs:182` `inventory: Option<Inventory>` with `canvas.rs:292` `Inspection.picking`). None = Map List; Some = Outliner. Diagnostics, Inspect and Outliner clicks open it; the panel toggle closes it. `Inspection.picking` and `Inspection.reveal` are public flags that diagnostics, inventory and canvas each set directly.
5. **Map List click recognizer** (`workspace.rs:357` `MapListClicks { held, last }`). Idle → held on press → Inspect on release; a second release on the same row → Open. Reset on tab sync.
6. **Map tabs** (`workspace/tabs.rs:25` `MapTab.saved: Option<TabState>`). The active tab has `saved = None`; inactive tabs hold view, elevation, list row and diagnostic choice. `switch_tab` saves the active one and `sync_tabs` restores; deleting a map drops its tab.
7. **Camera** (`canvas.rs:278`). Initial → FrameMap or FrameSelection(rect) → Manual(view) on pan or zoom. `View.min_zoom` (`:36`) drops below `MIN_ZOOM` after fitting a large map, which is what makes "Zoom in to edit" reachable.
8. **Quick Tool Palette** (`canvas.rs:285`, `palette.rs:19`). Closed → Requested (key or right click) → Open(popup) → Closed when chosen or dismissed. Inside Open, `Popup.pressed` tracks a press in progress.
9. **Map press and stroke** (`canvas.rs:359` `cancelled_secondary`, `:367` `drawing`, `:368` `blocked_map_press_pass`, `:369` `map`, with `Session.stroke`). Idle → drawing when a press starts a stroke → commit on release, or cancel on secondary click (second pass: on its release, `canvas.rs:619`–`:634` on 625431f), focus loss, Escape or a map change. A dialog opened during a stroke doesn't always cancel it (S2-B2). `blocked_map_press_pass` stores a frame number, so a click that closed a menu can't start a stroke in the same frame; `cancelled_secondary` keeps a cancelled press from restarting until the secondary button is released.
10. **Inspection cycling** (`canvas.rs:292` `Inspection.targets`, `previous`). Repeating a click at the same spot cycles through the hits; moving, zooming, changing elevation or revision resets it. A click on empty space clears the selection.
11. **Elevation field draft** (`workspace/elevation.rs:16` `Draft { pass, base, text, edited }`, kept in egui temp data). Absent → fresh draft on focus → edited → committed on Enter, Tab or focus loss, cancelled by Escape, dropped on window focus loss. A map press commits the draft before the stroke uses the elevation.
12. **Outliner index** (`workspace/inventory.rs:13` `Inventory.source`). Rebuilt when the map or revision changes; scroll resets when the map changes.
13. **Diagnostics selection** (`workspace/diagnostics.rs:27`, `:19` `Choice`). `source` (map, revision, rejection) invalidates the rows; `inspected` is `None` for Map List, `Some(None)` for the map itself and `Some(Some(target))` for an object; `choice` remembers which of several matching problems was picked and survives only the same revision.
14. **Shortcut recording** (`shortcuts.rs:470` `ShortcutDialog.recording`). None → Some(row) on Record → None on an accepted key or Escape. Second pass correction: a conflict shows the error and keeps recording on (`shortcuts.rs:855`–`:858` on 625431f); it doesn't end it.
15. **Held keys** (`input.rs:142` `HeldKeys`). Modifier and pressed-key maps follow press and release; `uninterrupted` holds a key with no other key since its press (for tap actions). Focus loss clears it.
16. **Preview playback** (`preview/panel.rs:12` `Playback`, `:26` `Walk`). Not started → walking (Play or Play here) ⇄ paused (Pause, Resume) → not started (Stop, or the map or revision changes in `sync`). Inside a walk: `Motion` (moving between anchors, finishes when elapsed ≥ duration), `Bump` (a 0.18 s nudge after a refusal at a wall, only once motion ends), `blocked` (the last refusal reason, cleared by the next successful step), `run_held` (repeat Run while held; cleared by any other command, a failed Run or pause), `Look` (`:41`; a drag on the image, released to face forward). Pausing clears look, bump and run. Second pass (625431f): the pointer now has its own state (`PreviewPointer`, `panel.rs:57`, and `PausedPress`, `:145`, for a press on a paused button), a **Teleport** button while paused moves the walker to the inspected Tile Space (`:518`–`:538`), and #149 added a vertical look (pitch) to `Look`. A move or turn key pressed while a motion is still running makes the camera jump (S2-C1).
17. **Preview texture cache** (`preview.rs:20` `View.image`, `sampling`). Re-rendered when the pose or sampling changes. Second pass: #149 added the look pitch as a third cache key (`preview.rs:23`, compared at `:56`), beside the pose and the sampling.
18. **Scripted tour** (`preview.rs:62` `Tour.index`, `drawn`) with **capture job** (`capture.rs:17` `Job.frames`). Settle 12 frames → screenshot → save → advance the tour and restart the count, or exit; over 240 frames or a close request exits with an error.
19. **Benchmark script** (`bench.rs:63`). Warmup → phases per stroke (begin, extend, finish or fill, undo) → report; `pending` and `undo_frame` mark frames near a commit. Second pass: there is now a paste bench mode (`bench.rs:47`), the `pending` comment says one frame where the code waits two (`bench.rs:76` vs `:119`), and after a failed copy every paste counts as a success (S2-C7).
20. **Redraw after resize** (`main.rs:347`, a `Local<u8>` counter set to 2 and counted down).

### Editor model (`crates/editor-model`)

21. **Session save state** (`lib.rs:86`): `saved` per map, `unsaved` set and `maps_changed`. A commit, undo or redo marks the active map unsaved or saved by comparing it to the saved copy; add, rename and delete set `maps_changed`; any save clears all three.
22. **Graded copy binding** (`source_has_v3`, `saved_copy`). An unbound graded project must Create copy; after that, Save writes only inside the bound copy. `needs_copy` and `has_bound_copy` read the two flags.
23. **Revisions** (`lib.rs:112` `Revisions { current, undone, redone }`), which shadows each map's undo log with numbers from `last_revision`. Gaps: PA-B1, and `undone` isn't capped at 50 like the undo log (PA-E7).
24. **Stroke** (`stroke.rs:105`): none → active on press → extended → committed or cancelled. Undo during a stroke cancels the stroke instead of undoing. Inside it: `AxisLock` (`:51`) Off or Pending → X or Z after 0.25 cells, `walked` (the first corner step resets the press stamp) and `exhausted_at` (out of IDs, reported on commit). Second pass: Opening strokes don't track ID exhaustion the way wall strokes do (S2-M2), and the stroke now sits beside the selection and clipboard states that #114 added.
25. **Rejection** (`Session.rejection`). Set by a failed commit or fill; cleared by any refresh (commit, undo, redo, map switch). Second pass: every batch the kernel refuses sets it in `commit` (`lib.rs:675`–`:680`), paste, remove and wall height included. Refusals caught before the kernel don't: a paste blocked by a placement problem (`lib.rs:610`), a stale or read-only removal (`:660`–`:667`) and a wall height that fails validation (`:528`). Those show only as a status message.

### Kernel (`src/`)

26. **Undo log** (`dungeon.rs:443` `UndoLog { past, future }`). Commit pushes to `past` (at most 50) and clears `future`; undo and redo move between them. Allocations merge forward on restore, so an undone ID is never reused.
27. **ID claims in a transaction** (`dungeon.rs:155` `Claims`). Per batch; committed only on success.
28. **Passage walker** (`passage.rs:101` `World { current, cell, direction }`), driven through the thread-local in `workshop_abi.rs:7`. `advance(±1)` moves within a piece or crosses to a connected end; `clear` resets it.
29. **Atomic file publish** (`storage.rs:47` `PendingFile`, `storage/copy.rs:277` `Pending`). Staged → published, or removed on drop.
30. **Manifest migration** (`project.rs:350`, `:373`). v1 → v2 keeps a `project.pre-v2.json` backup once; an unreadable manifest is kept as `project.unreadable-N.json` before an overwrite.

### Browser workshop (`editor/`)

31. **Passage editor** (`app.js:18`): `selected`, `playing`, undo and redo stacks of 50. Edit ⇄ Play; undo and redo do nothing while playing.
32. **Painter** (`painter.js:16`): `tool`, `diagonalBrush`, `stroke`, `hover`, `player`, `heading`, with its own undo and redo stacks of 50. History does nothing during a stroke or playtest.
33. **Map type** (`app.js`, `#mapType`): passage ⇄ paint; switching cancels the painter's stroke and leaves Play. `painter.load` (`painter.js:57`) doesn't clear `player`; it relies on the caller going through `showMap`, which cancels twice (once directly, once inside `painter.mode`).

### Kernel navigation and persistence, continued

34. **Save destination** (`project.rs:252`, `:645`). Absent, Current, V1 (back up first), Unreadable with preserve (sidecar first), Unreadable (refuse). A graded destination has no state of its own: `project.rs:266` refuses it with a plain `io::Error` inside `SaveError::BeforeReplace`. The message is clear ("choose a separate new folder"), but callers can't tell this case from a disk error.
35. **Smooth-uphill status per tile** (`grade.rs:213`, `navigation.rs:498`, `profile.rs:36`). Absent → `infer` sets NoRise, MultipleRises, Ambiguous, LegacyFlight, TooSteep or Inferred → a stair conflict turns Inferred into LegacyFlight → `remove_junctions` turns Inferred into Junction. `Off` is never stored; `smooth_uphill_status` (`navigation.rs:705`) fills it in, and reports `Off` for a ramp's upper tile even though that tile is profiled. Invariant kept by hand in three places: Inferred if and only if `grades.ramps` holds the tile. No transition back, so the first removal wins (PA-I12).
36. **Exact pipeline mode** (`navigation.rs:331`–`:535`). Legacy only (no smooth-uphill tile, `exact_grid` is None) → grid built → candidate ramps → `precise` when ramps remain. Three `Option`s carry the mode; the grid-without-ramps state is the waste in PA-E4.
37. **Stair verdict** (`navigation.rs:466`–`:496`, `:594`–`:607`). Inputs: stair run membership, `stair_plan` Ok or Err, the legacy sweep and the seam's blocked landing, carried between two loops in `refused_runs` and `stair_flights`. Outcomes Stair, Blocked(InvalidStairRun), Blocked(cause) and AbstractStair are all reachable.
38. **Occupancy** (`navigation.rs:536`, then `seam.rs:52`). Computed once, then the seam pass inserts and removes entries; only a None → Some change records a blocked landing. A landing whose blocking cause changes never refuses a stair (intended per the comment at `navigation.rs:597`), and a stair can stay Blocked onto a landing the exact check reports clear, which is conservative.
39. **Preview walker** (`navigation.rs:750`–`:811`). `current` is always an existing, unoccupied floor. Entered through `try_preview` or `try_preview_at`; `try_follow` moves along a link that starts at `current`, isn't Blocked or AbstractStair and passes `permit`. It never rechecks the destination's occupancy and relies on the traversal verdict.
40. **Walk route form** (`grade.rs:31`). Ordinary (`len > 0`, millimeters until `.meters()`) or profiled (`len == 0`, always meters). Compile reads points in millimeters (`navigation.rs:570`); the public API reads meters (`:727`). The type doesn't record which.
41. **Layout ID lifecycle** (`layout.rs:142`, `:315`). Unused → live on add → retired on remove; undo keeps retired IDs through `preserve_allocations`, and `LayoutClaims` blocks reuse inside a transaction.
42. **Marked copy binding** (`project.rs:528`, `storage/copy.rs:74`). Marked and bound, marked but unbound, unmarked. Opening a copy through a symlinked folder makes `read_directory` (O_NOFOLLOW) return None, so it opens unbound and in-place Save is refused as "not a recognized project copy".
43. **Publish guards** (`storage.rs:47` `PendingFile`, `storage/create.rs:72` `Staging`, `storage/copy.rs:277` `Pending`). Each is staged → published, or removed on drop. `Staging` removes a staged directory and reuses `PendingFile` for its manifest; `create.rs:158` reassigns the pending path mid-flow, and `storage.rs:196` leaves the flag false on purpose after a hard link succeeds.
44. **Workshop histories** (`app.js:19`, `painter.js:14`). Two undo histories share the Undo and Redo buttons; both cap at 50 and both are blocked during play.

## Second pass (on master 625431f)

You asked for a deeper look. Six read-only passes went through the dialogs and shortcuts, the canvas and input, the Preview, the editor model, the kernel's navigation, and persistence and CI. Each finding was then checked again against master 625431f, which now includes #114 (selection and clipboard), #142, #147 and #149. Everything below holds on 625431f unless it says otherwise. Line numbers are on 625431f, except in `dialogs.rs` and `dialogs/copy.rs`, which are on this branch. Corrections to first-pass items are written into those items above.

Two findings are fixed in this pull request (S2-D1, S2-P1; see [Fixed in this pull request](#fixed-in-this-pull-request)). The rest change behavior, touch files #115 is changing, or need your choice.

### Broken

| # | Where | What | Why it matters |
|---|---|---|---|
| S2-B1 | `desktop/src/shortcuts.rs:431`, `:447`–`:453` | When any non-text widget has keyboard focus (for example after Tab from the Elevation field), every shortcut is ignored, Undo and Save included, and Space or Enter presses the focused control, such as toggling **Exterior walls**. | Keys look dead until you click the canvas or press Escape. Tests in `desktop/src/workspace/tests/pending.rs:529`, `:572` pin the Tab focus, so the fix needs a decision on which shortcuts a focused button should let through. |
| S2-B2 | `desktop/src/dialogs.rs:161` (`request`), `dialogs/copy.rs:14` (`ask`), `desktop/src/main.rs:423` (`guard_close`), map Delete (`workspace.rs:576`) | Opening these dialogs during a paint stroke doesn't cancel the stroke, so it commits on release behind the modal. `settle` closes the palette and drops a selection drag when a dialog is open, but not the stroke (`main.rs:507`–`:519`). `ask_folder` (`dialogs.rs:93`), `ask_wall_height` (`:354`), Shortcuts (`workspace.rs:252`) and `selection::remove` (`selection.rs:520`) do cancel it. | An edit can land while a "Save changes?" or "Save a new copy" prompt is open, after the user has started answering it. |
| S2-C1 | `desktop/src/preview/panel.rs:677`–`:686` | `command` doesn't wait for a running motion. A move or turn key pressed mid-step starts the next motion from the step's destination, so the camera jumps there. Held Run waits for the motion to end (`:671`); a separate key press doesn't. | The view snaps instead of moving smoothly. |
| S2-K1 | `src/navigation.rs:419`, `:434`–`:435` vs `src/navigation/exact.rs:80`–`:86` | Legacy surface edges are rounded twice. With subdivisions that don't divide evenly, an exact touch becomes an overlap. Example: cell 800 mm, subdivisions 12, body 400 mm gives an edge of 1000.0000000000001. | A wall that should just touch can block a walk. Only reachable from a project file with such dimensions; the editor's defaults don't hit it. Changes kernel results, so it needs your choice. |
| S2-K2 | `src/navigation/grade.rs:174`–`:189`, `:204`–`:211`, `:231`–`:235` | A stair run that is refused as invalid still suppresses smooth-uphill ramps next to it. | A ramp can be missing beside a stair that isn't there either. |
| S2-D9 | `desktop/src/main.rs:423`–`:432` with `desktop/src/dialogs.rs:161`–`:167` | Closing the window during the Create copy step of a "Save changes?" flow drops the typed path and the pending Open or New. | Same family as PA-B2. |
| S2-B7 | `desktop/src/workspace.rs:348`–`:355`, `:381`–`:391` | Pressing the **+** Add map button during a rename drops the typed name. | A rename is lost without notice. |
| S2-C7 | `desktop/src/bench.rs:164`–`:184` with `desktop/src/selection.rs:611` | If the bench's copy fails, it counts one rejection, but every paste after it then counts as a success: `selection::place` returns `None` when the clipboard is empty, and the bench reads `None` as a placed copy. | The paste benchmark can report numbers for work it didn't do. |
| S2-P8 | `src/project.rs:350`–`:369` | `backup_before_migration` has the same flaw as S2-P3: a directory or symlink at `project.pre-v2.json` blocks every save of a v1 project. | Unlikely, but the user gets no way past it. |

### Inconsistent

| # | Where | What |
|---|---|---|
| S2-D2 | `desktop/src/main.rs:283`–`:292` | New and Open reset the grid, walls and color toggles and the Preview speed to defaults instead of keeping them. |
| S2-D3 | `desktop/src/dialogs.rs:144`–`:151`, `crates/editor-model/src/lib.rs:149`–`:170` | The New path field is filled with the parent folder. Accepting it as is would write `project.json` into that parent folder. |
| S2-D4 | `desktop/src/dialogs/copy.rs:14`–`:21`, `:110`–`:111` | Create copy resolves a relative path against the editor's working folder, not the project. The typed Path dialog does the same (`dialogs.rs:285`–`:321`). |
| S2-D5 | `desktop/src/workspace.rs:628`–`:660` | Closing the window during a map rename loses the rename. |
| S2-D6 | `desktop/src/shortcuts.rs:1853`–`:1876`, `:805`–`:813` | The test meant to cover the save-time shortcuts check doesn't reach it: each keymap it saves failed to load, so `save` returns that load error first (`:806`). |
| S2-D8 | `crates/editor-model/src/lib.rs:809`–`:823`, `:152`–`:169` | A failed Save As or New leaves an empty folder behind. |
| S2-B3 | `crates/editor-model/src/stroke.rs:61`, `desktop/src/canvas.rs:33`–`:55` | Canvas and stroke coordinates are `f32`, so cell positions lose precision past about 2^21 to 2^24 cells. Far past today's map sizes. |
| S2-B4 | `desktop/src/canvas.rs:540`–`:566`, `shortcuts.rs:550`–`:558` | In Inspect mode an Undo in the same frame as a click is dropped. |
| S2-B5 | `desktop/src/input.rs:168`–`:171`, `:209`–`:214` | Each focus loss clears the held keys twice. The `WindowFocused(false)` arm clears them in the same frame, then Bevy's `KeyboardFocusLost`, written in its `Last` schedule, arrives a frame later and `blur` pushes a second `WindowFocused(false)` to egui. That next frame then counts as interrupted too, which cancels a stroke or press started in it. |
| S2-B6 (Low) | `desktop/src/canvas.rs:709`–`:712` | A middle-drag pan isn't cancelled when the window loses focus. |
| S2-B8 | `desktop/src/selection.rs:47`–`:63` | `Selecting.chosen` keeps selections for maps that were deleted. Map Delete doesn't clear it (`dialogs.rs:541`–`:549`). |
| S2-C2 | `desktop/src/preview/live.rs:155`–`:157` vs `preview/route.rs:59`–`:62` | Live Preview skips every transition without a stair flight, so it never takes a portal, and an abstract stair or an invalid stair run reads only as "no path this way". The scripted tour picks a link by its destination, so it follows portals. The catch-all arm at `live.rs:139` can't be reached. |
| S2-C4 | `desktop/src/bench.rs:36`–`:37` | The counting global allocator is always installed, not only for benchmarks. |
| S2-C5 | `desktop/src/main.rs:385` | In a `--features remote` build, the remote (BRP) plugin is active during capture, tour and bench runs whenever `BDRPG_REMOTE` is set. |
| S2-C6 | `desktop/src/preview/route.rs:135`–`:137`, `:79` | A tour that can't start prints Rust debug text, such as `cannot start route: Blocked(...)`. The `:79` arm also prints debug text, but it can't be reached: the tour only follows links that start at the walker. The status bar's own debug arm is PA-I3. |
| S2-C8 | `desktop/src/bench.rs:117`–`:122`, `:242`–`:251` | The bench report's "N edits" counts every timed edit, rejected ones included, because the timing starts before the result is known (for example `:147`–`:150`). The "rejected or incomplete" count beside it overlaps it. |
| S2-M2 | `crates/editor-model/src/stroke.rs:466`, `:190` | Opening strokes don't track running out of IDs the way wall strokes do, and `out_of_ids` has no desktop caller. |
| S2-M6 | `crates/editor-model/src/lib.rs:533`–`:542` | `set_smooth_uphill` sends an unknown ID on to the kernel, because the floor checks only run when the floor exists. It also refuses whenever the active elevation is read-only, even for a floor whose own elevation is editable. |
| S2-M7 | `crates/editor-model/src/lib.rs:635`–`:639` (`remove`) vs `:643`–`:649` (`cut`) | Both check that the plan was made on the current map and revision. Only `cut` also plans again and refuses a plan that now differs, for example after the active elevation changed. The same plan can then be refused as stale for Cut and go through for Delete. |
| S2-P2 | `.github/workflows/verify.yml:38`–`:43`, `.github/workflows/desktop.yml:56`–`:64`, `tools/verify.sh:241`–`:248`, `tools/verify-desktop.sh:5` | CI, `verify.sh` and `verify-desktop.sh` each run a different set of checks. The Playwright workshop test runs only in CI. Desktop fmt, clippy and the `--features remote` build and tests run only in the desktop workflow. Release-mode desktop tests run only in `verify-desktop.sh`. |
| S2-P9 | `src/storage/create.rs:89` vs `src/storage.rs:71` | One compares names case-sensitively and the other doesn't. |
| S2-P10 | `src/storage.rs:187` | The error text during sidecar recovery points the user at the wrong cause. |

### Inefficient

| # | Where | What |
|---|---|---|
| S2-M3 | `src/dungeon.rs:163`–`:176`, `:286`–`:298` | Transitions, stair runs (a `BTreeSet`) and the layout are copied whole for every edit and undo snapshot; an erase is O(N × (T + A)). |
| S2-M8 | `crates/editor-model/src/clipboard.rs:109`–`:129`, `:694`–`:730` | Selection reads scan the whole map. |
| S2-P3 | `src/storage.rs:101`–`:110`, `:157`–`:204` with `src/project.rs:373`–`:383` | Finding a free `project.unreadable-N.json` name encodes and syncs once per taken name, and a directory at a candidate name stops the search. |
| S2-P4 | `src/project.rs:340`, `:645` | Every Save fully decodes the destination project first. |
| S2-P5 | `src/storage.rs:70`, `src/storage/copy.rs:287`, `src/storage/create.rs:88` | A crash leaves `.bdrpg-*-PID-*.tmp` files, or a staging folder for New, that nothing cleans up. |

### No longer needed or untested

| # | Where | What |
|---|---|---|
| S2-P7 | `src/workshop_abi.rs:9`–`:69` | The `#[no_mangle]` workshop exports are compiled into native builds too. A wasm-only `cfg` would break `tests/kernel.rs:54`, which uses `bdrpg::vector` natively, so it needs a small split first. |
| S2-M5 | `crates/editor-model/tests/session.rs`, cap at `src/dungeon.rs:464` | No `Session` test goes past the 50-step undo cap, where PA-E7 shows. |
| S2-M4 | `crates/editor-model/tests/session.rs:294`–`:317` | `smooth_paint_default…` doesn't reach what its name claims: both its fill and its stroke run out of IDs before the batch with the preferences reaches the kernel. |
| S2-D7 | `desktop/src/dialogs.rs:392`, `:405`, `:442`, `:472`, `:492`, `:523` | No tests drive the Picking, Path, Unsaved, Replace, Recover or Delete dialogs end to end (the new S2-D1 test is the first for Unsaved). The two Delete tests (`workspace.rs:3854`, `:3871`) open the dialog but never confirm it. |
| S2-K3 | `src/navigation.rs:127`, `:798` | `FollowError::WrongOrigin` has no test. |
| S2-P6 | `src/metrics.rs:25`, `:46`; `tests/traversal.rs:338` | No test combines the maximum dimensions. The bounds test sets one maximum at a time, and no test uses the largest cell width. |

S2-C3 (Pause kept showing the old blocked text) is already fixed on master by ad18a04.

### More implicit state machines

45. **Selection** (`desktop/src/selection.rs:47`–`:63` `Selecting`). Each map has no selection or one in `chosen`. A drag is a second state, `marquee`: None → Some on a press with the Select tool (`canvas.rs:785`) → extended while the pointer moves → on release, `finish_marquee` (`selection.rs:134`) replaces that map's selection, or clears it when the area holds nothing. A drag that ends on another map is dropped. Paste mode is a third: `pasting` turns on with Paste (`:585`), and `press` holds a press on the map until its release places the copy (`:166`–`:172`, `place` `:606`). Paste again, Escape, a new brush, the palette or Inspect turn paste mode off (`:591`–`:594`, `canvas.rs:581`–`:584`, `shortcuts.rs:58`). Focus loss, an open dialog or a map switch drops a drag or a press but keeps paste mode (`interrupt`, `selection.rs:103`; `main.rs:515`–`:518`). Escape cancels a drag first, then paste mode (`selection.rs:109`). `copies` (`selection.rs:61`) goes up with every copy and cut, so a cached placement can't outlive its clipboard. Gap: `chosen` survives map deletion (S2-B8).
46. **Clipboard** (`crates/editor-model/src/lib.rs:129`, `Option<(Clipboard, Orientation)>`). Empty → held on Copy (`:560`), or on a Cut that commits (`:643`); a refused cut keeps the old one. A new copy replaces it and resets the orientation. Rotate and Mirror turn the copy and its orientation together (`:581`, `:590`). Paste (`:607`) never empties it, so one copy pastes any number of times, into any map of the session. It holds no source map or revision. New and Open drop it with the session. No gap found.
47. **Keyboard focus** (egui's focused widget, read in `route_native`, `desktop/src/shortcuts.rs:426`). Nothing focused, a text field focused, or another widget focused. Tab and Shift+Tab move focus between widgets, Escape clears it, and a press elsewhere takes it away (egui). With nothing focused, shortcuts run. A focused text field keeps its keys, after AltGr text is cleaned up (`:447`–`:453`). With any other widget focused, every shortcut is skipped and Space or Enter presses that widget (`:431`, `:447`). Gap: S2-B1.
48. **Keymap source** (`desktop/src/shortcuts.rs:733` `Keymap.path`). Set once at start (`from_path`, `:752`): Ok(path) when the config path resolves and the file is absent or valid; Err(reason) when there is no config folder, the file is invalid or sits inside the project, or the run is a capture (`for_capture`, `:740`). It never changes after that, and New and Open keep it (PA-I9). With Ok, Save in the Shortcuts dialog writes the file, but refuses if the file changed on disk since it was read (`:807`–`:809`). With Err, the bindings are the defaults and Save always fails with the load error (`:806`), so a fixed file needs a restart. `notice` (`:736`) tells which newer shortcuts moved, once, in the first status message (`main.rs:258`).
49. **Pending step** (`desktop/src/dialogs.rs:82` `After`: Quit, New(path) or Open(path)). It rides inside `Dialog::Unsaved` (`:38`), `Dialog::Recover.then` (`:43`) and `NewCopy.then` (`dialogs/copy.rs:10`). `request` (`dialogs.rs:161`) runs it at once when nothing is unsaved, otherwise opens Unsaved with it. In Unsaved, Discard runs it; Save goes to `save` (`:207`) or, for a bound copy, `copy::save_inside` (`copy.rs:25`), and either runs it only when nothing is left unsaved. On the way, a graded project hands it to Create copy (`dialogs.rs:215`) and an unreadable destination hands it to Recover (`:236`). It is dropped by Cancel, a failed save (`:244`–`:257`), a save that leaves edits unsaved, an unsynced Create copy (PA-I1) and a window close (PA-B2, S2-D9).
50. **HeldKeys latches** (`desktop/src/input.rs:202` `HeldKeys`). `uninterrupted` is Some(key) after a fresh press of a key not already held (`:237`), and None after that key's release, any modifier change (`:286`) or a blur; another key's press replaces it. Preview Run repeats only while it still names the Run key (`shortcuts.rs:790`). Except on macOS, a key pressed while Super is held is latched as a `SystemKey` modifier until its release (`input.rs:281`), so it stays ignored after Super goes up. Gap: each focus loss blurs twice (S2-B5).
51. **Palette first frame** (`desktop/src/palette.rs:15` `Popup`). A new popup has no bounds (`:51`–`:58`). Until its first draw sets them, `dismiss` ignores pointer events and only Escape closes it (`:64`–`:69`), so the press or right-click that opened it can't also choose or dismiss. After that, `pressed` holds a press on a brush slot. A release on the same slot within click distance and time chooses that brush; a press outside the popup, or any release outside it, dismisses it (`:71`–`:104`).
52. **Remote control** (`desktop/src/remote.rs:67`–`:93`, added at `main.rs:385`). Decided once at startup, with no later change: off in a build without `--features remote`; off when `BDRPG_REMOTE` is unset, empty or "0" (`remote.rs:22`); off with an error when `BRP_EXTRAS_PORT` is invalid, the port is taken, or Bevy's render app already exists (`install`, `:108`); otherwise on. Gap: it is added for capture, tour and bench runs too (S2-C5).
53. **Per-link solver choice** (`src/navigation.rs:564`–`:588`). Each walk or door link is judged once per compile, by one of three paths: the profiled route against the exact scene when `profiles.walk` covers both ends (`:575`–`:578`), the exact grid walk when the seam marked the pair (`:579`–`:581`), or the legacy sweep otherwise (`:568`–`:574`). Without `precise` (entry 36), every link takes the legacy sweep. Floor occupancy makes the same kind of choice per floor (`:536`–`:557`). The choice isn't recorded, so a result can't say which solver made it, and S2-K1 shows the two can disagree at an exact touch.
54. **Seam worklist** (`src/navigation/seam.rs:17`–`:73`). Each unprofiled floor is queued at most once (`seen`, `:26`–`:32`); profiled floors never are. Seeding queues both ends of every neighbor link that touches a profiled floor, and both ends of an unprofiled pair whose exact grid walk crosses a changed surface, which also marks that pair as an exact walk (`:33`–`:49`). Each popped floor gets an exact standing check (`:52`–`:56`). If that agrees with the legacy occupancy, the floor stops there. Otherwise the exact result replaces the occupancy entry, a clear → blocked change records a blocked landing (`:59`–`:66`), and every link out of the floor becomes an exact walk and queues its far end (`:67`–`:71`). It ends when the list is empty. Gap: entry 38 (only a clear → blocked change can refuse a stair).
55. **Workshop import generation** (`editor/app.js:445` `latestImport`). Each chosen file takes the next number (`:449`). After the file is read, an import whose number is no longer the latest returns without applying (`:454`) or reporting an error (`:466`), so only the newest file applies. No gap found.
56. **Bound-copy save** (`src/storage/copy.rs:109` `SavedCopy::save`, `:204`–`:229`). In order: the copy belongs to this open project (`:114`, NotSaved) → the folder is still the bound one (`visible_directory`, Changed) → lock the folder without waiting (`:210`, NotSaved, shown as "busy") → the manifest is unchanged since open or the last save (`current`, Changed) → encode, stage and sync a temp file (NotSaved) → check the manifest and folder again (Changed) → rename it over `project.json` (NotSaved) → remember the new file and bytes → sync the folder, whose failure comes back as `Ok(Some(err))`, not as an error (`:228`). Any early return removes the staged file (`Pending` drop, `:320`–`:327`). Gap: PA-B3 (an I/O error in the checks reads as Changed).
57. **Create-publish phases** (`src/storage/create.rs:127`–`:169` `publish`, called from `create_project` `:36`). The destination folder and its `project.json` must not exist (`:143`, `:146`) → stage a hidden `.bdrpg-new-*` folder, mode 0700 (`stage`, `:85`) → write and sync a temp manifest inside it → rename it to `project.json` there and point the pending guard at the new name (`:157`–`:158`) → sync the staged folder → rename it to the destination without replacing (`:161`) → mark both published. A failure before the last rename removes the manifest and then the folder (`PendingFile` and `Staging` drops). `create_project` then syncs the parent, and only that failure gives `CreatedButUnsynced` (`:42`–`:46`), when the project is already complete. No gap found beyond entry 43.

## Suggested follow-ups

1. Decide PA-I1 (should an unsynced copy still quit or open, like Save?) and PA-B2 (should closing the window keep an open dialog?). The S2-D1 fix already uses the Save rule for an in-place copy save with a pending step, so the PA-I1 decision covers that path too.
2. Make PA-B1 hold by itself in `Session::commit`.
3. After #114 and #115 merge (they touch the same files): PA-I2, PA-I3, PA-I8, PA-I9, PA-I11, PA-I12 (document or reorder), PA-E1, PA-E4, PA-E7, PA-N5, and PA-I10 with PA-N3 (drop the dead `subdivisions` and `legacy_faces` plumbing, which reaches `src/navigation.rs`).
4. Small, independent cleanups you can approve as a batch: PA-N4, PA-N6, PA-N7, PA-I15, PA-I16, PA-I17, PA-E5, PA-E6, PA-B4.
5. Decide PA-B3: a clearer message when a copy save fails on an I/O error.
6. Second pass, needing your choice first: S2-B1 (which shortcuts a focused button lets through), S2-B2 (cancel a stroke whenever a dialog opens), S2-C1 (should a key pressed during a Preview step wait for the step to finish), S2-K1 and S2-K2 (kernel results change), S2-D2 (keep view toggles across New and Open), S2-D3 (New prefill), and storage policy for S2-P3, S2-P5 and S2-P8.
7. Second pass, after #115 merges (it touches `main.rs`, `canvas.rs`, `workspace.rs`, `src/navigation.rs` and the editor model): S2-B3, S2-B4, S2-B6, S2-B7, S2-C5, S2-D5, S2-D9, S2-M6, S2-M7, S2-K3.
8. Second pass, small and in files #115 doesn't touch, so they can go ahead now as a batch you approve: S2-B5 (`input.rs`), S2-B8 (`selection.rs`), S2-C2 and S2-C6 (`preview/live.rs`, `preview/route.rs`), S2-C4, S2-C7 and S2-C8 (`bench.rs`).

## Independent review

Round 1 (head `ef3065f`): PASS WITH FOLLOW-UPS, nothing at Medium or higher. The reviewer ran `tools/verify.sh` and the desktop tests on the head (240 and 197 passed), matched the test counts on master, and checked that saved `project.json` bytes are identical before and after the `Manifest` change. Its nine Low findings (wrong or past-the-end line citations, the wrong `open_with_source` item, overstated wording, the "latent" heading, #90 listed as open, a leftover `#[serde(default)]`, ID clashes and traceability, evidence wording) and its one suggested addition (PA-E7) are fixed in this document and `src/project.rs`. The full report is on pull request #116.

Rounds 2 and 3 reviewed the second pass and the S2-D1 fix. Their findings (citations, follow-up grouping, more tests, the Save As hint and before and after screenshots) are fixed in this document, `desktop/src/dialogs/copy.rs` and the evidence folder above. The reports are on pull request #116.
