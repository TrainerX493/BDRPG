# Z1 resolution · Z-Stack and engineering-skill integration

Review: [Z1-zstack-integration.md](Z1-zstack-integration.md), verdict PASS WITH FOLLOW-UPS at `7cad0d5` (no Critical or High). Every finding is corrected below; none is deferred. Corrections are in BDRPG (this branch), the Z-Stack fork at `111cf06` (`0.6.6-fork.2`) and the skills fork at `45a90e7`. Reinspection: [Z1b-reinspection.md](Z1b-reinspection.md) (PASS WITH FOLLOW-UPS, every Z1 finding resolved; its new findings are resolved [below](#z1b-findings)).

| ID | Severity | Resolution | Evidence |
|---|---|---|---|
| M1 | Medium | `tools/capture-native.sh` starts the command with `setsid`, checks that it leads its own session, accepts a window from any process in that session, and ends the whole session (TERM, then KILL after 2 s). The header says to pass the built binary rather than `cargo run`. | Direct binary, twice: exit 0, both PNGs `cd08a585…`. Through `sh -c "$BIN; true"`: exit 0, same PNG, `pgrep -x bdrpg-desktop-p` finds nothing afterwards. Wrong title through the same wrapper: exit 1 with "no window titled 'nope' from the launched command within 30 s", nothing left running. |
| M2 | Medium | The vocabulary gains Nominal Heading / Geometric Direction / Displacement Vector, Guided Corner, Doorway / Door, Floor Group, Authored Override, Spatial Diagnostic, Generated / Authored Link, Map Connection / Physical Alignment, Map Instance, Detail Placement, Cartography / Cartographic Discovery and Camera Heading, each with its Master section or phase. Every other glossary term is named in the item that audits it. New `scripts/coverage.py` lists glossary terms missing from the vocabulary; a full run must start with it passing (SKILL.md §1). | `coverage.py GLOSSARY.md`: "127 of 127 glossary terms covered", exit 0. Against the vocabulary at `7cad0d5` it reports 42 missing and exits 1 (Z1b measured this; an earlier "24" here counted after the first additions). An input with no terms exits 1. |
| L1 | Low | The script refuses to start outside Hyprland and re-checks the window after the settle wait before calling `grim`. | `env -u HYPRLAND_INSTANCE_SIGNATURE …`: "error: not in a Hyprland session", exit 1. A command that exits at once (`false`): "the command exited before opening a window", exit 1. |
| L2 | Low | The sidecar now records the command as an argv array, the resolved binary and its sha256, the working directory, `git rev-parse HEAD` and the dirty flag, the window's own monitor scale, the Hyprland version, and the Vulkan device and driver. Fixture, seed, theme, camera and overlays stay in the evidence note until #21; [z-stack.md](../agents/z-stack.md) says so. The script also verifies that the window actually floated. | Sidecar from the direct run: `"commit": "7cad0d5…", "dirty": true, "binarySHA256": "d0d6d7ab…", "monitorScale": 1, "hyprland": "0.57.2", "gpu": "Intel(R) Iris(R) Xe Graphics (TGL GT2)", "driver": "Mesa 26.3.1-arch1.3"`. |
| L3 | Low | Z-Stack `FORK.md` now says its changes apply in every repository and lists them; only the sections that read `docs/agents/z-stack.md` depend on it. The WORKFLOW sentence is limited to the engineering-skill hooks, with a separate sentence on the Z-Stack fork. | `~/Projects/z-stack/FORK.md` at `111cf06`; [WORKFLOW.md](../development/WORKFLOW.md#sources). |
| L4 | Low | `FORK.md` qualifies the claim: the Claude Code plugin configures no provider; the Antigravity manifest still declares ElevenLabs as upstream does, and Claude Code and Codex don't read it. The manifest is left as upstream to keep the fork's diff small. | `~/Projects/z-stack/FORK.md`; `claude mcp list` still shows no ElevenLabs server. |
| L5 | Low | The `bdm-editor-audit` description now says "Use instead of z-stack:game-audit in BDRPG." | The session's skill listing shows the new description. |
| L6 | Low | `tally.py` uses one `## Totals` pattern (trailing whitespace allowed) for both counting and `--write`, and any non-row line, blank included, ends a table. | A plan with `## Totals ` (trailing space) and an unrelated table after a blank line: two `--write` runs give the same sha256, one Totals heading, 3 rows counted, no column error. An N/A row with NOW is still rejected. |
| L7 | Low | The script checks `hyprctl version -j` ≥ 0.57 and that `grim -h` offers `-T`. | Running on Hyprland 0.57.2 passes both checks (all runs above). |
| S1 | Suggestion | `implement-spec` step 8 now calls only `pr`, whose Evidence section comes from `z-stack:pr-evidence`, so evidence publishes once. | skills fork `45a90e7`; all 27 skills reinstalled from it, `diff -r` clean, lock file records `45a90e7` for all 27. |
| S2 | Suggestion | The fork's evidence skill names `grim -T <stableId>` as the Hyprland route and says why `grim -g` isn't enough. | `plugins/z-stack/skills/evidence/SKILL.md` at `111cf06`. |
| S3 | Suggestion | The raw run logs, warm-up runs included, are published as `history-raw.md` beside `metrics.json`. | Runs 2–6 of each log equal the `before` and `after` samples for all three metrics (checked by script). |
| S4 | Owner's call | Not changed. The public forks' commits carry the owner's commit email rather than the GitHub noreply address. Rewriting published history needs the owner's decision. | Recorded in the final report. |

Also corrected: `evidence.py` counted changed pixels with Pillow's deprecated `getdata()`. It now uses `histogram()[255]`. A synthetic 200×100 pair with a 20×10 block changed reports 1.00% (200 of 20,000) with deprecation warnings raised as errors; the probe pair still reports 0.00%.

Unchanged by the corrections: no Rust, Cargo, fixture or workshop file; `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` passed 56 of 56 at `37d22d1` and the reviewer reproduced it at `7cad0d5`.

## Z1b findings

Z1b verified every Z1 resolution and raised three Low findings and three suggestions. All are corrected; none is deferred.

| ID | Severity | Resolution | Evidence |
|---|---|---|---|
| N1 | Low | The header says the command must stay in its session and names the launchers that don't. The error now reads "exited, or left its session", and the script warns with the PID when a window with the title belongs to another session. | `-- setsid -f <bin>`: "error: the command exited, or left its session, before opening a window titled 'bdrpg-desktop-probe'", exit 1. The orphan is the documented limit; the test killed it. |
| N2 | Low | `binary` and `binarySHA256` come from `/proc/<window pid>/exe` while the app runs, so a wrapper can't hide the real executable. `commit`, `commitOf` and `dirty` come from the git checkout that contains that executable, not the working directory. The GPU field is renamed `firstVulkanDevice` and the header says to confirm it on multi-GPU machines. | Through `sh -c "<bin>; true"`: `binary` is the probe, `binarySHA256` equals `sha256sum` of the built binary, `commitOf` is the BDRPG checkout. The direct capture still gives PNG `cd08a585…`. |
| N3 | Low | `coverage.py` counts a term only when an audit item names it in its head (the text before " — "). Navigation Graph, Prefab Instance, the three movement kinds, Spatial Object, Spatial Behavior, the variant kinds, Spatial Runtime, Traversal State and Browser Workshop moved into item heads. The docstring describes the real rule, and the 24/42 figure above is corrected. | `coverage.py GLOSSARY.md`: "127 of 127 glossary terms named in an audit item". With "Navigation Graph / " removed from its item head: "missing: Navigation Graph", exit 1. |
| N4 | Suggestion | The version check falls back to `tag`, and reports JSON or version problems in one line. A missing command is reported before launch. | Fake `hyprctl` returning `{"tag":"v0.57.2"}` passes; `{"branch":"x"}` gives "cannot read the Hyprland version"; non-JSON gives "did not return JSON"; `0.56.1` is refused. `-- /no/such/bin`: "error: command not found: /no/such/bin". |
| N5 | Suggestion | The fork README and MANAGER-HANDOFF §3 now say the provider is removed for Claude Code and the unused Antigravity manifest keeps it. | Z-Stack fork `d9e2c69` (README only; the plugin content is still `111cf06`); [MANAGER-HANDOFF §3](../development/MANAGER-HANDOFF.md#3-engineering-skills-and-configuration). |
| N6 | Suggestion | The Cartography item cites "Master §5, §13; GLOSSARY". | [vocabulary.md](../../.claude/skills/bdm-editor-audit/references/vocabulary.md). |

Reinspection: [Z1c-reinspection.md](Z1c-reinspection.md) (PASS WITH FOLLOW-UPS: N2–N6 resolved, N1 in part; its new findings are resolved [below](#z1c-findings)).

## Z1c findings

| ID | Severity | Resolution | Evidence |
|---|---|---|---|
| C1 (completes N1) | Low | Before launch the script records the windows that already carry the title. After a failure it polls for 5 s for a *new* window with the title outside the launched session and names its PID with a `kill` hint. | `-- setsid -f <bin>` with nothing running: "warning: pid 605613 opened a window titled 'bdrpg-desktop-probe' outside the launched session; it is still running (kill 605613)", exit 1. Repeated with 605613 still running: it named only the new 605774. Both orphans were then killed. |
| C2 | Low | The sidecar hashes `/proc/<pid>/exe` itself, takes the path from `readlink` without the " (deleted)" suffix, records `binaryReplacedSinceLaunch`, and sets `commit`, `commitOf` and `dirty` to null when the checkout is unknown instead of using the working directory. | Binary in a temporary worktree at `4ec1c29`, deleted 5 s into an 8 s wait, run from this checkout: exit 0, PNG `cd08a585…`, hash equal to the original file, `binaryReplacedSinceLaunch: true`, `commit 4ec1c29`, `commitOf` the temporary worktree. Through `sh -c`: hash equals the built binary, `false`, this checkout. |
| C3 | Suggestion | [z-stack.md](../agents/z-stack.md) § Capturing describes the executable and checkout fields, `firstVulkanDevice`, and the stay-in-session rule. | The doc. |
| C4 | Suggestion | Both fork READMEs say ElevenLabs isn't bundled in this fork and how to connect it; the plugin README's `.mcp.json` row now says it was removed. Version `0.6.6-fork.3`. | Z-Stack fork `d6780f8`; installed plugin `0.6.6-fork.3` identical to the fork's `plugins/z-stack`. |
| C5 | Suggestion | `coverage.py` matches a term as a whole phrase outside any longer glossary term containing it. A new "Umbrella terms: Geometry / Traversal / Asset" item names the umbrella terms, and "Transactions" became "Transaction" to match the glossary. SKILL.md uses the script's wording. | `coverage.py GLOSSARY.md`: 127 of 127, exit 0. With Geometry removed from the umbrella item: "missing: Geometry" (Render and Collision Geometry no longer hide it). With Navigation Graph removed: "missing: Navigation Graph". |

Reinspection: [Z1d-reinspection.md](Z1d-reinspection.md) (PASS WITH FOLLOW-UPS: C1–C5 resolved; its new findings are resolved [below](#z1d-findings)).

## Z1d findings

| ID | Severity | Resolution | Evidence |
|---|---|---|---|
| D1 | Low | [z-stack.md](../agents/z-stack.md) and the script header now say the script names escaped processes only when a capture fails because the command left its session, and that other escaped processes are not detected. Detecting every escapee would need cgroups; not added. | The two texts. Z1d's run 2m is the example of the documented limit. |
| D2 | Suggestion | The doc lists `cwd` and `commitOf`, and says that when `binaryReplacedSinceLaunch` is true the hash identifies the running image but `commit` and `dirty` may not, so recapture. | The doc. |
| D3 | Suggestion | The sidecar hashes the executable with `hashlib.file_digest` (streamed). | Hashing the 1.8 GB debug probe this way peaked at 14 MiB RSS (Z1d measured 1775 MiB before). A capture after the change: exit 0, PNG `cd08a585…`, `binarySHA256` equal to `sha256sum` of the binary, nothing left running. |
| D4 | Suggestion | The umbrella terms moved to their own "Umbrella terms (no rows)" section at the end of the vocabulary, which names the items that grade each one. | `coverage.py GLOSSARY.md`: 127 of 127. |

Reinspection: [Z1e-reinspection.md](Z1e-reinspection.md) (PASS WITH FOLLOW-UPS: D1–D4 resolved; one Low and two suggestions, all wording).

## Z1e findings

Each is a wording change and is closed without a further review round, as S7b's Low-only follow-ups were in `61dec6c`. No behavior changed; `bash -n` passes and `coverage.py` still reports 127 of 127.

| ID | Severity | Resolution |
|---|---|---|
| E1 | Low | [z-stack.md](../agents/z-stack.md) and the script header say the script names an escaped process only if its window appears within about 5 s of the failure; slower or windowless escapees are not detected. The poll is not lengthened, so clean failures stay quick. Z1e's run 3e is the reproduction. |
| E2 | Suggestion | The script's requirements line names Python 3.11+ for `hashlib.file_digest`. |
| E3 | Suggestion | The vocabulary intro and SKILL.md §3 mention the no-row Umbrella terms section. Checking the items it names stays manual; a rename shows up in review. |

## Outcome

Five independent passes (Z1, Z1b, Z1c, Z1d, Z1e). Z1 found two Medium findings; no later pass found anything above Low. Every finding is corrected. Z1's S4 (commit email on the public forks) was accepted by the owner on 2026-12-06: the address stays. The owner also confirmed that PR #23's images render for a signed-in viewer. No Critical or High finding was raised at any stage.
