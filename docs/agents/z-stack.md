# Z-Stack evidence policy

This file opts BDRPG into Z-Stack's proof-first skills and into the Z-Stack hooks in our forked engineering skills. Without it those hooks do nothing. The [Master Development Directive](../MASTER-DEVELOPMENT-DIRECTIVE.md), [AGENTS.md](../../AGENTS.md), the [development workflow](../development/WORKFLOW.md) and the [independent reviewer prompt](../INDEPENDENT-REVIEWER-PROMPT.md) take precedence. Evidence supports the mandatory independent review. It never replaces it.

Skill sources and install details are in [WORKFLOW.md § Skills](../development/WORKFLOW.md#skills).

## When each skill runs

| Skill | Runs when | How it starts | Approval |
|---|---|---|---|
| `z-stack:ui-demo` | A significant layout or interaction choice is still open before a spec or ticket depends on it | From `to-spec`, `to-tickets` or `prototype`, or on request | **The owner picks** the option. Work that depends on the choice waits; unrelated tickets continue. |
| `z-stack:evidence` | Any implemented change a person can see | Automatically, from `implement` or on request | None. The reviewer re-examines it. |
| `z-stack:pr-evidence` | A PR is written | From `pr` and `implement-spec` | Publishing to this repository's `z-stack-evidence` branch is covered by a request for PR evidence. Publishing anywhere else needs the owner. |
| `bdm-editor-audit` (project skill) | A focused complaint about the editor or spatial runtime, or a milestone readiness review | Focused runs on request or from a reported symptom. **Full audits only when the owner or lead asks.** | The lead decides which findings become issues. |
| `z-stack:game-audit` | Not for BDRPG | Only on explicit request | |
| `z-stack:ambitious`, `z-stack:game-cinematic`, `z-stack:tpose-turnaround` | Not for BDRPG yet | Only on explicit request | |
| `z-stack:bird` | Not for BDRPG | Only on explicit request. No external provider (ElevenLabs, fal.ai) is configured, and none is set up without the owner. | Owner, for any provider account or key |

A demo isn't needed for a settled requirement, minor maintenance or a nonvisual kernel change. When a visual question is already settled (Master, [UI.md](../UI.md), an ADR or an earlier pick), capture the implemented behavior instead of reopening it.

## Design references for demos

Every demo option keeps these fixed, from [UI.md](../UI.md), [Master §7](../MASTER-DEVELOPMENT-DIRECTIVE.md#7-editor-workflow) as amended in [design decisions](../DESIGN-DECISIONS.md), and the [glossary](../../GLOSSARY.md):

- A workspace arranged like Legend of Grimrock 2's editor (owner, 2026-12-11), as #42 adapts it: a left column with the Project panel (switching between **Map List** and **Outliner**) over a brush or asset list, a central cardinal-grid canvas with the aligned angled-architecture overlay and a tool-options bar, and a right column with the preview (P3) over the inspector and diagnostics. Painting and shortcuts follow Porymap. Presentation is original, with no copied assets.
- Left-drag paints, a click places one door, right-click opens only the Quick Tool Palette except while placing a copy, when it turns the copy (#46; sampling waits for P5), middle-drag pans, zoom centers on the cursor. Shortcuts are configurable and nothing essential needs a numpad. Map tabs, lightweight inactive documents, aligned read-only comparison overlays and Front/Side/Top view cycling.
- Window sizes: the editor's default window (1280×720), and 1366×768 at scale 1.5 as the smallest supported desktop (owner, 2026-12-07). Check both at UI scale 1.0 and 1.5.
- Scenarios where options differ: cardinal and angled construction, stacked floors and overlapping surfaces, an invalid placement with its diagnostic, undo, and a dense map.

The demo page's own 375-wide check is so the owner can review it on a phone. The native editor targets desktop only. An HTML demo is a design prototype: it proves nothing about native rendering, 3D picking, input or frame time. Record the pick, with the demo path or link, in the spec, ticket or ADR it settles.

## Evidence by change kind

Each ticket names its evidence kind before implementation (the `to-tickets` hook).

| Change | Evidence |
|---|---|
| Visible editor or Browser Workshop change | Paired before and after captures of the real app (below), plus an interaction check for anything clickable |
| Movement, camera transitions, animation | A recording or frame sequence, plus the input or route trace that produced it |
| Traversal, navigation, collision | Executed tests, and route, link-verdict or obstruction traces on fixed fixtures |
| Persistence, identity, migration | Round trips of fixed fixtures, migration and rejection tests, undo and ID-retirement checks |
| Performance | Repeated measurements on both sides on the same machine and build profile, raw samples, the command, median and range (p95 when meaningful). See `examples/history_cost.rs` for a harness. |
| Proof claims | The actual Bend checker version and verdict, and the Rust correspondence test ([FORMAL-VERIFICATION.md](../FORMAL-VERIFICATION.md)) |
| Refactor | Behavioral equivalence: the same tests and probe outputs on both sides (for example the [AR1 probes](../reviews/evidence/2026-12-06-AR1-probes/)) |

Test counts supplement named assertions; they never replace them. When a feature didn't exist before, capture the real pre-feature app, or mark the before side unavailable. Never draw or describe a before that wasn't captured.

## Capturing

Record for every capture: the before and after commit SHAs and whether the tree was dirty, the fixture and seed, window size and UI scale, theme, camera or viewport pose, overlays shown, simulation step, and the renderer, GPU and driver.

- **Native editor (Bevy/egui):** use the built editor's capture mode. From the repository root, with a synthetic project in `fixture`:

  ```sh
  for shot in a b; do
    desktop/target/release/bdrpg-editor fixture --capture "$shot.png" \
      --size 1366x768 --scale 1 --map 1 --elevation 0 \
      --view 11.5,6.5,28 --theme dark --grid on --generated-walls on || exit 1
  done
  cmp a.png b.png && cmp a.json b.json
  ```

  Omit `--view` for the opening camera. Defaults: 1280×720 physical pixels, scale 1, dark theme, grid and generated walls on, elevation colors off. Floors in the adjacent bands appear faintly. Use `--color-elevations on` to show all heights. The sidecar records the switch under `overlays.color_elevations`. Use `--select X0,Z0,X1,Z1` for a rectangle and `--paste X,Z,TURNS,MIRROR` to preview its copy after clockwise turns and an optional mirror (1). The sidecar records both under `selection` and `paste`. Also check scale 1.5 and `--theme light`. Capture needs a real window on a working display (including headless Sway), but no compositor-specific screenshot tool. When you start your own headless display or browser, keep the socket folder short (`mktemp -d /tmp/cap.XXXXXX` for `XDG_RUNTIME_DIR` in Sway or `TMPDIR` in Chromium) because Linux limits socket paths to 107 bytes and longer paths make Sway crash or Chromium abort at startup. Allow at least 800×450 logical points (physical pixels divided by scale), at most 8192 pixels per side and 16,777,216 pixels total. A forced resize is an error. The static workspace uses embedded fonts, default shortcuts, no user input and synchronous pipelines. After 12 frames Bevy captures the window and the app exits. The sidecar records Links under `overlays.navigation` (off at startup) and diagnostic markers under `overlays.diagnostic_markers` (on). The `elevation` sidecar value uses the original `--elevation` units; `display_elevation` uses the editor’s scale. A still has no 3D view, simulation, seed, clearance or collision overlay. Null values mean unavailable, not a simulated result.

  Use new names in a stable, existing directory. Neither file is overwritten. A failure publishing the second file can leave a PNG: discard the incomplete pair. The JSON records the build commit and dirty state (unknown without Git), project argument, displayed folder and map labels, a fingerprint of the loaded visible data, resolved camera, display settings, GPU, driver and PNG hash. Record the working directory, fixture provenance and executable hash separately. Compare exact bytes on the same host, not across drivers. Build the before side in a detached worktree. For builds without `--capture`, document the capture method and record these settings separately.
- **Browser Workshop:** build `target/Passage Workshop.html` on each side and capture it with headless Chromium at a fixed window size.
- **Motion:** use the [scripted run](#scripted-motion) for repeatable camera and traversal evidence. For other window interactions, use `gpu-screen-recorder` and extract frames with `ffmpeg`. Keep the input trace beside the recording.
- Static `--capture` and offscreen renders show appearance only. Pointer checks need OS input to a real window (#4). Optional [BRP](remote-control.md) sends Bevy messages, not OS input.

Keep bulky captures in `.evidence/` (ignored by git) until reviewed. Durable evidence that a review or claim relies on goes in `docs/reviews/evidence/<date>-<topic>/`. Use synthetic fixtures only.

### Choosing a native editor check

Keep the [required checks](../development/WORKFLOW.md#full-verification-suite). Use disposable test windows and synthetic files. Leave the owner’s windows, focus and input untouched unless explicitly authorized.

- **Private headless Sway (default):** Use private Sway for authorized BDRPG native evidence when supported. Replay only the scoped ordinary pointer actions in a disposable stock editor window; this default does not authorize unrelated or held behavior. Use a fresh fixture, fixed window size and UI scale, and the private display’s virtual pointer. Leave the owner’s desktop and pointer untouched. [Matched input and frames](../reviews/evidence/2026-12-16-i133-vertical-look/README.md) show Wayland event delivery on Linux and the editor’s rendered response. This counts as controlled native interaction on that display.
- **Omarchy workspace 6:** Use when the owner is testing or requests it, or when an authorized check needs what Sway can't establish: actual Hyprland workspace behavior, monitor and desktop GPU settings, or physical touchpad input.
- **In-memory egui:** Check state, gestures and draw commands quickly. This gives no native screenshots, OS input or hardware coverage.

## Scripted motion

[Create the sample and first take](../../README.md#record-a-first-person-walk). Use the same folder name for both sides: the folder label is visible in the workspace. To check repeatability, run again with a new output path:

```sh
python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-b --compare .evidence/take-a
cmp .evidence/take-a/trace.jsonl .evidence/take-b/trace.jsonl
```

The helper launches `desktop/target/release/bdrpg-editor PROJECT --size 1366x768 --scale 1 --color-elevations on --tour SCRIPT NEW_DIR`. The editor renders the actual dock and Map View with inputs frozen. It writes numbered PNG/JSON pairs, then publishes `trace.jsonl` only if every pair succeeded. The helper adds `command.txt` and encodes the PNGs as `tour.mp4` at 12 fps. Don't reuse a partial take. Inspect paths and fixture details before sharing anything.

- **Input.** A regular JSON file of at most 4096 bytes. Use an unsigned integer `seed` and 1–32 `steps`. The seed labels the deterministic scenario. Nothing samples randomness. A number requests that destination Tile Space ID. `{"deny":219}` rejects one otherwise legal traversal. `"right"` and `"left"` turn the camera 90° without moving the actor. Use a cardinal map with a clear start and no custom surfaces.
- **Trace.** Frame 0 is the start, facing north. Each command produces nine more frames. Each JSON line records the input, step and sample, chosen edge or null, physical verdict, obstruction, runtime permission and outcome. The logical actor is at the committed endpoint; the eye eases along the route. Positions use metres, yaw uses radians, and obstruction `level` values keep the original elevation scale. A portal cuts to the destination. A missing or ambiguous link is not a collision. The same sample, script fingerprint and viewport appear in the frame's sidecar. The capture uses compiled geometry, shows door frames even when access is denied and fades into the background at 24 cells.
- **Frame checks.** The helper checks each PNG against `png_crc32` in its own sidecar, including takes recorded directly with `--tour`. This catches accidental swaps and damage, not deliberate tampering. Re-record older takes without checksums.
- **Comparison.** With `--compare FIRST_DIR`, match the fixture, script, seed and capture settings, including the active elevation. Pixels may differ between builds. The output includes `metrics.json`. Run `python3 PATH_TO_PR_EVIDENCE/scripts/chart.py .evidence/take-b/metrics.json --out .evidence/motion-chart` using the installed Z-Stack skill. The peak distance between consecutive eye samples measures the largest visual step, not render speed. Comparing two runs of one build checks repeatability, not improvement over an older build. To compare revisions, record one take per build and retain both traces.

## Publishing PR evidence

- Publish only to `TrainerX493/BDRPG`'s `z-stack-evidence` branch, after looking at every file to be published (images, HTML, JSON and Markdown). Never publish to a skills repository.
- Pin the section: pass the `Evidence commit` that `publish.py` prints to `section.py --evidence-ref`. Review reports cite that pinned commit, so they keep pointing at exactly what was inspected after later publishes. Never rewrite or force-push the evidence branch; if a push is rejected, fetch and rerun.
- While the repository is private, images load only for signed-in collaborators. Check after each edit that the images render on the PR. When they don't, the section's "Browse pinned evidence files" link is the fallback.
- Agents and scripts can't load these links: `github.com/.../raw/...` answers 404 without a browser session, even with an API token. Fetch the exact bytes through the API instead:

  ```sh
  gh api -H "Accept: application/vnd.github.raw" \
    "repos/TrainerX493/BDRPG/contents/<key>/<path>?ref=<evidence commit>" > file
  ```
- A reviewable PR opens with real evidence, or states what couldn't be captured and why. It never carries a placeholder promising evidence later. Required acceptance checks stay open while evidence is missing.
- When the repository becomes public, everything on the evidence branch becomes public too. Check it before the visibility changes.

Without the Z-Stack plugin, the same scripts run from the fork clone: `~/Projects/z-stack/plugins/z-stack/skills/{evidence,pr-evidence}/scripts/`.

## Review and integration

- A fresh independent reviewer examines each coherent task before integration, runs the checks, looks at the captures and tries other states. Critical and High findings block. Medium findings are fixed or deferred with a written reason. Corrections get a fresh reinspection. Each ticket has one PR; reports go in its thread and a short summary in `docs/reviews/` ([workflow](../development/WORKFLOW.md#independent-review)).
- Evidence must match the final reviewed head. When a correction changes it, recapture what it affects.
- `code-review` complements that review. It never stands in for it.
- The lead owns shared contracts, ADRs, persistence, issue closure and integration. Nothing here merges a PR or closes an issue automatically.
