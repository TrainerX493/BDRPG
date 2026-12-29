# #334 actual-native evidence scaffold (source-derived, NOT executed)

Prepared against exact base `005b4cf9f46a5f7132a005a1939452ed368b5b4e`. This is only advance planning; no native launch, compiler or test has run. The independent actual reviewer must inspect the implementation and owner decision, update the provisional controls/coordinates if necessary, and execute/retain the full evidence. No code here is in the product worktree.

## Original synthetic fixture

`make_fixture.py` generated `fixture/project.json`, two version-2 maps matching `src/records.rs`, `src/project.rs`, and the structure in `fixtures/project-v2.json`. No private project was consulted. SHA256 fixture `9d118fc000b919012f0be31d7e8ca1322f0f9ad12420c9e1e05a6bad41e65efe`. The editable display uses stored ticks divided by 100; the original CLI uses ticks divided by 10 (`--elevation 0.3` => UI 0.03; 0.44 => 4.4). At `elevation_mm=250` a tick is 25 mm.

| map | ID | (x,z,ticks) | UI elevation/role |
| --- | --- | --- | --- |
| 1 | 10 | (0,0,3) | .03 centre, Start East |
| 1 | 11 | (-1,0,31) | .31 west rise (.28 above centre) |
| 1 | 12 | (1,0,44) | .44 east rise (.41 above centre) |
| 1 | 20,21,22 | (-1,-2,13),(0,-2,33),(1,-2,13) | unrelated separate branch |
| 2 | 100 | (0,0,3) | .03 unsupported-target anchor |
| 2 | 101 | (1,0,74) | east .71 above, exceeds .70 limit |
| 2 | 102,103 | (0,1,23),(0,1,33) | stacked south, ambiguous |
| 2 | 104 | (0,-1,13) | north single valid neighbour (guard/sentinel) |

Map 1 initially explicit Step pairs 10–11, 10–12, Ramp 20–21 and Step 21–22. Wall #1 north of #10, Door #2 east of #20. Nondefault wall height 3250 mm, door height 2250 mm; defaults for other dimensions. No automatic exterior walls, ceiling/overlapping floor or custom surfaces in main route. Map 2 only [100,104,step]; west absent. High-water marks fixed, no custom objects/transitions, no legacy `smooth_uphill`. Empty row separates the unrelated branch, and a different map isolates invalid stack examples. Main route should remain walkable on both finishes; this is a source-derived expectation, not yet a proven runtime result. If route rejects, diagnose exact cause and keep the failed receipt; do not lower body/step constraints or switch fixture only on one side.

## Native acceptance matrix

Each of four matched `1280x720@1`, `1280x720@1.5`, `1366x768@1`, `1366x768@1.5` uses the exact same fixture copy, size/scale, native editor, no owner desktop. Each **base** `main` and **candidate** `main` run has an actual physical-mouse calibration, before and after hover/real input+saved captures. Do not use screenshot-only evidence, in-memory egui or `remote-control` as proof of native input. The independent actual reviewer must run the normal real guarded release at actual GitHub trial parents plus a matching base release; pin `git rev-parse`, binary SHA, renderer/GPU, `result.json`, actions.jsonl, calibration JSON/captures, input script SHA, and saved raw bytes + normalized hashes. All controls must appear/fit/read correctly in these windows, including focus/toolbar wrap and unchanged existing Floor settings. Confirm current `master` and actual trial, rather than assume this pinned planning base is still current at integration.

Provisional selected mode A (confirm decision): Floor's new unchecked **Finish only** uses exact selected active elevation solely to identify a floor endpoint, no height application; same Steps/Ramps selector, edge selected inside that endpoint's tile nearest side, no new radial sector or Fill change. The test code assumes this mode. If owner instead chooses visible-floor targeting or different gesture, adjust tests to the actual approved contract (do not call a mismatch a pass), retain every preservation and intended-pair assertion.

| case | Native sequence | Assert exact saved model/history |
| --- | --- | --- |
| master contrast | Ctrl+F, keep ordinary Floor, pick Ramp, at .03 drag inside east side of #10 | baseline valid #326 behavior paints 10–11 AND 10–12 Ramp; ordinary paint cannot choose only east from centre; Undo then Redo exactly restore both; full unchanged records aside those two pairs |
| candidate primary | Ctrl+F, enable Finish only + Ramps; at .03 hover/short drag EAST side **inside centre tile** (#10), then release | only 10–12 Ramp, 10–11 remains Step; IDs, all floor stored ticks, all boundaries/wall & door dimensions, unrelated finishes/metadata/start/allocations unchanged; actual save produced |
| candidate absent anchor | with east Ramp saved, type .20, press Enter, click same centre-east; save | no effect; does not move .03 #10 or allocate. One Ctrl+Z still undoes east Ramp to original; Ctrl+Shift+Z restores Ramp. A no-op must not consume history. |
| candidate reverse endpoint | type .44, choose Steps, hover/drag WEST side **inside upper tile** #12 (opposite side of same shared edge) | exact original both-Step project; undo once restores east Ramp, redo Step. Repeat upper Ramp then lower Step, both exact; no other pair edits. |
| master wrong-height contrast | separate disposable run: ordinary Floor/Ramp at .20 on centre | legitimate current #124 moves #10's exact height (should remain same node, with wall support), repaints incident pairs, Undo restores exact original. No product error claimed in ordinary Floor mode. Never touch a real user file. |
| candidate unsupported | separate map 2, at .03 Finish only/Ramp hover+click east (.71), south (stack), west absent neighbour, then absent anchor cell x=-1 | each save exact original document, including valid north sentinel; no ID/move/new geometry. Real valid north then changes only (100,104), repeat same finish no-op; Undo once removes the real edit, Redo restores it. Consider a third Undo/Redo echo or sentinel prior transaction as an independent check of no-op history if necessary. |
| persistence | fresh process opens a new fixture folder whose `project.json` is the **actual earlier candidate `ramp-project.json`** copied byte-for-byte; show map and Preview, resave; choose Finish only+Steps, at .44 click upper WEST | same exact Ramp after reopen/resave; Step only on 10–12 after edit; Undo/Redo single stroke. No fixture reconstruction substitutes for saved file. |

Primary matrix all 4 pairs mandatory. Recommended unsupported, wrong-height baseline, and saved-reopen at minimum one matched small variant (`1366x768@1.5`); repeat all four if affected by wrapping/picking. Require candidate wrong-height/no-op/Undo/Redo and both endpoints at every primary matrix setting. Additionally independent probes/tests should cover multi-edge stroke (one Undo), same finish idempotence, signed/level pair, reciprocal ambiguity in opposite direction, edge dedup/cell borders, read-only/unsupported floor, stroke cancellation (Esc/focus/tool toggles, map switch, right menu, pending numeric draft) and ordinary Floor/Fill regressions. Use fresh independent reviewer, compiled intended-failure controls for each materially changed test. Exact read-only behavior and non-edge shape support depend on owner decision/actual implementation; do not generalize beyond tested cases.

## Calibration and execution handoff

`tools/native-check.py` itself holds a *private headless Sway* compositor with true Wayland seat input and copies the input fixture under each output folder. No overlay on owner's desktop. Its `Check` API coordinates are physical pixels from top left. This scaffold's `calibrate.py` only captures untouched UI. Use current scripts rather than running copied old evidence harnesses. For each build/size/scale/map use a fresh output path. Example regular reviewer commands (not run here):

```sh
# EXACT base/trial editor paths from guarded builds, not cached/different binary
# One actual guarded independent native reviewer; no simultaneous Cargo jobs.
ROOT=/path/to/reviewed-worktree
BINARY="$ROOT/desktop/target/release/bdrpg-editor"
SC=/path/to/native-scaffold
OUT=/path/to/fresh/review-output
python3 "$ROOT/tools/native-check.py" "$BINARY" "$SC/fixture" "$OUT/cal-base-1366-1.5" \
  --steps "$SC/calibrate.py" --size 1366x768 --scale 1.5 \
  -- --map 1 --elevation 0.3 --view 0.5,0.5,56
```

Use `--view 0.5,0.5,56` (map-centre world unit .5,.5, 56 logical points/cell), but confirm actual `View::to_screen` from screenshot; look for centre of #10 or use two tile-center measurements (centre of #10 and #12 grid-cell differ by one cell, regardless of band coloring). Explicit CLI `--elevation 0.3` exact initial .03. Appropriately calibrated labelled toolbar controls `height`, `steps_ramps`, candidate-only `finish_only`, `neutral` (e.g. pointer move to nonauthoring status area). Keep world centre and cell size in physical pixels from actual capture; do not blindly multiply by scale if Sway rounds surface dimensions. Verify grid geometry and hover highlight (actual captured edge midline) for base/candidate after switching modes; if toolbar wrapping changes the map rectangle, recalibrate each mode separately before case. A click at `(0.88,.5)` is inside lower endpoint near east; `(1.12,.5)` inside upper near west; avoid exactly `x=1` and corners, epsilon robust. Short drag stays east side on centre e.g. `(.88,.38)->(.88,.62)`. `side()` saves hover first; inspect before/after evidence. Map 2 uses same `--view` and exact height but independent calibration. Reopen uses `--map 1 --elevation 4.4`.

Copy `native_steps.py` and `model_assert.py` into private `SC/<case>` with `native_steps.json` sibling. *Fill placeholders from actual screenshots*; no dummy coordinates in executed checks. Example config schema (values symbolic):

```json
{"scenario":"main","candidate":true,
 "initial_project_sha256":"<sha256 of actual original fixture or reopened snapshot>",
 "world":{"center":["<cx>","<cy>"],"cell_px":"<measured dx>"},
 "controls":{"height":["<x>","<y>"],"steps_ramps":["<x>","<y>"],"finish_only":["<x>","<y>"],"neutral":["<x>","<y>"]}}
```

Numbers, not strings, must be entered. Use `--steps <case>/native_steps.py` for each scenario; other flags same as calibration run. Scenarios `main`, `base_wrong_height`, `unsupported`, `reopen_ramp`. `model_assert.py` sorts only arrays for canonical order; exact expected complete document including explicit finishes, dimensions, side records, metadata, all maps/layout/allocations. `saved()` issues real `Ctrl+S`, waits until inode/mtime/size signature changes (normal Linux save always renames a staged file, see `src/storage/binding.rs::replace_locked`, even if no edit), checks entire normalized document and retains raw `*-project.json`, SHA results in actions.jsonl, native `*-saved.png` capture. If save did not happen, record failure; do not mistake unchanged bytes from an unsaved dirty project for no-op. Confirm screenshots/readout reflect intended controls, no unexpected dialog or refusal and actual fresh geometry. Native `result.json` `status=passed` only after all assertions. Disclose failed/interrupted calibration/input attempts, why rerun and exact script changes. Review captures and paths for private content before commit/publish. The status can show actual sandbox path after save: retain original privately, explicitly crop/redact only that strip when necessary and retain original hash/provenance; also capture clean pre-save images.

## Actual Preview route and physical evidence

`route.json` (SHA256 `0e52fdc11806fe57a1bbc34ce4d4344f80192aa741ecb69f09ed095f7d5e7546`) uses Start 10 and sequence `left` turn, walk 11, walk 10, `right`,`right` turns, walk 12, walk 10. Turns only change camera orientation; selected links are by destination ID, not GUI key events. `desktop/src/preview/route.rs` records each result across 9 samples and `pose.rs` samples the actual checked `walk_route`. A finished take contains 64 PNG/sidecar pairs and trace lines. Each sample's logical `actor` is already committed; camera interpolates actual checked support. Use **saved bytes**, copies under fixed project basename `project`, not manually regenerated finishes. Each unique semantic state should be traced: base initial both Step; base both Ramp contrast; candidate initial/step and mixed right Ramp, reopened verification of saved mixed/step. Hash normalized document of all four native pair outputs; if identical for each same expected state, one representative complete route take per exact binary+normalized state can cover identical model/geometry (report dedup justification). If hashes differ, do not pool them. Example direct capture command with exact release binary (not executed):

```sh
# $SNAP/project.json exact prior native saved bytes under a new disposable folder
# Offscreen scripted rendering uses editor --tour; this is NOT native pointer evidence.
"$BINARY" "$SNAP" --map 1 --elevation 0.3 --size 1366x768 --scale 1 \
  --color-elevations on --view 0.5,0.5,56 --tour "$SC/route.json" "$FRESH_TAKE"
python3 "$SC/route_assert.py" "$FRESH_TAKE" --record-tour-tool "$ROOT/tools/record-tour.py" --mode ramp \
  --compare-step "$STEP_TAKE" > "$FRESH_TAKE/route-assertion.json"
```

For both-Step use `--mode step` without compare; baseline both-Ramp `--mode ramp` compare to its initial Step. `route_assert.py` uses current record-tour `read_take` validates matching sidecars+PNG CRCs and expected 64 sampled frames, exact logical walk edges `10→11→10→12→10`, committed IDs, physical verdict `walk`, permission true, no cause, route reversed within 1e-6m, arrival camera consistent with actor centre+eye height. For right Step, sampled vertical lift at `x=1.75 m` (face x2m − body half-width .25m); for Ramp, no vertical samples and at least two simultaneous dx/dy samples; compare all directional links/verdicts identical to Step, right support trajectory actually changed. **This is a source-derived assertion expected to pass on this fixture, not measured yet.** Standing height at centre can change due to supporting slope under body's footprint, so do not require identical left eye coordinates after modifying right finish, even though left explicit finish and left logical link are unchanged. Distinguish stored floor levels from compiled standing anchor. Do not infer explicit finish directly from trace; saved finish-pair bytes are separate proof. If shape assertion fails, inspect actual `walk_route`/profile fixture and frames, do not quietly weaken it. Keep independent actual checks of all compiled `map.links()` keys/travel and `map.traversals()` outcomes for every link of both maps, model scene/side profile/ramp geometry using independent probes; route traces alone cover only four main directed edges, not all-link membership. Ensure unrelated right-branch door/wall heights match exact authored map dimensions, IDs/counts and unaffected boundary/link behavior. The native Preview can additionally be exercised visually: Start east, click real Play; tap Up to travel to upper east then Down to return, wait each step finish and capture visible marker/eye/readout; repeat after Reload on each finish, reset/pause/stop before next edit. This is useful extra paired live captures; scripted `--tour` traces provide reproducible exact route/foot-support measurements, not interactive Play proof.

Do not use `record-tour.py --compare` for different finishes: its identical-input check intentionally rejects changed map digest. Record each take separately then use explicit trace comparison above and preserve the distinct inputs. Current canonical `record-tour.py` also encodes `tour.mp4`; use direct binary as above and select actual frames/optional encoding with exact fps recorded. No made-up metrics, no interpolated evidence called continuous footage.

## Required review ordering and limitations

Full independent review per AGENTS/WORKFLOW and `docs/agents/z-stack.md`; typed checks, full matching hosted CI, intended failure controls, local release/verify-desktop and independent probes. Treat native scripted tour as actual compiled preview but not OS input. Run the normal `tools/native-check.py` standard paint/save/pan/zoom **last** on exact trial release build after task-specific checks, same host, fresh fixture. Only one guarded Cargo command; local reviewer Xhigh max as directed, no owner desktop, quota/host availability confirmed. No Bend-law replay/signature/model contract changes for this editor-only task absent owner direction. Record exact GitHub trial/head/base provenance and real results. Abort if policy/refusal, report actual failure/interruption; no bypass. This plan has not built, launched, loaded fixture in actual editor, verified physical acceptance, or run any tests. Only Python syntax checks performed; fixture correctness and assertions are source-derived proposals for independent reviewer verification.
