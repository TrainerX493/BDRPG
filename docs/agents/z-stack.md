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
- Left-drag paints, a click places one door, right-click opens only the Quick Tool Palette (sampling waits for P5), middle-drag pans, zoom centers on the cursor. Shortcuts are configurable and nothing essential needs a numpad. Map tabs, lightweight inactive documents, aligned read-only comparison overlays and Front/Side/Top view cycling.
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

- **Native app (Bevy/egui):** `tools/capture-native.sh <out.png> <window-title> <wait-seconds> -- <command>` launches the app in its own session, floats its window at the app's own default size, captures only the window's pixels with `grim -T`, ends everything it started and prints the conditions as JSON: the command and `cwd`, the executable that owns the window with its hash, `commit`, `commitOf` and `dirty` for the checkout holding that executable (null when unknown), window size, the window's monitor scale, Hyprland version, and `firstVulkanDevice` with its driver (on a multi-GPU machine, confirm it is the GPU the app used). When `binaryReplacedSinceLaunch` is true, the hash still identifies the running image but `commit` and `dirty` may describe newer code: recapture. Set `CAPTURE_SIZE=WIDTHxHEIGHT` when Hyprland floats the window at another size, as it floats the editor at the monitor's size. Pass the built binary rather than `cargo run`, and keep the command in the session it starts. When a capture fails because the command left its session, the script names any process outside it that opened a window with the title within about 5 s of the failure; slower or windowless escaped processes are not detected. Fixture, seed, theme, camera and overlays go in the evidence note until #21 lands. Build the before side in a detached worktree. Until the editor has its own capture command, the app must start in the state to capture.
- **Browser Workshop:** build `target/Passage Workshop.html` on each side and capture it with headless Chromium at a fixed window size.
- **Motion:** `gpu-screen-recorder` for the window, and `ffmpeg` to extract frames. Keep the input trace beside it.
- A headless or offscreen render shows the frame. Pointer handling needs a real window and real input (#4).

Keep bulky captures in `.evidence/` (ignored by git) until reviewed. Durable evidence that a review or claim relies on goes in `docs/reviews/evidence/<date>-<topic>/`. Use synthetic fixtures only.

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
