# Z1b · Reinspection of the Z-Stack integration corrections

- **Scope:** the corrections for review [Z1](Z1-zstack-integration.md), as claimed in [Z1-resolution.md](Z1-resolution.md).
  - BDRPG `zstack/engineering-workflow`: `4c0d09f` and `4bfb307` on top of the Z1-reviewed `7cad0d5`. My checkout's head is `d6fcbb0`, which only adds the brief (`git diff --stat 4bfb307 d6fcbb0` shows one file, the brief).
  - Z-Stack fork `~/Projects/z-stack` `main` `111cf06` (Z1 reviewed `396d6f4`), installed as plugin `z-stack@z-stack` `0.6.6-fork.2`.
  - Skills fork `~/Projects/skills` `main` `45a90e7` (Z1 reviewed `8116156`).
  - PR #23 body and evidence commit `042d4aba7c55ea7391a2b09620da198060fd26e0` on `z-stack-evidence`.
- **Reviewer role:** independent reviewer following `docs/reviews/briefs/Z1b-reinspection.md` and `docs/INDEPENDENT-REVIEWER-PROMPT.md`. I am not the Z1 reviewer or the implementer. I read AGENTS.md, the Z1 report and the resolution, and the Master sections that the vocabulary cites (§4–§7, §12, §13 and §18).
- **What I changed:** I edited no tracked file and committed and pushed nothing. All my `gh` calls were reads. This report is the only file I created in the worktree, and it is uncommitted.
- **Side effects outside the worktree:**
  - Builds and test outputs went to a session scratch directory, which I deleted afterwards.
  - The capture runs opened probe windows and one `foot` window on the desktop. The script closed all of them except two that I started on purpose: the orphan from the `setsid -f` probe (N1) and a second probe started outside the script to check window matching. I killed both. `pgrep -x bdrpg-desktop-p` finds nothing at the end.
- **Date:** 2026-12-06.

## Verdict

**PASS WITH FOLLOW-UPS.**

Every Z1 finding is resolved, apart from S4, which waits on the owner's decision. I found no Critical, High or Medium findings and no regressions in the protected areas:

- no Rust, Cargo, fixture, workshop, Master or reviewer-prompt file changed;
- no generated file is tracked;
- `cargo test` passes 56 of 56 with warnings denied.

There are three new Low findings (N1–N3) and three Suggestions (N4–N6). All are edge cases or wording:

- **N1:** the capture script still orphans an app that leaves its session.
- **N2:** the new sidecar fields can describe the wrapper or the current directory rather than the captured build.
- **N3:** the coverage check passes "Navigation Graph" because of a passing mention, and its docstring and the resolution's "24 missing" figure are inaccurate.

## Commands run and observed results

| # | Command / check | Observed result |
|---|---|---|
| 1a | `git diff 7cad0d5 4bfb307 --stat` | 11 files, +412/−52: `bdm-editor-audit` SKILL.md, vocabulary.md, new `coverage.py`, `tally.py`; `.gitignore`; `docs/agents/z-stack.md`; MANAGER-HANDOFF.md; WORKFLOW.md; the two review files; `tools/capture-native.sh`. I read every hunk. |
| 1b | `git diff --name-only 7cad0d5 4bfb307 \| grep -Ei '\.rs$\|Cargo\|fixture\|workshop\|MASTER-DEV\|INDEPENDENT-REV'`; `git diff 7cad0d5 4bfb307 -- AGENTS.md GLOSSARY.md docs/MASTER-DEVELOPMENT-DIRECTIVE.md` | No match (exit 1), and both diffs are empty. |
| 1c | `git ls-files \| grep -Ei '__pycache__\|\.pyc$'`; `git diff --stat 4c0d09f 4bfb307` | Nothing is tracked now. `4c0d09f` had added `scripts/__pycache__/tally.cpython-314.pyc` and `4bfb307` removes it and adds `__pycache__/` to `.gitignore`. The `.pyc` stays in branch history. Its only embedded path is the relative `.claude/skills/bdm-editor-audit/scripts/tally.py`, with no home path, and the repository is PRIVATE. |
| 2a | `echo $HYPRLAND_INSTANCE_SIGNATURE` (set); `hyprctl version -j` (`"version": "0.57.2"`); `grim -h` (lists `-T <identifier>`) | Hyprland session available. |
| 2b | Built `spikes/desktop` (debug, `--locked --offline`, scratch `CARGO_TARGET_DIR`) | Exit 0 in 2 min 56 s. |
| 2c | `tools/capture-native.sh <scratch>/direct{1,2}.png bdrpg-desktop-probe 3 -- <bin>`, twice | Both exit 0. Both PNGs are `cd08a585b97ef9f3…`, the same as the PR evidence. The PNG shows the egui "BDRPG desktop probe" panel, "Clicks: 0", at 1280×720. The sidecars are equal apart from `file`: `size 1280x720`, `monitorScale 1`, `command` an argv array, `binary` absolute, `binarySHA256 680f214d…`, `cwd`, `commit d6fcbb0…`, `dirty false`, `hyprland 0.57.2`, `gpu "Intel(R) Iris(R) Xe Graphics (TGL GT2)"`, `driver "Mesa 26.3.1-arch1.3"`. Afterwards `pgrep -x bdrpg-desktop-p` exits 1. |
| 2d | Same, through `-- sh -c "<bin>; true"` | Exit 0 in 5 s, PNG `cd08a585…`, no probe left. The sidecar's `binary` is `/usr/bin/bash` with that file's hash (N2). |
| 2e | Through the same wrapper with title `nope` | After 33 s: `error: no window titled 'nope' from the launched command within 30 s`, exit 1, no PNG, empty stdout, no probe left. |
| 2f | `env -u HYPRLAND_INSTANCE_SIGNATURE … -- <bin>` | `error: not in a Hyprland session (HYPRLAND_INSTANCE_SIGNATURE is unset)`, exit 1, nothing started. |
| 2g | `-- false`, `-- true`, `-- /no/such/bin` | Each gives `error: the command exited before opening a window titled 't'`, exit 1, immediately. For the missing binary, setsid's own message is discarded (N4). |
| 2h | Too few arguments; no `--` | The usage line, exit 2. |
| 2i | Window closes during the settle wait: `… 10 -- timeout 5 <bin>` | `error: the window closed during the 10 s settle wait`, exit 1, no PNG, nothing left. |
| 2j | `SIGTERM` to the script during a 15 s settle wait | The script exits 143. Cleanup ran: the probe was gone within 3 s. |
| 2k | A probe already running in another session with the same title, then a capture of a second probe | Exit 0 and PNG `cd08a585…`, so it captured its own floated window. The outside probe was left running, and I killed it. The session match prevents capturing the wrong window. |
| 2l | Unusual title and arguments: `foot -T 'z1b it'"'"'s "q" $HOME \x ✓ ;)' sh -c 'sleep 20'` | Exit 0 with a 700×500 PNG. The sidecar keeps the title and the argv exactly, with quotes, `$`, backslash and Unicode intact. No `foot` left. |
| 2m | A command that leaves its session: `-- setsid -f <bin>` | `error: the command exited before opening a window …`, exit 1, **and the probe kept running** (N1). I killed it. |
| 2n | Version gates, using fake tools on `PATH` in scratch | A `hyprctl` that reports `0.56.1` gives `error: Hyprland 0.56.1 is older than 0.57 …`, exit 1. A `grim -h` without `-T` gives `error: grim lacks -T (needs grim 1.5+)`, exit 1. A `hyprctl` whose JSON has `tag` but no `version` gives a Python `KeyError: 'version'` traceback, exit 1 (N4). |
| 2o | Read the session logic | `setsid` runs in place because a background job in a non-interactive script isn't a process-group leader. The sid loop tolerates the fork-to-exec window. `A \|\| B && break` is safe under `set -e`. Linux keeps a PID number allocated while it is still a session ID, so `pkill -s` can't hit a reused PID while session members live. The title reaches Python through the environment and is never interpolated. Only the hex address goes into the Lua dispatch string. A window closing between the final `window()` call and `grim` would make `grim` fail and the script exit non-zero under `set -e` (reasoned, not reproduced). |
| 3a | `coverage.py GLOSSARY.md` | `127 of 127 glossary terms covered`, exit 0. |
| 3b | `coverage.py` against the vocabulary at `7cad0d5` | `85 of 127 … covered`, **42** missing, exit 1. The resolution says 24 (N3). |
| 3c | Mutation: delete the Floor Group, Camera Heading, Doorway / Door or Nominal Heading item, then run `coverage.py` | Each deletion is caught (exit 1, the right terms listed). |
| 3d | Which terms appear only outside an item's head (the text before " — ")? | 13 terms, each matched as a whole word. 12 are audited in an item's description or are a section name. **Navigation Graph** appears only in the Cartography item, as something cartography is *separate from* (N3). |
| 3e | `coverage.py` with a file that has no terms; with no arguments | `error: no **Term**: entries found …`, exit 1; the usage line, exit 1. |
| 3f | New vocabulary items against GLOSSARY.md and the Master | Definitions are faithful to the glossary. Nominal Heading / Geometric Direction / Displacement Vector match §4 "Directional construction correction" and AGENTS.md. Guided Corner matches §6 ("configurable per module … not automatically choose a branch"). Detail Placement matches §7 (individual, line, scatter, patterned). Map Connection / Physical Alignment and Map Instance match §12. Phase hints follow ROADMAP and §18, and the file still says "the roadmap wins". I found no new requirement and no competing roadmap. One citation is loose: §12 does not mention cartography, and Cartographic Discovery is in the glossary only (N6). |
| 3g | SKILL.md §1 | "For a full run, first run `python3 <skill>/scripts/coverage.py GLOSSARY.md`; it must print every glossary term as covered …" This makes the check part of a full run. |
| 4 | `tally.py` on scratch plans | A plan with an audit table, a blank line, an unrelated 3-column table and `## Totals ` (trailing space) followed by stale text: `--json` counts 3 rows (NOW: HAVE 1, PARTIAL 1, bugs 1; LATER: MISSING 1), with no column error. `--write` twice gives the same sha256 (`55517b46…`), one `## Totals`, and the stale text replaced. Rejections, each exit 2 with a line-numbered error: N/A+NOW, HAVE+EXCLUDED, `HAVE + bug`, `N/A + bug`, 7 columns, 5 columns, expectation `SOON`, empty milestone and evidence, and no rows. An escaped `\|` in the term is accepted. |
| 5a | `git -C ~/Projects/z-stack diff 396d6f4 111cf06` | 6 files, +8/−8: the version bump in three manifests, FORK.md, the `evidence` Linux row (now `grim -T <stableId>`, with the reason `grim -g` isn't enough) and `evidence.py` (`histogram()[255]`). `main` = `origin/main` = GitHub `main` = `111cf06`. `upstream` push is disabled. |
| 5b | `git diff --quiet upstream/main 111cf06 -- <p>` | `game-audit`, `bird` and `LICENSE` are identical. |
| 5c | FORK.md against `git diff upstream/main 111cf06` | Accurate. It says the changes apply in every repository and lists them, including the Pillow fix. Only the marked sections read the policy. It qualifies the ElevenLabs line to the Claude Code plugin and names the Antigravity `mcp_config.json`. The unconditional `evidence` changes are listed in the table. The fork's README "This fork" paragraph still says it "leaves out the bundled ElevenLabs MCP" without that qualification (N5). |
| 5d | Fork diff against upstream grepped for `bdrpg\|bendy\|porymap\|trainerx493\|/home/\|gmail\|@….com\|api_key\|secret\|password\|ghp_\|sk-` | One hit: the fork's own install command `TrainerX493/z-stack`. No BDRPG content, home paths, addresses or secrets in the diff. The new commits `111cf06` and `45a90e7` are still authored with the owner's personal address (S4). |
| 5e | `evidence.py` with `python3 -I -W error::DeprecationWarning` on synthetic 200×100 PNGs | A 20×10 block reports `1.00% changed` (histogram 200). 37 scattered changed pixels plus 50 below-threshold changes report `0.18%` (histogram 37, matching the old `getdata()` count of 37). Identical files report `0.00% (IDENTICAL FILES)`. Exit 0, with no warning raised. The old `getdata()` path does raise `DeprecationWarning` on Pillow 13.0.0. |
| 5f | `diff -r ~/.claude/plugins/cache/z-stack/z-stack/0.6.6-fork.2 ~/Projects/z-stack/plugins/z-stack`; `installed_plugins.json`; `claude plugin list` | Identical except the runtime `.in_use` marker. Recorded as `0.6.6-fork.2`, `gitCommitSha 111cf060…`, enabled. The old `0.6.6-fork.1` cache directory is still on disk; it is inactive. |
| 6 | `git -C ~/Projects/skills diff 8116156 45a90e7`; diff of every linked skill; the lock file | One hunk: `implement-spec` step 8 now calls only `pr`, and `pr`'s fork hook calls `z-stack:pr-evidence`, so evidence publishes once. `main` = `origin/main` = `45a90e7`. All 27 `~/.claude/skills` links into `~/.agents/skills` are identical to the fork (`diff -rq`, 0 differ). The lock file has 27 `TrainerX493/skills` entries, all at commit `45a90e72…`. |
| 7 | The `bdm-editor-audit` description in SKILL.md and in this session's skill listing | Both contain "Use instead of z-stack:game-audit in BDRPG." |
| 8a | `gh api …/git/trees/042d4ab…?recursive=1`; each file fetched raw | 16 files. `compare/69c480e...042d4ab` shows that only `history-raw.md` was added. Both the before and after PNG are `cd08a585…`, matching `manifest.json`. |
| 8b | Script: runs 2–6 in `history-raw.md` against `metrics.json` | All 6 series match: fill, evict and RSS, before and after. Each log has 6 runs, with run 1 the warm-up. The `metrics.md` medians, ranges and "5 / 5" agree. |
| 8c | Branch history; `manifest.json` at `e7a34d3` | Linear: `e7a34d3` (root) ← `c37867d` ← `cc96fd0` ← `69c480e` ← `042d4ab` = branch head, so no force-push. `e7a34d3` still serves its own manifest (`createdAt 2026-12-06T20:03:36`, the "git diff … is empty" note), which differs from the current one, and its own `report.html` blob. |
| 8d | `gh pr view 23` | Draft; head `d6fcbb0`. Revisions `111cf06` (0.6.6-fork.2) and `45a90e7` match. The test plan reflects the corrections (`sh -c` capture, no Hyprland, wrong title, early exit, `coverage.py` 127/127). Z1 and Z1-resolution links point at the branch. "Reinspection (Z1b)" and "images render" are unchecked, which is honest. Images are pinned to `042d4ab`. No placeholder evidence. The published `capture-*.json` sidecars are the pre-correction format (no commit, hash or GPU). That is consistent with when they were captured, and the PNG hash is reproduced by the corrected script (2c). |
| 9a | Relative-link checker (files and `#anchors`) over the resolution, the Z1 report, `z-stack.md`, WORKFLOW, MANAGER-HANDOFF, SKILL.md, vocabulary.md and the brief | 75 links, 0 broken. The only unresolved link is the resolution's link to this report, which resolves once this file exists. |
| 9b | Revisions recorded | WORKFLOW § Sources: `45a90e7`, and `111cf06` / `0.6.6-fork.2`. MANAGER-HANDOFF §3 records `0.6.6-fork.2` but no commit hashes, and points to WORKFLOW for revisions (it never held hashes). It still says the fork has "no external provider" without FORK.md's new qualification (N5). |
| 10 | `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` (scratch target) | Exit 0. 10 + 11 + 4 + 1 + 10 + 4 + 4 + 12 + 0 = **56 passed**, 0 failed. |

## Resolution of the Z1 findings

| ID | Z1 severity | Status | Evidence |
|---|---|---|---|
| M1 | Medium | **Resolved** | 2c–2e, 2j, 2k: the wrapper launch succeeds; a wrong title fails clearly after 30 s; nothing is left running; SIGTERM cleans up; the session match also stops it capturing an unrelated window with the same title. The header and `z-stack.md` say to pass the built binary. The residual case of a command that leaves its session is N1. |
| M2 | Medium | **Resolved** | 3a–3g: 127/127 terms covered, mutations are caught, items are faithful, and SKILL.md makes the check part of a full run. The weaker spots are N3 and N6. |
| L1 | Low | **Resolved** | 2f, 2g, 2i: clear messages outside Hyprland, on an early exit and on a window closing during the wait. A traceback remains for a very old `hyprctl` (N4). |
| L2 | Low | **Resolved** | 2c: commit, dirty flag, cwd, argv, binary and hash, the window's own monitor scale, Hyprland, GPU and driver; the float is verified. The accuracy caveats are N2. |
| L3 | Low | **Resolved** | 5c and WORKFLOW § Sources: FORK.md and WORKFLOW now separate the engineering-skill hooks from the unconditional Z-Stack changes. |
| L4 | Low | **Resolved** (in FORK.md) | 5c. README and MANAGER-HANDOFF still use the unqualified wording (N5). |
| L5 | Low | **Resolved** | 7. |
| L6 | Low | **Resolved** | 4: the trailing-space Totals, the unrelated table after a blank line, an idempotent `--write`, and all the existing rejections still hold. |
| L7 | Low | **Resolved** | 2a, 2n: the 0.57 and `-T` gates work, checked with fake tools. |
| S1 | Suggestion | **Resolved** | 6. |
| S2 | Suggestion | **Resolved** | 5a. |
| S3 | Suggestion | **Resolved** | 8a–8b. |
| S4 | Owner's call | **Open (owner's decision)** | 5d: the new fork commits still use the personal address. Not a defect of the corrections. |
| Pillow fix | — | **Verified** | 5e. |

## New findings

### N1 · Low · The capture script still orphans a command that leaves its session

- **Location:** `tools/capture-native.sh`, the `setsid` launch, the `pgrep -s` liveness check and `cleanup`.
- **Evidence:** `tools/capture-native.sh … -- setsid -f <bin>` printed `error: the command exited before opening a window titled 'bdrpg-desktop-probe'` and exited 1. The probe then opened its window and kept running until I killed it (2m). The same happens with any launcher that daemonizes, or that hands off to an existing instance through D-Bus, a flatpak or a single-instance app.
- **Why it matters:** it is the M1 failure mode (a leftover GUI and a misleading message), narrowed to a less common class of command. The documented use, the built binary, is not affected, so this is Low.
- **Recommended correction:** state in the header and in `z-stack.md` that the command must keep its processes in the session it starts. Change the message to "the command exited (or left its session) before opening a window …". Optionally, after that failure, look once for a window with the title outside the session and warn with its PID instead of leaving it silently.
- **Regression check:** run `-- setsid -f <bin>` and assert that the message mentions leaving the session (and, if implemented, names the PID).

### N2 · Low · Sidecar `binary`, `binarySHA256` and `commit` can describe something other than the captured build

- **Location:** `tools/capture-native.sh`, sidecar block (`shutil.which(command[0])`, `git rev-parse HEAD` in the cwd).
- **Evidence:**
  - Through `sh -c "<bin>; true"`, the sidecar records `"binary": "/usr/bin/bash"` with that file's hash (2d), while the window belongs to the probe.
  - `commit` and `dirty` come from the current directory (2c shows `cwd`). `z-stack.md` says to build the before side in a detached worktree. An agent that runs the script from the head checkout with the before worktree's binary would record the head commit for the before side. I found this by reading; it wasn't reproduced, because my two checkouts were at the same commit.
  - `gpu` and `driver` are the first device in `vulkaninfo --summary`, which may not be the device the app uses on a multi-GPU machine (hypothesis; this machine has one GPU).
- **Why it matters:** these fields were added (L2) so that a sidecar alone shows which build produced each side. When they are wrong they are misleading, which is worse than leaving them out.
- **Recommended correction:**
  - Hash `/proc/<window pid>/exe`, the process that owns the captured window, and record that path. Keep `command` as given.
  - Take the commit from the binary's checkout (`git -C "$(dirname binary)" rev-parse HEAD`, null outside a repository), or document "run the script from the checkout that built the binary" in `z-stack.md`.
  - Label the GPU field as "first Vulkan device".
- **Regression check:** run through `sh -c`; the sidecar's `binarySHA256` must equal `sha256sum <bin>`.

### N3 · Low · The coverage check counts passing mentions, and two coverage claims are inaccurate

- **Location:** `.claude/skills/bdm-editor-audit/scripts/coverage.py` (substring test, docstring); `references/vocabulary.md` (Cartography item); `docs/reviews/Z1-resolution.md` (the M2 row).
- **Evidence:**
  - "Navigation Graph" was missing at `7cad0d5`. It now counts as covered only because the Cartography item says cartography is "separate from render geometry and the navigation graph" (3d). No item audits the graph as such.
  - The docstring says coverage includes the vocabulary's "Covered elsewhere" list. No such list exists in `vocabulary.md`.
  - The resolution says "Before the additions it reported 24 missing". Against the Z1-reviewed vocabulary it reports 42 missing (3b).
- **Why it matters:** the check was added so that a full audit can't look complete while a glossary requirement goes ungraded. A passing mention defeats that for one term today, and could hide more as the vocabulary grows. The two inaccurate statements make the evidence harder to trust.
- **Recommended correction:**
  - Name Navigation Graph in the Navigation Node / Navigation Link item.
  - Match terms against item heads (the text before " — ") or an explicit "Not audited" list, and fix the docstring to match.
  - Correct "24" in the resolution, or say what it was measured against.
- **Regression check:** delete "navigation graph" from the Cartography item; `coverage.py` must still pass only if an item head names it.

### N4 · Suggestion · Two remaining unclear failures in the capture preflight

- A `hyprctl version -j` without a `version` key ends in a Python `KeyError` traceback (2n), and older Hyprland builds report `tag` instead. Fall back to `tag.lstrip("v")` and print "cannot read the Hyprland version".
- A missing or non-executable command reports "the command exited before opening a window", because setsid's stderr goes to `/dev/null` (2g). Check `command -v "$1"` before launching.

### N5 · Suggestion · The ElevenLabs wording is qualified in FORK.md but not elsewhere

The fork's README "This fork" paragraph ("leaves out the bundled ElevenLabs MCP") and MANAGER-HANDOFF §3 ("no external provider (the ElevenLabs MCP entry was removed)") still read as unqualified. Meanwhile `plugins/z-stack/mcp_config.json` and the Antigravity `plugin.json` description still carry ElevenLabs. Add "in Claude Code" to both, as FORK.md now does.

### N6 · Suggestion · Loose Master citation in the Cartography item

`vocabulary.md` cites "Master §5, §12–13" for Cartography / Cartographic Discovery. §5 (modules may contain cartography) and §13 (companion data includes cartography) support it. §12 does not mention cartography, and Cartographic Discovery comes from the glossary only. Cite "§5, §13; GLOSSARY" instead.

## Other observations (no action required)

- `4c0d09f` committed a `.pyc` that `4bfb307` removes. It holds only a relative path, and the repository is private. A squash merge would drop it from `master` entirely.
- The old `~/.claude/plugins/cache/z-stack/z-stack/0.6.6-fork.1` directory remains. It is inactive, because `installed_plugins.json` points at `0.6.6-fork.2`.
- The PR's published capture sidecars predate L2. Recapturing isn't needed, because the corrected script reproduces the same PNG hash.

## Confirmed defects, hypotheses and preferences

- **Confirmed by execution:** N1; N2 (the wrapper case); N3 (the Navigation Graph case and the 42-term count); N4.
- **Confirmed by reading:** N2 (the commit comes from the cwd); N3 (the docstring); N5; N6.
- **Hypothesis:** N2 (multi-GPU device choice; the before side mislabeled when run from another checkout).
- **Preferences:** N4–N6.

## Unavailable evidence and limits

- **PR image rendering:** I couldn't check it for a signed-in viewer, because I had no browser session. I verified the bytes through the API instead.
- **Interrupts:** SIGINT (Ctrl-C) cleanup wasn't tested, because a backgrounded non-interactive job ignores SIGINT. SIGTERM was tested (2j).
- **Old tool versions:** older Hyprland and grim were simulated with fake binaries on `PATH`, not real installations.
- **The setsid fork branch:** the script's check for setsid forking instead of running in place (`sid != pid`) couldn't be triggered from a non-interactive caller. I checked it by reading only.
- **Not re-run:** the PR test-plan items outside the brief (the `ui-demo` scaffold, the `evidence.py` 375 px render, the pokeculdcept discovery run).
- **History cost:** not re-measured. I checked the raw logs against the charted samples only.

## Recoverable checkpoint

This reinspection covers BDRPG `d6fcbb0` (corrections `4c0d09f` and `4bfb307` over `7cad0d5`), Z-Stack `111cf06` with the `0.6.6-fork.2` install, skills `45a90e7`, and evidence commit `042d4ab`. The report is uncommitted in the review worktree. Scratch builds and files were deleted. No probe or `foot` process is left running.
