# Z1 · Independent review of the Z-Stack and engineering-skill integration

- **Scope:** draft PR #23 (`zstack/engineering-workflow`), commits `37d22d1` and `7726600` on `master` `4ec1c29`. `7cad0d5` only adds the brief. Also in scope: the public forks `~/Projects/z-stack` (TrainerX493/z-stack, `main` `396d6f4` against `upstream/main` `943dc27`) and `~/Projects/skills` (TrainerX493/skills, `main` `8116156` against `upstream/main` `3e16bfa`), and their installed copies.
- **Reviewer role:** independent review agent, following `docs/reviews/briefs/Z1-zstack-integration.md` and `docs/INDEPENDENT-REVIEWER-PROMPT.md`. I did not implement any of this work. I read AGENTS.md and the Master Development Directive in full.
- **What I changed:** I edited no tracked file, committed and pushed nothing, and changed no GitHub state; all my `gh` calls were reads. Builds went to a separate `CARGO_TARGET_DIR` in the session scratchpad, which I deleted afterwards. This report is the only file I created in the worktree.
- **Side effects outside the worktree:**
  - I ran one `git fetch upstream` in `~/Projects/z-stack`. It printed nothing, so no refs changed, and `upstream/main` is still the recorded base `943dc27`.
  - The headless `claude -p` run in check 4 wrote its own session transcript under `~/.claude/projects`, as any session does.
  - Check 6 opened probe windows on the desktop. One of them was orphaned by the script (see M1), and I killed it.
- **Date:** 2026-12-06.

## Verdict

**PASS WITH FOLLOW-UPS.**

There are no Critical or High findings. Two Medium findings need correction, or a written reason for deferring them. Seven Low findings and four Suggestions are recorded.

The integration does what the owner asked:

- **Forks:** both are public forks with their licenses, history and attribution intact. Each `upstream` push URL is disabled, and each fork is ahead of upstream by its own commits only.
- **No private content:** neither fork's diff contains BDRPG content, paths or secrets.
- **Installation:** one `z-stack` marketplace, which points at the fork, and one plugin at the recorded commit. The 27 linked skills are byte-identical to the fork, and no duplicate skill names appear.
- **Unchanged upstream skills:** `game-audit` and `bird` are byte-identical to upstream.
- **Hooks:** every engineering-skill hook is dormant without `docs/agents/z-stack.md`.
- **PR #23 evidence:**
  - The pinned evidence is byte-exact. The PNGs match `manifest.json`, and the raw samples in `metrics.json` reproduce the table.
  - Pinning preserves older evidence: `e7a34d3` and `69c480e` serve different manifests, and `c37867d` serves a different `metrics.md`.
  - I reproduced the native capture hash `cd08a585…` twice.
- **Test suite:** 56 tests pass with warnings denied.

The two Medium defects:

- **M1:** the native capture script orphans the app and fails misleadingly when launched through a wrapper such as `cargo run`.
- **M2:** the new audit vocabulary omits several requirements from the Master Directive and the glossary, so a "full" audit would skip them.

## Commands run and observed results

| # | Command / check | Observed result |
|---|---|---|
| 1a | `git diff --stat 4ec1c29 7726600` | 12 files, 437 insertions and 16 deletions. The files are 6 under `.claude/skills/bdm-editor-audit/`, `.gitignore` (+`/.evidence/`), `AGENTS.md` (+4), `docs/agents/z-stack.md` (new), `MANAGER-HANDOFF.md`, `WORKFLOW.md` and `tools/capture-native.sh` (new). |
| 1b | `git diff --name-only 4ec1c29 7726600 \| grep -Ei '\.rs$\|Cargo\|fixture\|workshop\|MASTER-DEV\|INDEPENDENT-REV'` | No match (exit 1). No Rust, Cargo, fixture or workshop file changed, and neither the Master nor the reviewer prompt changed. |
| 1c | `git diff 4ec1c29 7726600 -- AGENTS.md` | One hunk that only adds lines: a `### Evidence (Z-Stack)` heading and its pointer paragraph. The approved text is unchanged. |
| 2a | z-stack: `git remote -v`; `git log --oneline upstream/main..main`; `main..upstream/main` | `upstream` push URL is `DISABLED-never-push-upstream`. Ahead by one commit (`396d6f4`), behind by none. `origin/main` and GitHub `main` are both `396d6f4`. GitHub reports the repository PUBLIC, a fork of `duolahypercho/z-stack`. |
| 2b | z-stack: `git diff --stat upstream/main main` | 11 files, +113/−15: `marketplace.json`, `FORK.md`, `README.md`, both `plugin.json` files, `.mcp.json` deleted, the `evidence`, `pr-evidence` and `ui-demo` SKILL.md files, `publish.py` and `section.py`. |
| 2c | z-stack: `git diff --quiet upstream/main main -- <path>` | `plugins/z-stack/skills/game-audit`, `plugins/z-stack/skills/bird` and `LICENSE` are all identical. |
| 2d | skills: same remote and log checks | `upstream` push is disabled. Ahead by `2d2563a` (the hooks) and `8116156` (FORK.md only; `git diff 2d2563a 8116156 -- skills docs` is empty). Behind by none. `upstream/main` equals `git ls-remote upstream` (`3e16bfa`). The repository is PUBLIC, a fork of `mattpocock/skills`. |
| 2e | skills: `git diff --stat upstream/main main` | 15 files, +110/−0: `FORK.md`, 7 `docs/engineering/*.md` FAQ entries and 7 hooked SKILL.md files. No other skill was touched. `LICENSE` is identical. |
| 2f | Both diffs grepped for `bdrpg\|bendy\|porymap\|trainerx493\|/home/\|<email>\|api_key\|token\|secret\|password\|ghp_\|sk-` | Only the fork's own name in install commands (`TrainerX493/z-stack`, `TrainerX493/skills`) and the word "token" in unchanged upstream prose. No BDRPG content, home paths, email addresses or secrets. (See S4 on commit metadata.) |
| 3a | `claude plugin list`; `claude plugin marketplace list` | One user plugin, `z-stack@z-stack` 0.6.6-fork.1, enabled. Marketplaces: the two built-in ones plus `z-stack`, whose source is `GitHub (TrainerX493/z-stack)`. No upstream z-stack marketplace. `installed_plugins.json` records `gitCommitSha 396d6f4…`. |
| 3b | `diff -r ~/.claude/plugins/cache/z-stack/z-stack/0.6.6-fork.1 ~/Projects/z-stack/plugins/z-stack` | Identical except the runtime marker `.in_use`. |
| 3c | `ls -la ~/.claude/skills` | 27 links into `../../.agents/skills/` plus 7 `omarchy*` system links. `synced/` holds only claude.ai skills (docx, pdf …), with no name collisions. |
| 3d | `diff -r ~/.agents/skills/<s> ~/Projects/skills/skills/*/<s>` for every linked skill | All 27 are identical, including the seven hooked skills `pr`, `to-spec`, `to-tickets`, `implement`, `implement-spec`, `code-review` and `prototype`. |
| 3e | `~/.local/state/skills/.skill-lock.json` | All 27 have `source: TrainerX493/skills`, `commit: 2d2563a8…`. `find-skills` (from vercel-labs) and `gba-coding` sit in `~/.agents/skills` but are not linked; they predate this work and are out of scope. |
| 3f | `claude mcp list` | Only `claude.ai Claude Docs`. No z-stack or ElevenLabs server. |
| 4 | `claude -p "List the names of the skills you have." --output-format stream-json --verbose --max-turns 1` in this worktree; read the `init` event | Exit 0. 75 skills, with no duplicate names. `bdm-editor-audit`, `z-stack:ui-demo`, `z-stack:evidence`, `z-stack:pr-evidence`, `z-stack:game-audit` and `z-stack:bird` all appear in both `skills` and `slash_commands`. |
| 5a | Read every `bdm-editor-audit` file. Compared it with `~/Projects/z-stack/plugins/z-stack/skills/game-audit` and its installed copy. | The skill is separate, with its own SKILL.md, vocabulary, auditor brief, plan template and a new `tally.py` (6 columns plus expectation, against game-audit's 4). It attributes its source and ships the MIT license. Installed `game-audit` is identical to the fork's, which is identical to upstream's. |
| 5b | `tally.py ok.md --json` on a scratch plan with NOW, LATER, EXCLUDED and UNSET rows, `PARTIAL + bug`, `HAVE (off)` and an escaped pipe | Exit 0. Counts are correct (NOW: HAVE 1, PARTIAL 1, bugs 1; LATER: MISSING 1; EXCLUDED: N/A 1; UNSET: HAVE 1; total 5). |
| 5c | `tally.py --write`, run twice | The sha256 is the same after both runs (`a133b37f…`), so the rewrite is idempotent. |
| 5d | Rejection cases | Each of these is rejected with a line-numbered `tally.py: error`, exit 2: `N/A`+`NOW`, `HAVE`+`EXCLUDED`, `HAVE + bug`, `N/A + bug`, an unknown expectation, seven columns, an empty milestone and evidence, and no rows. Two edge cases misbehave (L6). |
| 5e | Vocabulary terms grepped against `GLOSSARY.md` and the Master | Terms present use the glossary's capitalization. Phase hints match `docs/ROADMAP.md` (P2 shell, P3 first person, P4 directional, P5–P9). The plan template is titled "not a competing roadmap" and points to existing issues. Gaps: M2. |
| 6a | Read `tools/capture-native.sh` | See M1, L1 and L2. |
| 6b | `echo $HYPRLAND_INSTANCE_SIGNATURE` (set); `hyprctl version` (0.57.2); built `spikes/desktop` (debug, scratch target, 2 min 57 s); ran `tools/capture-native.sh <scratch>/capN.png bdrpg-desktop-probe 3 -- <binary>` twice | Both runs exit 0 with JSON sidecars, size `1280x720`, monitorScale 1. Both PNGs have sha256 `cd08a585b97ef9f38226a9efb6cb0f0ef2de2e748f6e52396efa03efebbb4c5d`, the same as the PR evidence. No probe process was left. |
| 6c | Failure probes | Too few arguments: usage, exit 2. `-- false`: "the app exited before opening a window", exit 1. `HYPRLAND_INSTANCE_SIGNATURE` unset: a Python `JSONDecodeError` traceback, exit 1, with no orphan (L1). `-- sh -c "$BIN; true"`: "no window titled … within 30 s" after 31.7 s, exit 1, **and the probe window kept running as PID 563459** (M1). I killed it. |
| 7a | `gh pr view 23 --json body` | A draft PR with Summary, Test plan, Evidence and Merge Danger, references to #20, #21 and #22, and a "Not shown" paragraph. The images are pinned to `69c480e…`, with a "Browse pinned evidence files" fallback. Two unchecked boxes are honest: image render for a signed-in viewer, and independent review. No placeholder evidence. |
| 7b | `gh api …/git/trees/69c480e…?recursive=1`, then each file fetched with `Accept: application/vnd.github.raw` | 14 files. Before and after PNGs are 1280×720, and both have sha256 `cd08a585…`, matching `beforeSHA256`/`afterSHA256` in `manifest.json` (`identical: true`, `changedPercent: 0.0`). I looked at the before PNG: the egui "BDRPG desktop probe" panel with "Clicks: 0". The diff PNG is the dimmed frame with no highlighted pixels. No file contains a home path or email. |
| 7c | `metrics.json` raw samples against the table | Five samples per side for each metric. Medians and ranges reproduce the table exactly: fill 1665→1667 (1643–2114 → 1574–1736), evict 1496→1485 (1414–2813 → 1456–1509), RSS 5808→5808 KiB. Chart labels match (`1,665 · n=5`, `1,667 · n=5`, `+0.1%`). Commands are recorded. |
| 7d | Preservation: `manifest.json` and `metrics.md` fetched at `e7a34d3`, `c37867d`, `cc96fd0` and `69c480e` | `e7a34d3` and `69c480e` serve different manifests (the `note` and `createdAt` differ). `c37867d`'s `metrics.md` alone has the extra "Republish test" line. The evidence branch is linear (`e7a34d3` is an orphan root, followed by 3 single-parent commits), with no force-push. |
| 7e | `cargo build --release --locked --offline --example history_cost`, then 6 runs of `history_cost 32` | Runs 2–6: `fill50_us` 1872, 2043, 1929, 1831, 1775 (median 1872); `evict50_us` 3695, 1695, 1746, 1547, 1624 (median 1695); `evict_rss_delta_kib` 5808, 5820, 5808, 5808, 5808. The timings are the same order of magnitude but about 12% higher than the PR's medians, which is consistent with a machine also building and running a GUI. RSS matches exactly. |
| 8 | Read every `<!-- fork: … -->` block (7 in skills, 3 in z-stack) | Each engineering-skill hook opens with "When the repository has `docs/agents/z-stack.md`". Each sits in the host skill's flow (`pr`: inside the Evidence slot, before Merge Danger; `to-spec`: before the template; and so on). None allows placeholder evidence: `pr` requires real results or a named, reasoned gap, and `implement-spec` says "a draft PR … carries no placeholder evidence". Three z-stack changes sit outside the markers and apply everywhere (L3). |
| 9a | Python link checker over AGENTS.md, `docs/agents/z-stack.md`, WORKFLOW.md, MANAGER-HANDOFF.md and the skill's `*.md`, including `#anchors` | 81 relative links checked, 0 bad. `examples/history_cost.rs` (quoted as code) exists. |
| 9b | Revisions | WORKFLOW gives `2d2563a` (skills) and `396d6f4` / `0.6.6-fork.1` (z-stack). These match the lock file, `installed_plugins.json` and GitHub. The skills fork head `8116156` differs from `2d2563a` only in FORK.md. |
| 9c | `disable-model-invocation` in every installed SKILL.md | The 16 skills set to `true` are exactly WORKFLOW's "only when a person types them" list. The 11 left unset are exactly its "automatically" list. The z-stack skills and `bdm-editor-audit` set no flag, so all of them can be invoked by the model (L5). |
| 9d | Update commands | `claude plugin marketplace update [name]` and `claude plugin update <plugin>` match `--help`. For `npx skills add … -g -a … --skill …` and `npx skills update`, the flags match the `skills@1.10.1` README (`npm view`). I did not run the CLI (see Unavailable evidence). |
| 10 | `git status --short` in `~/Projects/agbcc` and `~/Projects/LimbusMusic`; `find ~/Projects -maxdepth 4 -path '*/docs/agents/z-stack.md'` | Both repositories are clean, with no `docs/agents/z-stack.md` and no `.claude/skills`. The only policy file is in BDRPG. |
| 11 | `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` (rustc 1.100.1, scratch target) | Exit 0. 10 + 11 + 4 + 1 + 10 + 4 + 4 + 12 + 0 = **56 passed**, 0 failed. |
| — | Issues #20, #21 and #22; `gh pr list`; remote branches | All three are open. #22 is natively blocked by #21. #21 and #22 are `needs-triage` with no milestone; #20 is in P1. The only PRs are #19 (merged) and #23. The remote branches are `master`, `checkpoint/…`, `stabilize/…`, `z-stack-evidence` and `zstack/engineering-workflow`, so no P2 work has started. |

## Acceptance criteria

| # | Criterion | Result |
|---|---|---|
| 1 | Forks, licenses, upstream remotes, no private material, supported installation, revisions and update steps recorded | **Met.** See L4 on the Antigravity manifest wording and S4 on commit metadata. |
| 2 | `ui-demo`, `evidence` and `pr-evidence` stay general, with BDRPG behavior coming from configuration | **Met.** The fork sections are generic, and the BDRPG specifics (window sizes, scenarios, Map List/Outliner, capture tool) live in `docs/agents/z-stack.md`. Pinned publishing and preservation were tested and the bytes verified. In-browser rendering was not verified by me (see Unavailable evidence). |
| 3 | `bdm-editor-audit` is separate, milestone-aware, never treats game systems as defects, and creates no competing roadmap | **Met with M2.** `game-audit` is unchanged, and `bird` is unchanged with no provider configured. |
| 4 | Engineering-skill hooks are opt-in, keep the `pr` template and allow no placeholder evidence | **Met.** S1 notes a redundant call. |
| 5 | BDRPG configuration, the nine-step workflow, invocation modes, and the Master and reviewer policy preserved | **Met.** |
| 6 | Follow-up issues exist and P2 has not started | **Met.** |

## Findings

### M1 · Medium · `tools/capture-native.sh` leaves the app running and misreports when launched through a wrapper

- **Location:** `tools/capture-native.sh:26-37` (`"$@" &`, `app=$!`, `w["pid"] == int(os.environ["APP"])`) and `:28` (`cleanup` kills only `$app`).
- **Evidence:** the script only accepts a window whose PID equals the direct child's PID.
  - I ran `tools/capture-native.sh <out> bdrpg-desktop-probe 1 -- sh -c "<probe>; true"`. The probe window opened, but the script waited 31.7 s, printed `error: no window titled 'bdrpg-desktop-probe' within 30 s` and exited 1.
  - `cleanup` then killed only `sh`. The probe kept running as PID 563459 until I killed it.
- **Why it matters:**
  - Any launcher has the same effect, including the most natural one, `cargo run --manifest-path spikes/desktop/Cargo.toml`, as well as `env`, `xvfb-run` and shell scripts.
  - `docs/agents/z-stack.md` documents the argument as `-- <command>`, and the header says `<command...>`. Neither says the command must be the window-owning binary.
  - This is the policy's only native capture route. Agents following it will get a false "no window" diagnosis and will leave GUI processes running on the owner's desktop, one per attempt.
- **Recommended correction:** start the command in its own process group (`setsid` or `set -m`). Accept a window whose PID is the child or one of its descendants, or match on title alone after the launch. Kill the whole group in `cleanup` (`kill -- -"$pgid"`). Also document "pass the built binary, not `cargo run`" in the header and in z-stack.md.
- **Regression check:** capture through `-- sh -c "$BIN; true"`. Assert that it either succeeds or fails with a clear message, and that `pgrep -f "$BIN"` finds nothing afterwards.

### M2 · Medium · The audit vocabulary omits several Master requirements and glossary terms, so a "full" audit silently skips them

- **Location:** `.claude/skills/bdm-editor-audit/references/vocabulary.md`.
- **Evidence:** `references/vocabulary.md:3` says to "enumerate all for a full run", and `SKILL.md:31` requires "one row per checklist item". A case-insensitive grep of the vocabulary finds 0 matches for each of these:
  - Nominal Heading and Geometric Direction (Master §4: "Distinguish the actual geometric direction from the nominal compass direction"; AGENTS.md: "Nominal compass labels do not determine geometric endpoints").
  - Cartography and Cartographic Discovery (Master §5 and §13).
  - Guided Corner (Master §6).
  - Detail Placement (Master §7: individual, line, scatter and patterned placement).
  - Map Connection and Physical Alignment (Master §12).
  - Doorway, as distinct from Door (a glossary-flagged ambiguity).
  - Spatial Diagnostic, Authored Override, Generated Link and Authored Link, Map Instance, Camera Heading and Floor Group.
- **Why it matters:** the skill's purpose is to grade BDRPG against the Master and the glossary. Because the tally counts only the rows written, a full audit would report complete coverage while never grading these requirements. The heading distinction in particular is a top-level AGENTS.md rule.
- **Recommended correction:** add items for these requirements, with the roadmap phase for each (for example Nominal Heading and Geometric Direction under Structure at P4, Cartography under Assets at P5/P8, and Guided Corner under Traversal). Alternatively, state in SKILL.md §1 that a full run also walks Master §4–§14 and the glossary headings for anything the vocabulary lacks.
- **Regression check:** a scripted check that every `**Term**:` in `GLOSSARY.md` either appears in `vocabulary.md` or is on an explicit "not audited" list.

### L1 · Low · `capture-native.sh` gives a Python traceback outside Hyprland

- **Location:** `tools/capture-native.sh:22-24` and `:31-37`.
- **Evidence:** with `HYPRLAND_INSTANCE_SIGNATURE` unset, the run ended in `json.decoder.JSONDecodeError: Expecting value`, exit 1. Cleanup did work, and no orphan was left.
- **Why it matters:** the script fails closed, but the message doesn't name the cause. The header says Hyprland is required, but the script never checks.
- **Recommended correction:** check `[ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ] && hyprctl version >/dev/null` up front, with "error: needs a Hyprland session". Also check that `window()` returned something after the settle sleep, before calling `grim -T "$stable"`. If the app dies during `<wait-seconds>`, the script currently calls `grim -T ""` (found by reading the source, not executed).

### L2 · Low · The capture sidecar omits conditions that the policy requires

- **Location:** `tools/capture-native.sh:55-61`; `docs/agents/z-stack.md` § Capturing.
- **Evidence:**
  - The policy says to "Record for every capture: the before and after commit SHAs and whether the tree was dirty … renderer, GPU and driver", and claims the script "prints the conditions as JSON".
  - The sidecar records only the file, title, size, the command (`$*`, which loses argument quoting) and `monitors[0].scale`, which is the first monitor rather than the window's own.
  - In PR #23, `capture-before.json` and `capture-after.json` differ only in the file name. Both say `"command": "spikes/desktop/target/debug/bdrpg-desktop-probe"`, a relative path, so the sidecars can't show which build produced each side. That had to be recorded by hand in the manifest note.
  - The reply of `hyprctl dispatch` is discarded, so a failed float goes unnoticed. The resulting size is recorded, so it is detectable.
- **Recommended correction:** add `git rev-parse HEAD`, a dirty flag, `pwd`, the resolved absolute binary path and its sha256, and the scale of the window's own monitor. Check that the dispatch replies `ok`. #21 covers the long-term command, but this script is in use now.

### L3 · Low · z-stack FORK.md overstates "opt-in": some fork changes apply in every repository

- **Location:** `~/Projects/z-stack/FORK.md` ("Without that file, every skill behaves as upstream does"; "Each changed SKILL.md marks its fork section"); `plugins/z-stack/skills/evidence/SKILL.md`; `docs/development/WORKFLOW.md` § Sources.
- **Evidence:** these changes sit outside the markers and have no policy condition:
  - the new "A native Linux app" row in the evidence capture table;
  - the replacement of `git worktree remove --force` with a check-then-remove;
  - the `ui-demo` native-desktop bullets, which follow a condition sentence that governs only "read it before step 1";
  - the extra `publish.py` output lines;
  - the `.mcp.json` removal.

  WORKFLOW's "The fork hooks act only in repositories with `docs/agents/z-stack.md`" sits right after "Both forks…", so a reader can apply it to both forks.
- **Why it matters:** all of these are benign, general-purpose improvements, and requirement 2 is met. The written claim is still inaccurate, though, and a later maintainer merging upstream relies on FORK.md to know what diverges.
- **Recommended correction:** list the unconditional, project-neutral changes in FORK.md, and limit the WORKFLOW sentence to the engineering-skill hooks.

### L4 · Low · The Antigravity manifest still bundles ElevenLabs

- **Location:** `~/Projects/z-stack/plugins/z-stack/mcp_config.json` and the `description` in `plugins/z-stack/plugin.json`.
- **Evidence:**
  - `mcp_config.json` still declares `elevenlabs` (`https://api.elevenlabs.io/v1/mcp`).
  - `plugin.json` still advertises "ElevenLabs OAuth SFX".
  - FORK.md says "installing the plugin configures no external provider".
  - On this machine (Claude Code), `claude mcp list` shows no ElevenLabs, so the owner's requirement holds here.
- **Recommended correction:** qualify the FORK.md line ("in Claude Code"), or remove `mcp_config.json` and adjust the description as well.

### L5 · Low (hypothesis) · Model-invocable `game-audit` could be auto-selected in BDRPG

- **Location:** the `z-stack:game-audit` frontmatter, which has no `disable-model-invocation`; `docs/agents/z-stack.md` ("Not for BDRPG … Only on explicit request").
- **Evidence:** the init event lists `z-stack:game-audit` as available. Its description triggers on "audit my game" and "what is my game missing". The only BDRPG-side guard is text in z-stack.md, which an agent reads only after it has chosen to follow the evidence pointer. I did not reproduce a mis-selection.
- **Why it matters:** a game-audit run would grade BDRPG for combat and progression, which is exactly what requirement 3 forbids. `game-audit` must stay unchanged, so the guard has to come from the BDRPG side.
- **Recommended correction:** add "In BDRPG, use this instead of `z-stack:game-audit`" to the `bdm-editor-audit` description, or add one sentence to the AGENTS.md Evidence paragraph.

### L6 · Low · Two `tally.py` edge cases

- **Location:** `.claude/skills/bdm-editor-audit/scripts/tally.py:19`, `:72` and `:21-26`.
- **Evidence:**
  - (a) With `## Totals ` (trailing space), `tally()` stops at that line, which uses `strip`. `--write` then splits on the exact string `'\n## Totals\n'`, finds nothing, and appends a second Totals section. I observed 2 `## Totals` headings.
  - (b) A blank line doesn't end a table. A different table separated from an audit table only by a blank line is parsed as audit rows and fails with `line 5: expected six columns`.
- **Why it matters:** (a) is cosmetic and (b) fails loudly, so neither corrupts counts silently.
- **Recommended correction:** split with the same `^## Totals\s*$` rule that the break uses, and end the table at a blank line.

### L7 · Low · The minimum `grim` and Hyprland versions are asserted but not checked

- **Location:** `tools/capture-native.sh:12` ("Hyprland 0.57+ with grim 1.5+") and `:51` (the `hl.dsp.window.float(...)` dispatch syntax).
- **Evidence:** it works on 0.57.2 (6b). Nothing checks the versions, and on an older Hyprland the dispatch string would fail without notice because its reply is discarded.
- **Recommended correction:** fold this into the L1 preflight.

### S1 · Suggestion · `implement-spec` calls `pr-evidence` twice

`skills/engineering/implement-spec/SKILL.md` step 8 says to "call the Skill tool twice, for `pr` and for `z-stack:pr-evidence`". But the `pr` hook itself calls `z-stack:pr-evidence`. Calling only `pr` avoids a redundant second publish, and so a second evidence commit.

### S2 · Suggestion · Prefer `grim -T` for Hyprland in the generic evidence row

The fork's `evidence` table recommends `grim -g "<x>,<y> <w>x<h>"`, which also captures overlapping windows and notifications. BDRPG's own script uses `grim -T <stableId>` (window content only). Name `grim -T` as the Hyprland ≥ 0.57 route.

### S3 · Suggestion · Keep the discarded warm-up sample

The PR's command says "6 runs, first discarded", and `metrics.json` keeps 5. Keeping the warm-up value in a separate field makes the raw record complete.

### S4 · Suggestion (owner decision) · Personal email in public commit metadata

Both public forks' commits are authored with a personal email address rather than the GitHub noreply address. This is common and may be intended. If not, set `user.email` to the noreply address for future fork commits. Rewriting history isn't recommended.

## Confirmed defects, hypotheses and preferences

- **Confirmed by execution:** M1, L1, L6.
- **Confirmed by reading the source and docs:** M2, L2, L3, L4, L7.
- **Hypothesis:** L5.
- **Preferences:** S1–S4.

## Unavailable evidence

- **PR image rendering:** I couldn't confirm that the images render on PR #23 for a signed-in viewer, because I have no browser session. I verified the exact bytes through the API at the pinned commit instead. The PR's own test plan leaves this box unchecked.
- **The `skills` CLI was not executed.** `npx --no-install skills` reported the package missing, and I didn't install it. I checked the flags against the `skills@1.10.1` README only.
- **No unrelated-repository discovery run.** I didn't run `claude -p` in an unrelated repository. `bdm-editor-audit` is project-local under BDRPG's `.claude/skills`, and two other repositories have no `.claude/skills` and no policy file. The PR's claim about pokeculdcept is not re-verified.
- **PR test-plan items I did not re-run:** the `ui-demo` scaffold and the `evidence.py` 375 px render. The brief's checks don't include them.
- **History cost covers one side only.** I re-ran the current head and not the `4ec1c29` side, so this shows the range, not the before/after comparison.

## Recoverable checkpoint

The review covers PR #23 head `7cad0d5` (range `4ec1c29..7726600`), forks `396d6f4` and `8116156`, and evidence commit `69c480e`. This report is uncommitted in the review worktree. Scratch files are deleted.
