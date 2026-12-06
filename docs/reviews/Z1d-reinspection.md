# Z1d · Reinspection of the Z1c corrections

- **Scope:** the corrections for Z1c's findings C1–C5, as claimed in the "Z1c findings" section of [Z1-resolution.md](Z1-resolution.md). C1 completes Z1b's N1.
  - BDRPG `156708b` on top of `b08efb7`. My checkout's head is `11c5102`, which only adds the brief. `git diff --stat b08efb7 11c5102` lists the nine corrected files plus the brief.
  - Z-Stack fork `~/Projects/z-stack` commit `d6780f8` on `d9e2c69`. `main` and `origin/main` are both `d6780f8`. It is installed as plugin `0.6.6-fork.3`.
  - Regressions in what these commits touch, and whether the PR #23 body matches the repository. Z1, Z1b and Z1c verified everything else, and I did not redo it.
- **Reviewer role:** independent reviewer following `docs/reviews/briefs/Z1d-reinspection.md` and `docs/INDEPENDENT-REVIEWER-PROMPT.md`. I am not the Z1, Z1b or Z1c reviewer or the implementer. I read AGENTS.md, [Z1c-reinspection.md](Z1c-reinspection.md) and the resolution.
- **What I changed:** I edited no tracked file. I committed and pushed nothing. My `gh` calls were reads. This report is the only file I created in the worktree, and it is uncommitted.
- **Side effects outside the worktree, all reverted:**
  - I built the probe into a scratch `CARGO_TARGET_DIR` and ran the workspace tests in another scratch target. I deleted both.
  - I added a temporary detached `git worktree` at `4ec1c29` in scratch. I removed it with `git worktree remove` and pruned. `git worktree list` no longer shows it.
  - I copied the probe into this worktree's git-ignored `spikes/desktop/target/debug/`. I deleted that directory afterwards, and `git status --porcelain --ignored` is empty.
  - The capture runs opened probe windows. The script closed all of them except the three orphans from the escape runs (pids 621909, 621990 and 622101). I killed those with `pkill -x bdrpg-desktop-p`, and I killed one leaked `sleep 377` (pid 623889). No probe was running before I started. At the end, `pgrep -a bdrpg-desktop` finds nothing.
- **Date:** 2026-12-06.

## Verdict

**PASS WITH FOLLOW-UPS.**

All five Z1c findings are resolved: C1 (which completes N1), C2, C3, C4 and C5. Every regression check the brief names gives the expected result.

I found no Critical, High or Medium findings and no regressions in the protected areas:

- no Rust, Cargo, fixture, workshop, Master, reviewer-prompt, AGENTS.md or GLOSSARY.md file changed;
- no generated file is tracked;
- `cargo test` passes 56 of 56 with warnings denied.

There is one new Low finding and there are three Suggestions:

- **D1 (Low):** `docs/agents/z-stack.md` says the script "names any process that escapes". It only does so when the capture fails. A process that escapes during a successful capture is left running and isn't reported.
- **D2 (Suggestion):** the capture doc doesn't mention `binaryReplacedSinceLaunch`. It also doesn't say that `commit` and `dirty` may not describe the running image when that flag is true.
- **D3 (Suggestion):** the sidecar reads the whole executable into memory to hash it. For the debug probe that is 1.8 GB.
- **D4 (Suggestion):** the new umbrella item sits outside every vocabulary section and doesn't name the items that cover its terms.

## Commands run and observed results

| # | Command / check | Observed result |
|---|---|---|
| 1a | `git diff b08efb7 156708b --stat`; I read every hunk except the body of the added Z1c report | 9 files, +237/−31: SKILL.md, vocabulary.md, coverage.py, `docs/agents/z-stack.md`, MANAGER-HANDOFF.md, WORKFLOW.md, Z1-resolution.md, the new Z1c-reinspection.md and `tools/capture-native.sh`. |
| 1b | `git diff --name-only b08efb7 156708b \| grep -Ei '\.rs$\|Cargo\|fixture\|workshop\|MASTER-DEV\|INDEPENDENT-REV\|AGENTS.md\|GLOSSARY'`; `git ls-files \| grep -Ei '__pycache__\|\.pyc$\|/target/'` | No match for either (exit 1). |
| 1c | `diff` of the committed `Z1c-reinspection.md` against the Z1c reviewer's uncommitted copy in its worktree | Identical. |
| 2a | `HYPRLAND_INSTANCE_SIGNATURE` set; `hyprctl version -j` | Version `0.57.2`. `spikes/desktop/target/debug/bdrpg-desktop-probe` didn't exist, so I built `spikes/desktop` in debug (`--locked --offline`, scratch target): exit 0 in 2 min 59 s. The binary is 1.8 GB, sha256 `f253e5f5…`. Z1c's build hashed differently, `eccb7f16…`. The build path differs, so this is expected. |
| 2b | Direct, with the binary in the scratch target, outside any repository: `-- <bin>`, wait 3 | Exit 0 in 7.85 s. PNG `cd08a585b97ef9f3…`. `binary` is the scratch path, `binarySHA256 f253e5f5…`, `binaryReplacedSinceLaunch false`. **`commit`, `commitOf` and `dirty` are `null`.** `cwd` is this worktree. Hyprland 0.57.2, Intel Iris Xe, Mesa 26.3.1, size 1280x720, scale 1. No probe left. |
| 2c | Direct, with the binary copied into this worktree's ignored `spikes/desktop/target/debug/` | Exit 0 in 7.72 s. PNG `cd08a585…`. `commit 11c51029…` (= `git rev-parse HEAD`), `commitOf` this worktree, `dirty false`. |
| 2d | `-- sh -c "<worktree bin>; true"` | Exit 0 in 7.83 s. PNG `cd08a585…`. `command` is the `sh -c` argv. `binary` is the probe, and its hash equals `sha256sum <bin>`. `false`, this worktree. No probe left. |
| 2e | `-- setsid -f <bin>`, with no probe running | Exit 1 in 1.81 s: `warning: pid 621909 opened a window titled 'bdrpg-desktop-probe' outside the launched session; it is still running (kill 621909)`, then the "exited, or left its session" error. `pgrep` confirms 621909 is the only probe running. **C1's first regression check passes.** |
| 2f | The same again, with 621909 still running | Exit 1 in 2.44 s. The warning names **only 621990**, the new orphan. **C1's second regression check passes.** |
| 2g | Timeout path, with both orphans still running: `-- sh -c "setsid -f <bin>; exec sleep 47"` | Exit 1 in 35.2 s. It names only the new orphan, 622101, then reports `no window … within 30 s`. The `sleep` inside the session was cleaned up. I killed all three orphans afterwards. |
| 2h | A command that exits at once without a window: `-- false`, at `156708b` and with `b08efb7`'s script | New script: exit 1 in 5.31 s, with no warning. Old script: exit 1 in 0.12 s. The 5 s poll only delays failures. |
| 2i | The pre-launch snapshot: `hyprctl clients -j \| python3 …` timed alone | 0.016 s. Successful runs with wait 3 took 7.7–7.9 s, below Z1c's 8.5 s. **Neither change slows a successful run.** |
| 2j | C2 deletion: `git worktree add --detach <scratch>/wt-4ec1c29 4ec1c29`, the probe copied into its `spikes/desktop/target/debug/`, run from this worktree with wait 8, file deleted 6 s after launch | Exit 0. PNG `cd08a585…`. `binarySHA256 f253e5f5…` is the original hash. **`binaryReplacedSinceLaunch: true`**, `commit 4ec1c29a…`, `commitOf <scratch>/wt-4ec1c29`, `dirty false`. `cwd` is this worktree. |
| 2k | C2 rebuild: as 2j, but a different file is `mv`'d over the path 6 s in, the way cargo replaces a binary | Exit 0, PNG `cd08a585…`. The hash is the original `f253e5f5…` (the file at the path then hashed `07a28a49…`). `true`, commit `4ec1c29a…`, the temporary checkout. |
| 2l | C2 extra: the binary's whole `target` directory removed 6 s in | Exit 0. Original hash, `true`. **`commit`, `commitOf` and `dirty` are `null`**, not the cwd's. |
| 2m | Escape during a *successful* capture: `-- sh -c "setsid -f sleep 377; exec <bin>"` | Exit 0 in 8.22 s, PNG `cd08a585…`, no warning. `sleep 377` (pid 623889) was still running afterwards (D1). I killed it. |
| 2n | Hashing cost: `hashlib.sha256(open(<bin>,"rb").read())` timed alone | 1.83 s, peak RSS 1775 MiB (D3). |
| 2o | Read the script in full | `before` is taken after the argument and tool checks and before `setsid`. `escaped` skips windows in `before` or in the session, reports pids whose `getsid` fails, and runs only on the two failure paths. The sidecar takes `readlink`, strips " (deleted)", hashes `/proc/<pid>/exe`, and requires `isdir(dirname(binary))` before calling `git`. All `git` calls are guarded by `if checkout`. |
| 3a | `docs/agents/z-stack.md` § Capturing against the sidecar keys of runs 2b–2l | The doc describes: the command; the executable and its hash; commit and dirty of its checkout (null when unknown); size; monitor scale; Hyprland version; `firstVulkanDevice` with its driver and the multi-GPU caveat; and the stay-in-session rule. These all match the output. It doesn't mention `binaryReplacedSinceLaunch`, `cwd` or `commitOf` (D2). "The script names any process that escapes" is too broad (D1, see 2m). |
| 4a | `git -C ~/Projects/z-stack diff d9e2c69 d6780f8` | 6 files, +7/−7. Version `0.6.6-fork.2` becomes `0.6.6-fork.3` in marketplace.json, both plugin.json files and FORK.md. In both READMEs, `--audio-creator` now says ElevenLabs is "not bundled in this fork: `bird` gives the `claude mcp add` command on request". The plugin README's Layout row reads `(.mcp.json removed in this fork; see FORK.md)`. `bird/SKILL.md:216` does give that command. |
| 4b | `diff -r ~/.claude/plugins/cache/z-stack/z-stack/0.6.6-fork.3 ~/Projects/z-stack/plugins/z-stack`; `installed_plugins.json` | Identical except the runtime `.in_use` marker. The install records version `0.6.6-fork.3`, `gitCommitSha d6780f88…`. |
| 4c | `git diff --quiet upstream/main d6780f8 --` for `plugins/z-stack/skills/game-audit`, `plugins/z-stack/skills/bird` and `LICENSE` | Exit 0 for each: unchanged from upstream `943dc27`. |
| 4d | The `d9e2c69..d6780f8` diff searched for addresses, tokens, secrets and home paths | Nothing private in the diff. As before, the commit's author is the owner's personal address (Z1's S4, the owner's decision). The README section "Connect optional … via MCP (Claude Code, `z-stack`, …)" is unchanged upstream text about optional setup. |
| 5a | `python3 -I coverage.py GLOSSARY.md` | `127 of 127 glossary terms named in an audit item`, exit 0. |
| 5b | Scratch vocabulary mutations | `Geometry` removed from the umbrella item: `missing: Geometry`, exit 1. The same for `Traversal` and for `Asset`. Umbrella line deleted: all three missing. `Prefab /` removed (so it survives only inside "Prefab Instance"): `missing: Prefab`. `Navigation Graph /` removed: `missing: Navigation Graph`. Head reverted to `Transactions`: `missing: Transaction`. `b08efb7`'s vocabulary: 123 of 127, missing exactly Geometry, Traversal, Asset and Transaction. |
| 5c | The umbrella item and "Transaction" against GLOSSARY.md | `**Geometry**` (l. 178), `**Traversal**` (l. 211), `**Asset**` (l. 339) and `**Transaction**` (l. 437) are glossary terms with those exact spellings. The specific items exist: Render / Collision Geometry and Structural dimensions; the Traversal section with Topological / Physical Traversal Validity / Runtime Permission; Asset Workshop and Asset Definition. The item description is unchanged apart from the singular head. The umbrella bullet comes before the first `##` section (D4). |
| 5d | SKILL.md §1 | Now says the script "must report every glossary term as named in an audit item", which matches the output. |
| 6a | Relative-link checker (files and `#anchors`) over SKILL.md, vocabulary.md, z-stack.md, MANAGER-HANDOFF.md, WORKFLOW.md, Z1-resolution.md, Z1c-reinspection.md and the brief | 84 links. The only broken one was the resolution's link to `Z1d-reinspection.md`, which this report now satisfies. `#z1c-findings` resolves. |
| 6b | Recorded revisions | WORKFLOW.md has `d6780f8`, version `0.6.6-fork.3`. MANAGER-HANDOFF §3 has `0.6.6-fork.3`. `grep` finds no `0.6.6-fork.2` or `111cf06` outside `docs/reviews/`. |
| 6c | `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline`, with the brief's `CARGO_HOME`/`RUSTUP_HOME` and a scratch target | Exit 0. 10 + 11 + 4 + 1 + 10 + 4 + 4 + 12 + 0 = **56 passed**, 0 failed. |
| 7a | PR #23, via `gh pr view 23` and the rendered `body_html` | It is an open draft. Base is `master`, head `zstack/engineering-workflow` = `11c51029…`, the same as `git ls-remote`. The body records Z-Stack `d6780f8` (0.6.6-fork.3) and skills `45a90e7`, both matching WORKFLOW.md. The test plan says "a launcher that escapes its session (`setsid -f`) is named by PID" (true on failure, see 2e/2f) and "records its own checkout's commit" (2j). The Z1c line says "2 Low and 3 suggestions corrected", and "Final reinspection (Z1d)" is unchecked. The five review links render as `../blob/zstack/engineering-workflow/docs/reviews/…`, which resolve against `/pull/23` to the branch's blob URLs. All four files exist at `11c5102`, and `#z1c-findings` exists. `cargo test at 4c0d09f` refers to an ancestor of the head, and no `.rs` or Cargo file changed since then (6c re-ran at the head). `4ec1c29` and `37d22d1` are ancestors of the head. |

## Resolution of the Z1c findings

| ID | Z1c severity | Status | Evidence |
|---|---|---|---|
| C1 (completes N1) | Low | **Resolved.** | 2e–2g. With nothing running, `setsid -f` names the new orphan. With older probes running, it names only the new one, on both the early-exit and the 30 s paths. A clean failure takes 5 s longer and prints no warning (2h). Successful runs aren't slowed (2i). The doc wording is broader than the behavior (D1). |
| C2 | Low | **Resolved.** | 2j–2l. A deleted or replaced binary keeps its original hash, and the flag reports the change. The checkout is still the binary's, and when that directory is gone `commit` is null instead of the cwd's. 2b–2d show the normal and wrapper cases are unchanged. |
| C3 | Suggestion | **Resolved.** | 3a. The executable and checkout fields, `firstVulkanDevice`, the multi-GPU caveat and the stay-in-session rule are documented. The new flag isn't (D2). |
| C4 | Suggestion | **Resolved.** | 4a–4d. Both READMEs and FORK.md agree, the version is bumped, the installed cache equals the fork, and `game-audit`, `bird` and `LICENSE` equal upstream. |
| C5 | Suggestion | **Resolved.** | 5a–5d. Whole-phrase matching outside longer terms catches the Geometry, Prefab and plural cases that the old substring test passed. SKILL.md matches the output. |

## New findings

### D1 · Low · The capture doc says every escaping process is named, but only failures report one

- **Location:**
  - `docs/agents/z-stack.md:51`: "the command must stay in the session it starts, and the script names any process that escapes".
  - `tools/capture-native.sh:8-10`: "can't be matched or cleaned up, and the script says so".
  - `escaped` is called only at `:125` and `:128`.
- **Evidence:** `-- sh -c "setsid -f sleep 377; exec <bin>"` captured successfully (exit 0, PNG `cd08a585…`) with no warning. `sleep 377` was still running afterwards (2m). `escaped` only runs when no window appears, and it only looks for windows with the title. A daemon, helper or second instance that leaves the session during a successful capture is neither named nor cleaned up.
- **Why it matters:** agents read z-stack.md rather than the script. "Names any process that escapes" invites them to treat a silent success as proof that nothing leaked. Repeated captures could then pile up background processes that hold GPU or ports. The documented use, the built binary, is unaffected, so this is Low.
- **Recommended correction:** narrow both texts. For example: "When the capture fails because the command left its session, the script names any process that opened a window with the title outside it. Other escaped processes are not detected." Detecting every escapee generically would need cgroups or `PR_SET_CHILD_SUBREAPER`, so don't add that here.
- **Regression check:** none needed for a wording change. Optionally keep 2m as a documented-limitation example.

### D2 · Suggestion · The doc doesn't explain `binaryReplacedSinceLaunch`

- **Location:** `docs/agents/z-stack.md:51`.
- **Evidence:** in 2k the file was replaced during the wait. The sidecar correctly hashed the running image but still reported `commit 4ec1c29a…, dirty false`. Those describe the checkout at capture time. If a rebuild in that checkout followed a new commit or an edit, they would describe the new code, not the running image. The sidecar marks this with `binaryReplacedSinceLaunch: true`, but the doc never mentions the field, or `cwd` and `commitOf`.
- **Recommended correction:** add one sentence. When `binaryReplacedSinceLaunch` is true, `binarySHA256` still identifies the running image, but `commit` and `dirty` may not, so recapture. List `commitOf` and `cwd` beside the other fields.

### D3 · Suggestion · The sidecar loads the whole executable into memory to hash it

- **Location:** `tools/capture-native.sh:159`, `hashlib.sha256(open(exe, "rb").read())`.
- **Evidence:** the debug probe is 1.8 GB. Hashing it this way took 1.83 s with a peak RSS of 1775 MiB (2n), while the app is still running. The behavior dates from before Z1c, but `156708b` rewrote this line.
- **Recommended correction:** stream the file in chunks. Use `hashlib.file_digest(f, "sha256")` on Python 3.11+, or a 1 MiB read loop.

### D4 · Suggestion · The umbrella item has no section and no pointer to the items it relies on

- **Location:** `.claude/skills/bdm-editor-audit/references/vocabulary.md:5`; SKILL.md §3, "one `##` heading per vocabulary section, one row per checklist item".
- **Evidence:**
  - The bullet comes before the first `##` heading (5c). A full run "enumerates all" items, so an auditor can't tell whether it needs its own row or which section it belongs to.
  - Its description, "audited through the specific items in the sections below", doesn't say which items. Adding a term to this list therefore satisfies `coverage.py` without tying the term to any graded item.
- **Recommended correction:** name the covering items, for example "Geometry → Render / Collision Geometry, Structural dimensions; Traversal → Topological / Physical Traversal Validity / Runtime Permission; Asset → Asset Workshop, Asset Definition". Also state that the line is a coverage note and gets no row. Alternatively, move each umbrella term into the head of the item that covers it.

## Other observations (no action required by this review)

- **A failure without an escape now takes about 5 s instead of about 0.1 s,** and prints no message that nothing escaped (2h). That is the cost of C1's poll and acceptable. Saying "no new window appeared" would make the wait less puzzling.
- **`escaped` reports a window whose pid can't be queried** (`OSError` → reported), and it doesn't deduplicate pids that own several windows. Neither occurred in these runs.
- **A same-titled window from an unrelated launch in the same 5 s would be named.** The message states facts and doesn't claim that the command started it. This is hypothetical, and I didn't test it.

## Confirmed defects, hypotheses and preferences

- **Confirmed by execution:** D1 (2m) and D3 (2n). D2's behavior (2k) is correct; the gap is in the doc.
- **Confirmed by reading:** D1 (doc text); D2; D4.
- **Hypotheses:** the unrelated-window case and Hyprland address reuse after the snapshot. I tested neither.
- **Preferences:** D2–D4.

## Unavailable evidence and limits

- **Visual inspection:** I didn't open the captured PNGs. All nine successful captures hashed `cd08a585…`, the PR evidence hash that Z1 and Z1b inspected visually.
- **Other PID namespaces (flatpak):** not tested, and neither were D-Bus or single-instance handoffs.
- **Real cargo rebuild:** I simulated replacement with `mv` over the path, the same rename-over mechanism cargo uses, not an actual rebuild.
- **Multi-GPU and old Hyprland:** not re-tested, because these commits don't touch them.
- **Interrupts:** SIGINT and SIGTERM cleanup weren't re-run, because `cleanup` and the trap are unchanged.
- **Not re-run:** checks outside the brief: `tally.py`, `evidence.py`, the skills fork and the evidence branch.

## Recoverable checkpoint

This reinspection covers BDRPG `156708b` (checkout `11c5102`, which adds only the brief) and Z-Stack fork `d6780f8`, with the installed `0.6.6-fork.3` plugin identical to the fork's `plugins/z-stack`. The report is uncommitted in the review worktree `t3/z1d-reinspection-review`. The scratch builds, the temporary `4ec1c29` worktree and the copied binary are deleted. No probe or leaked process is left running.
