# Z-Stack evidence policy

This file opts BDRPG into Z-Stack's proof-first skills and into the Z-Stack hooks in our forked engineering skills; without it those hooks do nothing. [AGENTS.md](../../AGENTS.md) and the [development workflow](../development/WORKFLOW.md) take precedence. Skill sources and install details are in [WORKFLOW.md § Skills](../development/WORKFLOW.md#skills).

## When each skill runs

| Skill | Runs when | How it starts | Approval |
|---|---|---|---|
| `z-stack:ui-demo` | A significant layout or interaction choice is still open before a spec or ticket depends on it | From `to-spec`, `to-tickets` or `prototype`, or on request | None. Build the recommended option and post the demo and the pick on the issue; the owner's feedback becomes a change. Work doesn't wait, unless the ticket asks for the owner's pick. |
| `z-stack:evidence` | Any implemented change a person can see | Automatically, from `implement` or on request | None. The reviewer re-examines it. |
| `z-stack:pr-evidence` | A PR is written | From `pr` and `implement-spec` | Publishing to this repository's `z-stack-evidence` branch is covered by a request for PR evidence. Publishing anywhere else needs the owner. |
| `bdm-editor-audit` (project skill) | A focused complaint about the editor or spatial runtime, or a milestone readiness review | Focused runs on request or from a reported symptom. **Full audits only when the owner or lead asks.** | File the findings as `needs-triage` issues. |
| `z-stack:game-audit` | Not for BDRPG | Only on explicit request | |
| `z-stack:ambitious` | Not for BDRPG yet | Only on explicit request | |

A demo isn't needed for a settled requirement, minor maintenance or a nonvisual kernel change. When a visual question is already settled (Master, [UI.md](../UI.md), an ADR or an earlier pick), capture the implemented behavior instead of reopening it.

## Design references for demos

Every demo option keeps the layout and controls in [UI.md](../UI.md) and [Master §7](../MASTER-DEVELOPMENT-DIRECTIVE.md#7-editor-workflow), as amended in [design decisions](../DESIGN-DECISIONS.md), and uses [glossary](../../GLOSSARY.md) terms. Presentation is original, with no copied assets.

- **Viewports.** Check each option at 1280×720 (default) and 1366×768 with display scale 1.5 (smallest supported desktop, owner decision 2026-12-07). Test both at UI scales 1.0 and 1.5. Include a 375 px phone viewport for demo review. The native editor targets desktop only.
- **Scenarios.** Where options differ, show cardinal and angled construction, stacked floors and overlapping surfaces, an invalid placement with its diagnostic, undo and a dense map.
- **Decision.** Record the demo path or link, selected option and who chose it in the spec, ticket or ADR. Include the base revision and fixture when the ticket requires them.
- **Limits.** An HTML demo compares designs. It proves nothing about native input, rendering, 3D picking or performance. Check those in the desktop editor.

## Evidence by change kind

Each ticket names its evidence kind before implementation (the `to-tickets` hook). If yours doesn't, use the row that matches the change.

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

## CI shadow studies

- **[Workshop study](https://github.com/TrainerX493/BDRPG/issues/278).** Record the exact tested tree, verified baseline, affected dependencies, predicted run or skip and reason. Run all checks. Pair each prediction with actual outcomes and matched timings.
- **[Proposed rollout](https://github.com/TrainerX493/BDRPG/issues/279).** Keep Verify and protections intact. Run everything on master or uncertain inputs. Wait for blocker closure and a passing independent review confirming no relevant cases were missed. Only then consider skipping browser setup, smoke tests and their artifacts on pre-merge changes proven inert.

## Capturing

Record for every capture: the before and after commit SHAs and whether the tree was dirty, the fixture and seed, window size and UI scale, theme, camera or viewport pose, overlays shown, simulation step, and the renderer, GPU and driver.

- **Native editor (Bevy/egui):** under Wayland or X11, capture a [cardinal](../../README.md#run-the-rust-spatial-kernel) or [dense](../../examples/dense_project.rs) project named `fixture` from the repository root.

  ```sh
  for shot in a b; do
    desktop/target/release/bdrpg-editor fixture --capture "$shot.png" \
      --size 1366x768 --scale 1 --map 1 --elevation 0 \
      --view 11.5,6.5,28 --theme dark --grid on --generated-walls on || exit 1
  done
  cmp a.png b.png && cmp a.json b.json
  ```

  The editor prints every flag when given a bad one. `--theme` works only with `--capture` or `--tour`. Omit `--view` for the opening camera. Defaults: 1280×720 physical pixels, scale 1, dark theme, grid and generated walls on, elevation colors off. Also check scale 1.5 and `--theme light`. The window must be at least 800×450 logical points (physical pixels divided by scale), at most 8192 pixels per side and 16,777,216 pixels in all; a forced resize is an error. The sidecar's `elevation` keeps the `--elevation` units, and `display_elevation` uses the editor's scale. A still has no 3D view, simulation, clearance or collision overlay, and null sidecar values mean unavailable, not simulated.

  Capture needs a real window on a working display, such as [private headless Sway](#choosing-a-native-editor-check). Keep the socket folder short (`mktemp -d /tmp/cap.XXXXXX` for `XDG_RUNTIME_DIR` in Sway or `TMPDIR` in Chromium): Linux limits socket paths to 107 bytes, and longer ones crash Sway or abort Chromium at startup.

  Write to new names in an existing directory. The editor overwrites neither file, and a failed second write can leave a lone PNG: discard it. The JSON records the build commit, project, camera, display settings, GPU, driver and PNG hash; record the working directory, fixture provenance and executable hash yourself. Compare exact bytes on the same host, not across drivers. Build the before side in a detached worktree. For builds without `--capture`, document the capture method and record these settings yourself.
- **Browser Workshop:** build `target/Passage Workshop.html` on each side and capture it with headless Chromium at a fixed window size.
- **Motion:** use the [scripted run](#scripted-motion) for repeatable camera and traversal evidence. For other window interactions, use `gpu-screen-recorder` and extract frames with `ffmpeg`. Keep the input trace beside the recording.
- Static `--capture` and offscreen renders show appearance only. Pointer checks need compositor input to a real window, such as [private Sway](#choosing-a-native-editor-check) (#4). [Remote control](remote-control.md) sends Bevy messages, not OS input.

Keep bulky captures in `.evidence/` (ignored by git) until reviewed. Durable evidence that a review or claim relies on goes in `docs/reviews/evidence/<date>-<topic>/`. Use synthetic fixtures only.

### Choosing a native editor check

Keep the [required checks](../development/WORKFLOW.md#full-verification-suite). Use disposable windows and synthetic files, and keep the owner's windows, focus and input untouched.

**For native input checks**, record the exact revision or required merge trial, fixture, window size, UI scale, input trace, assertions and captures. Report the `status` and `reason` from `result.json` for `native-check.py`.

- **Private headless Sway (default):** run the native checks your task needs in a disposable editor window on a private headless Sway display, with a fresh fixture, a fixed window size and UI scale, and the display's virtual pointer and keyboard. This is the real-input check: Sway delivers the virtual pointer and keyboard to the editor as it does a mouse and keyboard. Use [`tools/native-check.py`](../../tools/native-check.py) rather than copying a harness from an old evidence folder:

  ```sh
  tools/native-check.py desktop/target/release/bdrpg-editor PROJECT_DIR NEW_DIR
  ```

  It paints, saves, pans and zooms on a copy of the project, then walks and turns in Preview and fails if the picture goes blank on the way (#408). Use a project whose start is playable, such as the demo project; check a map with custom surfaces or a blocked start with `--steps`. To check something else, put `def run(check):` in a file and pass it with `--steps FILE`. `--scale 1.5` sets the display scale; leave the editor's own `--scale` out, because it overrides that. The script picks Sway's renderer: `gles2` with a GPU, because the editor can't open on `pixman` there, and `pixman` without one.
- **Omarchy workspace 6 (the owner's desktop):** only when the owner asks. It shows what Sway can't: Hyprland workspace behavior, the owner's monitor and GPU, and pinch gestures from a real touchpad (in-memory tests cover the editor's pinch handling). These never block a ticket. Flag each one to the owner at the top of your report and in the PR, for example "Needs you: try pinch zoom on your touchpad", then carry on.
- **In-memory egui:** check state, gestures and draw commands quickly. This gives no native screenshots, OS input or hardware coverage.

## Scripted motion

[Create the sample and first take](../../README.md#record-a-first-person-walk). Use the same folder name for both sides: the folder label is visible in the workspace. To check repeatability, run again with a new output path:

```sh
python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-b --compare .evidence/take-a
cmp .evidence/take-a/trace.jsonl .evidence/take-b/trace.jsonl
```

The helper launches `desktop/target/release/bdrpg-editor PROJECT --size 1366x768 --scale 1 --color-elevations on --tour SCRIPT NEW_DIR`. The editor renders the actual dock and Map View with inputs frozen. It writes numbered PNG/JSON pairs, then publishes `trace.jsonl` only if every pair succeeded. The helper adds `command.txt` and encodes the PNGs as `tour.mp4` at 12 fps. Don't reuse a partial take. Inspect paths and fixture details before sharing anything.

- **Input.** A regular JSON file of at most 4096 bytes. Use an unsigned integer `seed` and 1–32 `steps`. The seed labels the deterministic scenario. Nothing samples randomness. A number requests that destination Tile Space ID. `{"deny":219}` rejects one otherwise legal traversal. `"right"` and `"left"` turn the camera 90° without moving the actor. Use a cardinal map with a clear start and no custom surfaces.
- **Trace.** Frame 0 is the start, facing north. Each command produces nine more frames. Each JSON line records the input, step and sample, chosen edge or null, physical verdict, obstruction, runtime permission and outcome. The logical actor is at the committed endpoint; the eye eases along the route. Positions use metres, yaw uses radians, and obstruction `level` values keep the original elevation scale. A portal cuts to the destination. A missing or ambiguous link is not a collision. The capture uses compiled geometry, shows door frames even when access is denied and fades into the background at 24 cells.
- **Frame checks.** The helper checks each PNG against `png_crc32` in its own sidecar, including takes recorded directly with `--tour`. This catches accidental swaps and damage, not deliberate tampering. Re-record older takes without checksums.
- **Comparison.** With `--compare FIRST_DIR`, match the fixture, script, seed and capture settings, including the active elevation. Pixels may differ between builds. The output includes `metrics.json`; chart it with `python3 ~/Projects/z-stack/plugins/z-stack/skills/pr-evidence/scripts/chart.py .evidence/take-b/metrics.json --out .evidence/motion-chart`. The peak distance between consecutive eye samples measures the largest visual step, not render speed. Comparing two runs of one build checks repeatability, not improvement over an older build. To compare revisions, record one take per build and keep both traces.

## Publishing PR evidence

- Publish only to `TrainerX493/BDRPG`'s `z-stack-evidence` branch, after looking at every file to be published (images, HTML, JSON and Markdown). Never publish to a skills repository.
- Never delete the `z-stack-evidence` branch: every PR image is pinned to a commit on it.
- Pin the section: pass the `Evidence commit` that `publish.py` prints to `section.py --evidence-ref`. Review reports cite that pinned commit, so they keep pointing at exactly what was inspected after later publishes. Never rewrite or force-push the evidence branch; if a push is rejected, fetch and rerun.
- The repository is public, so anyone can read the evidence branch, PR bodies and comments. The raw links load without signing in; the API also fetches the exact bytes:

  ```sh
  gh api -H "Accept: application/vnd.github.raw" \
    "repos/TrainerX493/BDRPG/contents/<key>/<path>?ref=<evidence commit>" > file
  ```
- A reviewable PR opens with real evidence, or states what couldn't be captured and why. It never carries a placeholder promising evidence later. Required acceptance checks stay open while evidence is missing, except owner-only checks moved to a flagged `ready-for-human` issue.

Without the Z-Stack plugin, the same scripts run from the fork clone: `~/Projects/z-stack/plugins/z-stack/skills/{evidence,pr-evidence}/scripts/`.

## Review and integration

[WORKFLOW § Independent review](../development/WORKFLOW.md#independent-review) governs review. Evidence supports it, and `code-review` never stands in for it. Evidence must match the final reviewed head: when a correction changes what a capture shows, recapture it. Nothing in these skills merges a PR or closes an issue on its own.
