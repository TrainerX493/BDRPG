# Review brief · Z1 review: Z-Stack and engineering-skill integration

Give this brief, unchanged, to a fresh independent reviewer in a separate worktree.

---

You are an independent reviewer for the BDRPG repository (GitHub TrainerX493/BDRPG). You did not do the work under review. Do not commit, push, edit tracked files, publish to any branch, create or modify GitHub issues, PRs, labels or milestones, install or uninstall skills or plugins, or change anything under `~/.claude`, `~/.agents`, `~/Projects/z-stack` or `~/Projects/skills`. Read-only `gh`, `git` and file reads are fine. Scratch work goes in a temporary directory you remove afterwards.

FIRST read `docs/INDEPENDENT-REVIEWER-PROMPT.md` and follow it (severity Critical/High/Medium/Low/Suggestion; evidence; remedy; verdict PASS / PASS WITH FOLLOW-UPS / CHANGES REQUIRED). Then read `AGENTS.md` and `docs/MASTER-DEVELOPMENT-DIRECTIVE.md` (authoritative).

## Scope

Draft PR #23 (`zstack/engineering-workflow`, commits `37d22d1` and `7726600` on `master` `4ec1c29`), plus two public forks it depends on:

- `~/Projects/z-stack`: fork TrainerX493/z-stack of duolahypercho/z-stack. Fork changes are `main` vs `upstream/main` (see its `FORK.md`). Installed as the Claude Code plugin `z-stack@z-stack`.
- `~/Projects/skills`: fork TrainerX493/skills of mattpocock/skills. Fork changes are `main` vs `upstream/main` (see its `FORK.md`). Installed with skills.sh into `~/.agents/skills`, linked from `~/.claude/skills`.

## The owner's requirements (acceptance criteria)

1. **Forks.** Z-Stack forked under the owner's account; the Matt skills fork reused or established. Licenses, attribution and history preserved; `upstream` remotes configured and never pushed to. No private BDRPG source, sensitive information or unpublished project material in either public fork. Installed through supported mechanisms, with no duplicate registrations or ambiguous marketplaces. Installed revisions and update procedures recorded.
2. **ui-demo, evidence, pr-evidence** stay general-purpose; BDRPG behavior comes from project configuration (`docs/agents/z-stack.md`).
   - ui-demo: native desktop apps (e.g. Bevy/egui, 2D map, 3D viewport), approved terminology, demos for unresolved choices, mobile-friendly reports, HTML mockups are not native evidence.
   - evidence: native Linux capture under equivalent conditions (SHAs, fixtures, window size, UI scale, camera presets, themes, simulation state, seeds, overlays); 2D/3D/navigation/collision evidence; recordings or traces for temporal behavior. Full capture infrastructure is out of scope and belongs in follow-up issues.
   - pr-evidence: before/after screenshots in PR bodies; charts from real repeated measurements with raw samples and commands; execution-based evidence for nonvisual changes; commit-pinned publishing so older review reports keep their exact evidence. Publishing tested, images verified in the private repo or an authenticated link fallback established. Nothing fabricated.
3. **`bdm-editor-audit`** (`.claude/skills/bdm-editor-audit/`): separate from `game-audit`, which stays unchanged. Its own instructions, vocabulary, auditor brief, plan template, milestone-aware tally and focused workflow. Audits BDRPG as an editor and spatial runtime, distinguishes NOW / LATER / EXCLUDED, never flags absent combat, inventory, quests or other game systems as defects, uses the glossary, ADRs, Master, audit register and issues, and creates no competing roadmap. `bird` preserved; no external asset provider configured.
4. **Engineering-skill hooks** in `to-spec`, `to-tickets`, `implement`, `implement-spec`, `code-review` and `pr` (plus `prototype`): `pr` keeps Summary / Evidence / Merge Danger, issue references, test plans and review links, with no placeholder evidence. Opt-in per repository. No unnecessary changes to other skills.
5. **BDRPG configuration:** `docs/agents/z-stack.md`; AGENTS.md, `docs/development/WORKFLOW.md` and `docs/development/MANAGER-HANDOFF.md` updated; which skills start automatically, by explicit command, or after owner approval documented; the Master and the reviewer policy preserved; the nine-step workflow (requirements/domain, interactive demo, spec and tickets, implementation and testing, before/after evidence, independent review, corrections with updated evidence and reinspection, PR with evidence, integration and documentation).
6. **Follow-up issues** for necessary infrastructure (#21, #22; #20 pre-existing). The next feature milestone (P2) is not started.

## Checks to run (report observed output)

1. `git diff --stat 4ec1c29 7726600`; confirm no Rust, Cargo, fixture, workshop or `docs/MASTER-DEVELOPMENT-DIRECTIVE.md` / `docs/INDEPENDENT-REVIEWER-PROMPT.md` change, and that the approved AGENTS.md text is unchanged apart from the added pointer (`git diff 4ec1c29 7726600 -- AGENTS.md`).
2. In each fork: `git log --oneline upstream/main..main`, `git diff --stat upstream/main main`, `git remote -v` (upstream push URL disabled), LICENSE present and unchanged. Grep both forks' diffs for `bdrpg`, `bendy`, `porymap`, `trainerx493` paths, `/home/`, email addresses and secrets. Confirm `plugins/z-stack/skills/game-audit` and `bird` are byte-identical to upstream.
3. Installation: `claude plugin list` and `claude plugin marketplace list` (one `z-stack` marketplace pointing at the fork); `ls -la ~/.claude/skills` (links into `~/.agents/skills`); `diff -r` between each installed hooked skill and the fork's `skills/` copy; `~/.local/state/skills/.skill-lock.json` source. `claude mcp list` shows no z-stack/ElevenLabs server.
4. Discovery: in this worktree run `claude -p "List the names of the skills you have." --output-format stream-json --verbose --max-turns 1` (or read the init event) and confirm `bdm-editor-audit`, `z-stack:ui-demo`, `z-stack:evidence`, `z-stack:pr-evidence`, `z-stack:game-audit` and `z-stack:bird` appear. If this can't run, mark it unavailable.
5. `bdm-editor-audit`: read every file; run `scripts/tally.py` on a small plan you write in scratch (including an N/A row without EXCLUDED, which must be rejected). Check terminology against `GLOSSARY.md` and that requirements are graded against the Master, ADRs, audit register and roadmap milestones rather than a new roadmap. Compare with `~/Projects/z-stack/plugins/z-stack/skills/game-audit` to confirm it is separate and game-audit is untouched.
6. `tools/capture-native.sh`: read it for failure handling (window not found, app exits early, non-Hyprland session, cleanup of the launched process, quoting). If a Wayland Hyprland session is available (`echo $HYPRLAND_INSTANCE_SIGNATURE`), build `spikes/desktop` (debug) and run it twice to a scratch path; compare sha256. Otherwise mark unavailable.
7. Evidence in PR #23: read the body (`gh pr view 23 --json body`). Fetch every image with `gh api -H "Accept: application/vnd.github.raw" "repos/TrainerX493/BDRPG/contents/<key>/<path>?ref=<sha>"` at the pinned evidence commit and check: the before/after PNGs match the sha256 in `manifest.json`; `metrics.json` holds raw samples matching the table; the measurement commands are reproducible. Confirm preservation: `e7a34d3` and `69c480e` serve different `manifest.json` notes while `c37867d` has a different `metrics.md`. Optionally rerun one side of `history_cost` (`cargo run --release --locked --offline --example history_cost -- 32`, a few runs) and say whether the numbers are in the same range.
8. Hooks: read each `<!-- fork: ... -->` block in both forks. Confirm each is dormant without `docs/agents/z-stack.md`, keeps the host skill's format, and introduces no placeholder-evidence path.
9. Docs: every relative link in AGENTS.md, `docs/agents/z-stack.md`, `docs/development/WORKFLOW.md`, `docs/development/MANAGER-HANDOFF.md` and the skill files resolves. Revisions in WORKFLOW.md match the forks and installed copies. The invocation lists match each skill's frontmatter (`disable-model-invocation`). Update commands are correct (`npx skills ... -a claude-code -a codex`, `claude plugin marketplace update`, `claude plugin update`).
10. Unrelated projects: pick another git repo under `~/Projects` and confirm none of the change touches it (its `git status` clean, no `docs/agents/z-stack.md`).
11. Workspace tests: `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` (expected 56 passed).

## Environment

No system Rust. Use `export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup; export PATH="$CARGO_HOME/bin:$PATH"` and `--offline`. Use a separate `CARGO_TARGET_DIR` in your temp directory if you build, and delete it afterwards.

## Deliverable

Write the report to `docs/reviews/Z1-zstack-integration.md` in your worktree (leave it uncommitted) AND return the full report as your final answer: scope, commands run with observed results, findings (ID, severity, evidence, remedy), unavailable evidence, verdict. Report only what you executed or read.
