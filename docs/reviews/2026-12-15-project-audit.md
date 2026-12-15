# Project audit and implicit state machines (2026-12-15)

Read on master 9310136. Scope: the Rust kernel (`src/`), the editor model (`crates/editor-model`), the native editor (`desktop/`), the browser workshop (`editor/`), `tools/`, CI and the docs that describe them. Line numbers are on 9310136.

Open pull requests #114 (selection and clipboard), #115 (comparison overlay) and #91 (shortcut and Outliner draft) touch `desktop/src/{main,canvas,workspace,dialogs,shortcuts,input,palette,capture,bench}.rs`, `desktop/src/workspace/inventory.rs`, `crates/editor-model/src/{lib,stroke}.rs`, `src/navigation.rs` and several docs. Findings in those files are listed, not fixed, so the open work doesn't conflict.

## What was checked

- Every desktop source file, the editor model, the passage model and Wasm exports, `dungeon.rs`, `spatial.rs`, `chunked.rs`, `records.rs`, `metrics.rs`, all of `navigation/` (`collision`, `exact`, `grade`, `profile`, `seam`), `layout.rs`, `project.rs`, `project/graded.rs`, `storage.rs`, `storage/{copy,create}.rs`, the workshop scripts and `tools/`.
- `tools/verify.sh` (kernel tests, examples, walk routes, workshop tests, scratch cleanup) passed on this branch.
- `cargo test --locked` in `desktop/`: 197 passed on master. Clippy runs with `-D warnings` in CI, so there are no lints to clean up. Clippy doesn't flag public items that only tests use; those are listed below.
- Every dependency in the three manifests is used. Every relative link in the Markdown docs resolves. Every tool in `tools/` is referenced.

## Fixed in this pull request

Only two small things were certain enough to change without a decision from you:

- `src/project.rs:70`: `Manifest` derived `Deserialize` with `deny_unknown_fields` and marked `metadata` `#[serde(default)]`, but it is only ever written. Reading goes through `CopyManifest`, `Versions` and `Header`. The derive and both read-only attributes are removed; saved bytes are unchanged.
- `src/navigation/exact.rs:3`: the module comment said profile legs divide Y by the cell width. `Profiles::den` (`profile.rs:151`) divides by twice the cell width. The comment now says so.

Every other candidate that looked broken on a first read turned out to be unreachable or deliberate on a closer one, changes behavior, or sits in a file an open pull request is changing. The items below are the ones a decision or a test should settle.

Identifiers start with PA- (project audit) so they don't clash with the `docs/reviews/I*.md` review series. Once you decide on an item, it can get a row in `docs/AUDIT-FOLLOW-UP.md`.

## Broken

PA-B2, PA-B3 and PA-B4 can happen today. PA-B1 can't be reached yet; nothing enforces that.

| # | Where | What | Why it matters |
|---|---|---|---|
| PA-B1 (latent) | `crates/editor-model/src/lib.rs:516` with `src/dungeon.rs:463` | `Session::commit` always takes a new revision and pushes the old one onto `Revisions::undone`, but `UndoLog::commit` adds no undo step when the batch leaves the map unchanged. | If an edit batch ever changes nothing, the revision changes while the history doesn't, and the next undo pops the wrong revision. Today every caller filters no-op batches first (the comment at line 515 says so), so I found no way to reach it. A debug assertion or comparing the map before and after would make the contract hold by itself. |
| PA-B2 | `desktop/src/main.rs:362` (`guard_close`) with `desktop/src/dialogs.rs:153` | Closing the window calls `dialogs::request(After::Quit)`, which replaces whatever dialog is open. | With unsaved map edits, an open Save As path, Recover choice, Delete confirmation, folder picker (its portal request is dropped) or Shortcuts dialog is replaced by the unsaved-changes prompt, and Cancel returns to no dialog. With no unsaved map edits, the app quits at once, losing unsaved changes in the Shortcuts dialog. |
| PA-B3 | `src/storage/copy.rs:171`, `:172`, `:213`, `:221` | Any I/O error while checking the bound copy (too many open files, EIO, permission denied) becomes `CopySaveError::Changed`. | The user is told the copy "changed outside the editor" when it hasn't. Reachable only on an I/O failure, and nothing is lost: the save is refused. |
| PA-B4 | `tools/capture-native.sh:139` | The `CAPTURE_SIZE` resize request isn't checked afterwards (the float request is, at `:145`). | A capture at the wrong window size isn't refused: the script exits 0, though its JSON records the actual size (`:186`). |

## Inconsistent

| # | Where | What |
|---|---|---|
| PA-I1 | `desktop/src/dialogs/copy.rs:114` vs `desktop/src/dialogs.rs:253` | After Save with an unconfirmed disk sync, the pending Quit, New or Open still runs and the warning goes to the status message (or stderr when quitting). After Create copy with an unconfirmed sync, the warning dialog shows and the pending Quit, New or Open is dropped, so the user has to ask again. One rule should cover both. |
| PA-I2 | `desktop/src/workspace.rs:517`, `:525`, `:532` | In the Map List context menu, **Open** checks `inventory::allowed` (focus, no dialog, no rename, palette closed, no blocked map press), but **Rename**, **Delete…** and **Add map** don't, and none of them cancels a stroke in progress. |
| PA-I3 | `desktop/src/workspace.rs:920` | The status bar's last arm prints `Start unavailable: {err:?}`, Rust debug text. `try_preview` only returns `MissingStart` or `Blocked`, which have their own arms, so it can't show today. A plain sentence would keep it safe if `FollowError` grows. |
| PA-I4 | `desktop/src/preview/panel.rs:338` | A step takes 0.24 s ÷ speed and a stair 0.44 s ÷ speed, but a turn always takes 0.16 s, whatever the **Preview movement speed**. |
| PA-I5 | `desktop/src/diagnoses.rs:23` | The Diagnostics filter and Overlays menus list kinds in `Kind::ALL` order, with **Start** last. The list itself puts start problems second, after a rejected edit (`Session::diagnostics`). |
| PA-I6 | `desktop/src/bench.rs:84`, `:247` | `--bench fill` and `--bench pan` measure history with paint strokes and report "paint strokes". Pan pays for that measurement at startup without needing it. |
| PA-I7 | `src/spatial.rs:75`, `:206` | `Elevation::meters` and `Cell::center_meters` always use `Dimensions::default()`, so they give wrong heights on a map with custom dimensions. Only tests call them; the compiled map uses `Dimensions` from the map. Already recorded as architecture candidate 5 in `docs/development/MANAGER-HANDOFF.md`. |
| PA-I8 | `desktop/src/main.rs:174`, `:408` | `Editor::was_focused` is written just before it's read each frame, so it means "focused this frame", not "was focused". |
| PA-I9 | `desktop/src/main.rs:222` with `desktop/src/shortcuts.rs:399` | Opening another project resets the session, tabs, canvas, Preview and dialogs, but keeps the shortcuts loaded for the first project. The check that refuses a shortcuts file inside the project folder only ran for the first one. |
| PA-I10 | `src/navigation/grade.rs:89` | `floor_extent` multiplies by `subdivisions` and then divides by it, so the parameter has no effect except a small float error when `cell_mm / subdivisions` isn't exact. It is threaded through `Rise::new`, `walk_route`, `step_risers` and `CompiledMap::walk_route` (`navigation.rs:727`). |
| PA-I11 | `src/navigation.rs:759`, `:761` | `try_preview_at` returns `FollowError::MissingStart` for a chosen floor that doesn't exist, which isn't a missing start. `desktop/src/preview/live.rs:88` tells the two cases apart with `at.is_none()`, so the caller has to know how the error is produced. |
| PA-I12 | `src/navigation.rs:498`, `profile.rs:36` | A ramp that conflicts with a stair flight is marked `LegacyFlight` before junctions are removed. A ramp that is both is reported as `LegacyFlight`, and removing it can leave its perpendicular partner as an `Inferred` ramp that would otherwise have been a `Junction`. The order may be intended; nothing documents it (entry 35). |
| PA-I13 | `src/navigation.rs:345` | The exact solid heights for door sections are worked out again with an `i == 2` (lintel) index check, which depends on the order the sections are listed in `boundary_blocks` (`:90`). |
| PA-I14 | `src/navigation.rs:511` with `collision.rs:12` | The exact scene adds inclined floor halves after all flat surfaces, while the legacy scene's documented tie-break order is boundaries, walls, surfaces, treads. When two contacts tie, the two solvers can name different causes. |
| PA-I15 | `src/storage/copy.rs:251`, `:291` vs `src/storage.rs:178` | A save inside a bound copy recreates `project.json` with mode 0600; every other save keeps the existing file's mode. |
| PA-I16 | `editor/app.js:416` | In paint mode the workshop ignores keys typed into an input, select or text area; in passages mode it doesn't, so Ctrl+Z undoes the passage map and W/S/arrows walk while an inspector `<select>` has focus. |
| PA-I17 | `tools/capture-native.sh:28` | The script checks for Hyprland and grim but not for Python 3.11, which `hashlib.file_digest` needs; an older Python fails only after the PNG is written. |
| PA-I18 | `tools/verify.sh:34` | The comment `walk STATUS EXPECTED ARGS...` sits above `run_example`, not `walk`. (#115 also changes this file.) |

## Inefficient

| # | Where | What |
|---|---|---|
| PA-E1 | `crates/editor-model/src/lib.rs:299`, `:697` | Every map switch recompiles that map from scratch, and switching back recompiles it again. Keeping the compiled map in the tab state would make tab switches instant on large maps. |
| PA-E2 | `desktop/src/workspace.rs:687`, `desktop/src/canvas.rs:587`, `:848` | `Diagnostics::refresh` runs three times per frame. It returns early when nothing changed, so the cost is small. |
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

1. **Dialog flow** (`dialogs.rs:19` `Dialog`, `:74` `After`, `:49` `Purpose`; `dialogs/copy.rs:6` `NewCopy`). States: none, Unsaved(After), ChooseFolder → Picking(task) → Path(text, error), Replace, Recover, CreateCopy(then), CopySyncWarning, Delete, Shortcuts. Transitions: `request` → Unsaved when the session has unsaved edits, otherwise `perform`; Unsaved → save → `perform(After)`; Save on a graded project → CreateCopy(then). Gaps: PA-B2 (window close overwrites any state), PA-I1 (the unsynced copy drops `then`), Save before replace with a pending `then` reports only a message.
2. **Quit** (`main.rs:186` `quit`). false → true only through `perform(After::Quit)`; read by the exit system. One-way.
3. **Map rename** (`main.rs:189` `Rename { id, text, started }`). None → Some on Rename or Add map; commit when the field loses focus; Escape cancels. If the renamed map disappeared while renaming, the state would stay and block shortcuts; Delete is a modal dialog, so I found no path to it.
4. **Map List vs Outliner** (`main.rs:182` `inventory: Option<Inventory>` with `canvas.rs:292` `Inspection.picking`). None = Map List; Some = Outliner. Diagnostics, Inspect and Outliner clicks open it; the panel toggle closes it. `Inspection.picking` and `Inspection.reveal` are public flags that diagnostics, inventory and canvas each set directly.
5. **Map List click recognizer** (`workspace.rs:357` `MapListClicks { held, last }`). Idle → held on press → Inspect on release; a second release on the same row → Open. Reset on tab sync.
6. **Map tabs** (`workspace/tabs.rs:25` `MapTab.saved: Option<TabState>`). The active tab has `saved = None`; inactive tabs hold view, elevation, list row and diagnostic choice. `switch_tab` saves the active one and `sync_tabs` restores; deleting a map drops its tab.
7. **Camera** (`canvas.rs:278`). Initial → FrameMap or FrameSelection(rect) → Manual(view) on pan or zoom. `View.min_zoom` (`:36`) drops below `MIN_ZOOM` after fitting a large map, which is what makes "Zoom in to edit" reachable.
8. **Quick Tool Palette** (`canvas.rs:285`, `palette.rs:19`). Closed → Requested (key or right click) → Open(popup) → Closed when chosen or dismissed. Inside Open, `Popup.pressed` tracks a press in progress.
9. **Map press and stroke** (`canvas.rs:359` `cancelled_secondary`, `:367` `drawing`, `:368` `blocked_map_press_pass`, `:369` `map`, with `Session.stroke`). Idle → drawing when a press starts a stroke → commit on release, or cancel on secondary press, focus loss, Escape or a map change. `blocked_map_press_pass` stores a frame number, so a click that closed a menu can't start a stroke in the same frame; `cancelled_secondary` keeps a cancelled press from restarting until the secondary button is released.
10. **Inspection cycling** (`canvas.rs:292` `Inspection.targets`, `previous`). Repeating a click at the same spot cycles through the hits; moving, zooming, changing elevation or revision resets it. A click on empty space clears the selection.
11. **Elevation field draft** (`workspace/elevation.rs:16` `Draft { pass, base, text, edited }`, kept in egui temp data). Absent → fresh draft on focus → edited → committed on Enter, Tab or focus loss, cancelled by Escape, dropped on window focus loss. A map press commits the draft before the stroke uses the elevation.
12. **Outliner index** (`workspace/inventory.rs:13` `Inventory.source`). Rebuilt when the map or revision changes; scroll resets when the map changes.
13. **Diagnostics selection** (`workspace/diagnostics.rs:27`, `:19` `Choice`). `source` (map, revision, rejection) invalidates the rows; `inspected` is `None` for Map List, `Some(None)` for the map itself and `Some(Some(target))` for an object; `choice` remembers which of several matching problems was picked and survives only the same revision.
14. **Shortcut recording** (`shortcuts.rs:470` `ShortcutDialog.recording`). None → Some(row) on Record → None on a key, Escape or a conflict error.
15. **Held keys** (`input.rs:142` `HeldKeys`). Modifier and pressed-key maps follow press and release; `uninterrupted` holds a key with no other key since its press (for tap actions). Focus loss clears it.
16. **Preview playback** (`preview/panel.rs:12` `Playback`, `:26` `Walk`). Not started → walking (Play or Play here) ⇄ paused (Pause, Resume) → not started (Stop, or the map or revision changes in `sync`). Inside a walk: `Motion` (moving between anchors, finishes when elapsed ≥ duration), `Bump` (a 0.18 s nudge after a refusal at a wall, only once motion ends), `blocked` (the last refusal reason, cleared by the next successful step), `run_held` (repeat Run while held; cleared by any other command, a failed Run or pause), `Look` (`:41`; a drag on the image, released to face forward). Pausing clears look, bump and run.
17. **Preview texture cache** (`preview.rs:20` `View.image`, `sampling`). Re-rendered when the pose or sampling changes.
18. **Scripted tour** (`preview.rs:62` `Tour.index`, `drawn`) with **capture job** (`capture.rs:17` `Job.frames`). Settle 12 frames → screenshot → save → advance the tour and restart the count, or exit; over 240 frames or a close request exits with an error.
19. **Benchmark script** (`bench.rs:63`). Warmup → phases per stroke (begin, extend, finish or fill, undo) → report; `pending` and `undo_frame` mark frames near a commit.
20. **Redraw after resize** (`main.rs:347`, a `Local<u8>` counter set to 2 and counted down).

### Editor model (`crates/editor-model`)

21. **Session save state** (`lib.rs:86`): `saved` per map, `unsaved` set and `maps_changed`. A commit, undo or redo marks the active map unsaved or saved by comparing it to the saved copy; add, rename and delete set `maps_changed`; any save clears all three.
22. **Graded copy binding** (`source_has_v3`, `saved_copy`). An unbound graded project must Create copy; after that, Save writes only inside the bound copy. `needs_copy` and `has_bound_copy` read the two flags.
23. **Revisions** (`lib.rs:112` `Revisions { current, undone, redone }`), which shadows each map's undo log with numbers from `last_revision`. Gaps: PA-B1, and `undone` isn't capped at 50 like the undo log (PA-E7).
24. **Stroke** (`stroke.rs:105`): none → active on press → extended → committed or cancelled. Undo during a stroke cancels the stroke instead of undoing. Inside it: `AxisLock` (`:51`) Off or Pending → X or Z after 0.25 cells, `walked` (the first corner step resets the press stamp) and `exhausted_at` (out of IDs, reported on commit).
25. **Rejection** (`Session.rejection`). Set by a failed commit or fill; cleared by any refresh (commit, undo, redo, map switch).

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

## Suggested follow-ups

1. Decide PA-I1 (should an unsynced copy still quit or open, like Save?) and PA-B2 (should closing the window keep an open dialog?).
2. Make PA-B1 hold by itself in `Session::commit`.
3. After #114 and #115 merge (they touch the same files): PA-I2, PA-I3, PA-I8, PA-I9, PA-I11, PA-I12 (document or reorder), PA-E1, PA-E4, PA-E7, PA-N5, and PA-I10 with PA-N3 (drop the dead `subdivisions` and `legacy_faces` plumbing, which reaches `src/navigation.rs`).
4. Small, independent cleanups you can approve as a batch: PA-N4, PA-N6, PA-N7, PA-I15, PA-I16, PA-I17, PA-E5, PA-E6, PA-B4.
5. Decide PA-B3: a clearer message when a copy save fails on an I/O error.

## Independent review

Round 1 (head `ef3065f`): PASS WITH FOLLOW-UPS, nothing at Medium or higher. The reviewer ran `tools/verify.sh` and the desktop tests on the head (240 and 197 passed), matched the test counts on master, and checked that saved `project.json` bytes are identical before and after the `Manifest` change. Its nine Low findings (wrong or past-the-end line citations, the wrong `open_with_source` item, overstated wording, the "latent" heading, #90 listed as open, a leftover `#[serde(default)]`, ID clashes and traceability, evidence wording) and its one suggested addition (PA-E7) are fixed in this document and `src/project.rs`. The full report is on pull request #116.
