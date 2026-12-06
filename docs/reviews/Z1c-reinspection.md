# Z1c · Reinspection of the Z1b corrections

- **Scope:** the corrections for Z1b's findings N1–N6, as claimed in the "Z1b findings" section of [Z1-resolution.md](Z1-resolution.md).
  - BDRPG `9f0bd80` on top of `d6fcbb0`. My checkout's head is `b08efb7`, which only adds the brief (`git diff --stat d6fcbb0 b08efb7` lists the six corrected files plus the brief).
  - Z-Stack fork `~/Projects/z-stack` commit `d9e2c69` (README only). `main` = `origin/main` = `d9e2c69`.
  - Regressions in what `9f0bd80` touches. Everything else Z1 and Z1b already verified, and I did not redo it.
- **Reviewer role:** independent reviewer following `docs/reviews/briefs/Z1c-reinspection.md` and `docs/INDEPENDENT-REVIEWER-PROMPT.md`. I am not the Z1 or Z1b reviewer or the implementer. I read AGENTS.md, [Z1b-reinspection.md](Z1b-reinspection.md) and the resolution.
- **What I changed:** I edited no tracked file and committed and pushed nothing. My `gh` calls were reads. This report is the only file I created in the worktree, and it is uncommitted.
- **Side effects outside the worktree, all reverted:**
  - I built the probe into a scratch `CARGO_TARGET_DIR` and ran the workspace tests in another scratch target. I deleted both.
  - I added a temporary detached `git worktree` at `4ec1c29` in scratch. I removed it with `git worktree remove` and pruned, so `git worktree list` no longer shows it.
  - I copied the probe into this worktree's git-ignored `spikes/desktop/target/debug/` for the same-checkout runs. I deleted that directory afterwards, and `git status --porcelain --ignored` is empty.
  - The capture runs opened probe windows. The script closed all of them except the two orphans from the `setsid -f` runs (pids 599763 and 599825), which I killed with `pkill -x bdrpg-desktop-p`. No probe was running before I started. `pgrep -a bdrpg-desktop` finds nothing at the end.
- **Date:** 2026-12-06.

## Verdict

**PASS WITH FOLLOW-UPS.**

Five corrections are resolved: N2, N3, N4, N5 and N6. N1 is resolved for its documented part: the header and the error message now state the limitation. The PID warning that was added for N1 doesn't fire in the case it was written for (C1).

I found no Critical, High or Medium findings and no regressions in the protected areas:

- no Rust, Cargo, fixture, workshop, Master, reviewer-prompt, AGENTS.md or GLOSSARY.md file changed;
- no generated file is tracked;
- `cargo test` passes 56 of 56 with warnings denied.

There are two new Low findings and three Suggestions:

- **C1 (Low):** in the `setsid -f` case, the N1 warning never fires. On a repeat run it names an earlier orphan.
- **C2 (Low):** when the window owner's executable can't be hashed, `commit` falls back to the working directory. That brings back the N2 mislabel.
- **C3–C5 (Suggestions):** stale wording in `docs/agents/z-stack.md`, in the fork's plugin README and in the coverage check.

## Commands run and observed results

| # | Command / check | Observed result |
|---|---|---|
| 1a | `git diff d6fcbb0 9f0bd80 --stat`; I read every hunk except the body of the added Z1b report | 6 files, +253/−35: vocabulary.md, coverage.py, MANAGER-HANDOFF.md, Z1-resolution.md, the new Z1b-reinspection.md and `tools/capture-native.sh`. |
| 1b | `git diff --name-only d6fcbb0 9f0bd80 \| grep -Ei '\.rs$\|Cargo\|fixture\|workshop\|MASTER-DEV\|INDEPENDENT-REV'`; the same diff restricted to `AGENTS.md` and `GLOSSARY.md`; `git ls-files \| grep -Ei '__pycache__\|\.pyc$\|/target/'` | No match (exit 1), empty, and no match (exit 1). |
| 1c | `diff` of the committed `docs/reviews/Z1b-reinspection.md` against the Z1b reviewer's uncommitted copy in its worktree | Identical. |
| 2a | `HYPRLAND_INSTANCE_SIGNATURE` set; `hyprctl version -j` | Version `0.57.2`. `spikes/desktop/target/debug/bdrpg-desktop-probe` didn't exist, so I built `spikes/desktop` in debug (`--locked --offline`, scratch `CARGO_TARGET_DIR`): exit 0 in 2 min 54 s. The binary's sha256 is `eccb7f16…`. |
| 2b | Direct, with the binary in the scratch target directory, outside any repository: `tools/capture-native.sh <scratch>/direct.png bdrpg-desktop-probe 3 -- <bin>` | Exit 0 in 8.5 s. PNG `cd08a585b97ef9f3…`. `binary` is the scratch path, `binarySHA256 eccb7f16…`, `cwd` is this worktree. `commit`, `commitOf` and `dirty` are `null` (the binary isn't in a checkout). Hyprland `0.57.2`, `firstVulkanDevice "Intel(R) Iris(R) Xe Graphics (TGL GT2)"`, size `1280x720`, scale 1. No probe left. |
| 2c | Direct, with the binary copied into this worktree's ignored `spikes/desktop/target/debug/` | Exit 0, PNG `cd08a585…`. `binarySHA256 eccb7f16…`. `commit b08efb76…`, `commitOf` this worktree, `dirty false`. |
| 2d | Through `-- sh -c "<worktree bin>; true"` | Exit 0, PNG `cd08a585…`. `command` is `["sh","-c","…; true"]`. `binary` is the probe, not the shell. `binarySHA256 eccb7f16…`, the same as `sha256sum <bin>`. `commit b08efb76…` = `git rev-parse HEAD`, `commitOf` this worktree, `dirty false`. No probe left. **This fixes N2's wrapper case.** |
| 2e | `-- setsid -f <bin>`, with no other probe running | After 0.14 s: `error: the command exited, or left its session, before opening a window titled 'bdrpg-desktop-probe'`, exit 1, no PNG. **No warning was printed.** 3 s later the orphan (pid 599763) was running and had mapped its window (C1). |
| 2f | The same again, with orphan 599763 still running | `warning: a window titled 'bdrpg-desktop-probe' belongs to pid 599763 outside the launched session; if the command started it, it is still running`, then the same error, exit 1. The new orphan from this run, **pid 599825, was not named** (C1). I killed both. |
| 2g | `-- /no/such/bin`; `-- nosuchcmd_zz`; `--` a file without the execute bit | `error: command not found: <arg>`, exit 1, immediately, for each. **This fixes N4's missing-command case.** |
| 2h | Fake `hyprctl` first on `PATH` (answers `version` with the given JSON and passes every other call to `/usr/bin/hyprctl`), with a full capture of the probe each time | `{"tag":"v0.57.2"}`: exit 0, the sidecar reads `hyprland "0.57.2"`. `{"branch":"x"}`: `error: cannot read the Hyprland version from hyprctl version -j`, exit 1. `not json`: `error: hyprctl version -j did not return JSON`, exit 1. `{"version":"0.56.1"}`: `error: Hyprland 0.56.1 is older than 0.57; …`, exit 1. Extra case `{"version":null,"tag":"v0.58.0"}`: exit 0, `0.58.0`. A contrived `[]` still gives an `AttributeError` traceback. Real `hyprctl` never returns a list, so I don't count this as a finding. **N4's version case is fixed.** |
| 2i | Second checkout: `git worktree add --detach <scratch>/wt-4ec1c29 4ec1c29`, then the probe copied to its `spikes/desktop/target/debug/`. I ran the script from this worktree, directly and through `sh -c` | Both exit 0, PNG `cd08a585…`. `cwd` is this worktree. `commit 4ec1c29a…` and `commitOf <scratch>/wt-4ec1c29`, `dirty false`. **`commit` names the binary's checkout, not the cwd.** |
| 2j | Fallback path: a copy of the probe in the 4ec1c29 checkout, deleted 5 s into an 8 s settle wait (as when a rebuild replaces the file while the app runs) | Exit 0. `binary null` and `binarySHA256 null`, **but `commit b08efb76…` and `commitOf` this worktree, the cwd**, although the executable came from the 4ec1c29 checkout (C2). |
| 2k | Read the script in full | `command -v "$1"` runs after `shift 4`, so it checks the command, not the title. The sidecar runs after `grim` but before the `EXIT` cleanup, so `/proc/<pid>/exe` is read while the app runs. `elsewhere()` runs only on the two failure paths. A first attempt with a renamed binary timed out after 30 s, because the probe's window title follows the executable's name. That was my setup error, not a defect. |
| 3a | `python3 -I coverage.py GLOSSARY.md` | `127 of 127 glossary terms named in an audit item`, exit 0. |
| 3b | Mutations of a scratch vocabulary, removing a term from its item head: Navigation Graph, Prefab Instance, Spatial Object, Spatial Runtime, Spatial Behavior, the variant kinds, and "with the Browser Workshop" | Each one gives exit 1 with exactly the removed terms (`missing: Navigation Graph`, …; the variant mutation gives State Variant and Structural Variant). |
| 3c | The `d6fcbb0` vocabulary under the new head rule | `115 of 127`. The 12 missing terms are exactly the ones the resolution says it moved into heads. |
| 3d | Script over the heads: bullets without " — ", matches only across a boundary, matches that are not whole words, and terms that match only inside a longer glossary term | Every one of the 79 bullets has " — ", and nothing matches only across a boundary. `Transaction` matches the head `Transactions`, which is fine. `Geometry`, `Traversal` and `Asset` match only inside longer terms (Render/Collision Geometry, Physical Traversal Validity / Traversal Profile, Asset Workshop / Asset Definition) (C5). |
| 3e | Vocabulary diff against GLOSSARY.md and the Master | Every hunk only renames heads. Each term moved into a head appears in the glossary, and every description keeps its meaning, phases and Master citations. "Movement Mode (Discrete / Guided / Surface-Constrained Movement)" keeps the modes distinct, and "Map Variant (Presentation / State / Structural Variant)" keeps the base/override semantics. Cartography now cites "Master §5, §13; GLOSSARY", which matches Z1b's reading (§12 doesn't mention cartography). No new requirement and no competing roadmap. |
| 3f | `grep` for references to the coverage output | SKILL.md §1 still says the script "must print every glossary term as covered". The output now says "named in an audit item". The meaning is clear (C5). |
| 4a | `git -C ~/Projects/z-stack show d9e2c69`; `git diff --stat 111cf06 d9e2c69`; `git diff --quiet 111cf06 d9e2c69 -- plugins` | One README line in "This fork": "leaves out the bundled ElevenLabs MCP for Claude Code (the Antigravity `mcp_config.json` keeps it, as upstream)". Only the README changed, and `plugins/` is identical (exit 0). The commit is authored with the owner's personal address (S4, the owner's decision). |
| 4b | `diff -r ~/.claude/plugins/cache/z-stack/z-stack/0.6.6-fork.2 ~/Projects/z-stack/plugins/z-stack` | Identical except the runtime `.in_use` marker. |
| 4c | `grep -rni elevenlabs` in the fork | The root README Layout section says `(.mcp.json removed in this fork; see FORK.md)`. The plugin's own `plugins/z-stack/README.md`, last changed upstream in `943dc27` and shipped in the installed plugin, still lists `.mcp.json  bundled ElevenLabs OAuth MCP (Claude Code)`, although the file is absent (C4). |
| 4d | MANAGER-HANDOFF §3 | "no external provider in Claude Code (the ElevenLabs MCP entry was removed; the unused Antigravity manifest keeps it, as upstream)". This is accurate against FORK.md and `mcp_config.json`. |
| 5a | Relative-link checker (files and `#anchors`) over vocabulary.md, MANAGER-HANDOFF.md, Z1-resolution.md, Z1b-reinspection.md and the brief | 44 links. The only broken one was the resolution's link to `Z1c-reinspection.md`, which this report now satisfies. The `#z1b-findings` and `#3-engineering-skills-and-configuration` anchors resolve. |
| 5b | `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline`, with the brief's `CARGO_HOME`/`RUSTUP_HOME` and a scratch target | Exit 0. 10 + 11 + 4 + 1 + 10 + 4 + 4 + 12 + 0 = **56 passed**, 0 failed. |
| 5c | `docs/agents/z-stack.md` § Capturing, which `9f0bd80` doesn't change | It still lists "commit and dirty flag … GPU and driver". It doesn't say that the commit is the one of the binary's checkout, that the GPU field is now `firstVulkanDevice` (the first device), or that the command must stay in its session (C3). |

## Resolution of the Z1b findings

| ID | Z1b severity | Status | Evidence |
|---|---|---|---|
| N1 | Low | **Resolved in part.** The header and the error message are corrected. The added warning is ineffective in the `setsid -f` case (C1). | 2e and 2f. The header now says the command must stay in its session and names the launchers that don't. The message reads "exited, or left its session". The orphan is still left running. That limit is documented, but the promised PID warning appears only when an older window already exists, and then it names that window's process. |
| N2 | Low | **Resolved.** One fallback remains (C2). | 2b–2d and 2i. Through `sh -c`, `binarySHA256` equals `sha256sum <bin>`. A binary from another checkout records that checkout's commit, and a binary outside any repository records `null`. The GPU field is renamed `firstVulkanDevice`, and the header says to check it on multi-GPU machines. |
| N3 | Low | **Resolved.** | 3a–3e. Only item heads count, every mutation is caught, the docstring states the real rule, and the resolution's M2 row now says 42 missing (and explains the earlier 24). |
| N4 | Suggestion | **Resolved.** | 2g and 2h. |
| N5 | Suggestion | **Resolved** in the two named places. The plugin README still has the old wording (C4). | 4a–4d. |
| N6 | Suggestion | **Resolved.** | 3e. |

## New findings

### C1 · Low · The N1 warning doesn't fire for the launcher it targets, and on a repeat run it names the wrong process

- **Location:** `tools/capture-native.sh:91-103` (`elsewhere`) and `:109`.
- **Evidence:**
  - `-- setsid -f <bin>`: `setsid -f` forks and exits immediately. The session is empty at the first `pgrep -s`, so the script exits after 0.14 s. The probe maps its window about a second later. `elsewhere` therefore finds nothing, and no warning is printed (2e).
  - A second identical run warned about pid 599763, the orphan from the first run, while that run's own orphan, 599825, went unnamed (2f).
  - The resolution says "the script warns with the PID when a window with the title belongs to another session". That holds only for windows that already exist.
- **Why it matters:** N1's remedy was to tell the user about the leftover process. The documented case still leaves a silent orphan. On repeat runs the hedged message points at the wrong PID, which misleads anyone trying to clean up. The documented use, the built binary, is unaffected, so this stays Low.
- **Recommended correction:**
  - Before launching, snapshot the addresses of windows that already have the title.
  - When the session empties early (or on the 30 s timeout), keep polling for a few seconds (for example 5 s, or until the original 30 s run out) for a *new* window with the title outside the session. Report its PID, or say that no such window appeared.
  - Alternatively, drop the warning and keep only the documented limitation, and correct the resolution's wording.
- **Regression check:**
  - With no probe running, `-- setsid -f <bin>` prints a warning that names the new orphan's PID.
  - With an older probe already running, it names only the new one.

### C2 · Low · When the executable can't be hashed, `commit` silently reverts to the working directory

- **Location:** `tools/capture-native.sh:136-141` (`checkout = os.path.dirname(binary) if binary else os.getcwd()`), and the `commit`, `commitOf` and `dirty` fields.
- **Evidence:** the binary in the `4ec1c29` checkout was deleted during the settle wait. The sidecar recorded `binary null`, `binarySHA256 null`, `commit b08efb76…` and `commitOf` this worktree, the cwd (2j). That is the N2 mislabel, back on the error path.
  - The trigger is any time `realpath(/proc/<pid>/exe)` can't be opened: the file was replaced by a rebuild of the same target (cargo writes a new inode), it was deleted, or the window's pid belongs to another PID namespace.
  - In the first two cases `/proc/<pid>/exe` itself is still readable.
- **Why it matters:** N2 was about sidecars stating the wrong build. A null hash next to a confident wrong commit is still misleading. An after-side rebuild into a shared target directory while the before side is captured would produce exactly this.
- **Recommended correction:**
  - Hash `open(f"/proc/{pid}/exe", "rb")` directly, which works for a deleted or replaced file.
  - Take the path from `os.readlink`, strip a trailing ` (deleted)`, and record `binaryReplaced: true` when it is present.
  - When the executable still can't be read, set `commit`, `commitOf` and `dirty` to `null` instead of using the cwd. `cwd` is already its own field.
- **Regression check:**
  - Delete or replace the binary during the settle wait. The sidecar's `binarySHA256` equals the original hash and `commitOf` is the binary's checkout.
  - Alternatively, with the read forced to fail, `commit` is `null`.

### C3 · Suggestion · The capture policy doc wasn't updated with the script

`docs/agents/z-stack.md` § Capturing still lists "commit and dirty flag … GPU and driver". It doesn't say:

- that the commit is the one of the checkout containing the window's executable;
- that `gpu` is now `firstVulkanDevice`, the first Vulkan device, to be checked on multi-GPU machines;
- that the command must keep its processes in the session it starts.

Z1b's N1 remedy named this file, and agents read it rather than the script header. Add one sentence. With the commit now taken from the binary's checkout, "Build the before side in a detached worktree" is the right instruction, so keep it.

### C4 · Suggestion · The fork's plugin README still lists the removed `.mcp.json`

`~/Projects/z-stack/plugins/z-stack/README.md`, which ships inside the installed plugin, still says `.mcp.json  bundled ElevenLabs OAuth MCP (Claude Code)`. Its `--audio-creator` text says ElevenLabs is "bundled directly in `z-stack`". The root README's Layout section was already corrected. This wording comes from upstream and predates the N5 correction, but it contradicts FORK.md for anyone reading the installed copy.

- **Recommended correction:** mirror the root README's "(.mcp.json removed in this fork; see FORK.md)" line in the plugin README, with a version bump because it changes plugin content. Otherwise, note in FORK.md that the plugin README is upstream text.

### C5 · Suggestion · Small residues in the coverage check

- **Substring matching:** the head test is still a substring test. `Geometry`, `Traversal` and `Asset` pass only because longer terms (Render Geometry, Physical Traversal Validity, Asset Workshop) contain them (3d). They are umbrella terms audited by whole sections, so this is acceptable today. The same mechanism could hide a specific term whose name is contained in a longer one.
  - **Recommended correction:** remove longer glossary terms from the heads before testing a shorter one. For an umbrella term, either name it explicitly in a head or list it under a "Section terms" note.
- **Wording:** SKILL.md §1 says the script must "print every glossary term as covered". The output now reads "N of N glossary terms named in an audit item". Align the two.

## Other observations (no action required by this review)

- **The PR body is out of date.** PR #23 is a draft with head `b08efb7`. Its body still says "127 of 127 glossary terms covered", lists the ElevenLabs removal without the qualification, and leaves "Reinspection (Z1b)" unchecked. That is outside the commit under review. Update it before merge.
- **WORKFLOW still records Z-Stack `111cf06`.** The fork's `main` is now `d9e2c69`. The plugin content is identical (4a), so the recorded revision is accurate for the install.
- **`commit` is the checkout's HEAD at capture time, not the build commit.** A binary built, then left in a checkout that later moved, records the new HEAD. The header states this ("the git checkout that contains it"). A binary in a target directory outside any repository records `null`, which is honest (2b).

## Confirmed defects, hypotheses and preferences

- **Confirmed by execution:**
  - C1: both the missing warning and the wrong PID.
  - C2: the deleted-binary case.
  - C5: the substring matches.
- **Confirmed by reading:** C3; C4; C5 (the SKILL.md wording).
- **Hypothesis:**
  - C2 via another PID namespace, such as flatpak: not tested.
  - C2 via an in-place cargo rebuild: I reproduced it by deleting the file, not with cargo itself.
- **Preferences:** C3–C5.

## Unavailable evidence and limits

- **Visual inspection:** I didn't open the captured PNGs. I compared their sha256 with the PR evidence hash `cd08a585…`, which Z1 and Z1b had already inspected visually. All ten successful captures matched it.
- **Multi-GPU devices:** the `firstVulkanDevice` label and its caveat couldn't be checked against a second GPU, because this machine has one.
- **Old Hyprland:** older releases were simulated with a fake `hyprctl`, not a real installation.
- **Launcher handoffs:** handing off to an existing instance through D-Bus or single-instance mechanisms wasn't tested. Only `setsid -f` was tested.
- **Interrupts:** neither SIGINT nor SIGTERM cleanup was re-run. `9f0bd80` doesn't change `cleanup` or the trap, and Z1b tested SIGTERM.
- **Not re-run:** checks outside the brief: `tally.py`, `evidence.py`, the skills fork and the evidence branch.

## Recoverable checkpoint

This reinspection covers BDRPG `9f0bd80` (checkout `b08efb7`, which adds only the brief) and Z-Stack fork `d9e2c69`, with the installed `0.6.6-fork.2` plugin identical to its `plugins/z-stack`. The report is uncommitted in the review worktree. The scratch builds, the temporary `4ec1c29` worktree and the copied binary are deleted. No probe process is left running.
