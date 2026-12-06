# Review brief · Z1b reinspection: Z-Stack integration corrections

Give this brief, unchanged, to a fresh independent reviewer in a separate worktree. The reviewer must not be the Z1 reviewer or the implementer.

---

You are an independent reviewer for the BDRPG repository (GitHub TrainerX493/BDRPG). You did not do the work under review. Do not commit, push, edit tracked files, publish to any branch, create or modify GitHub issues, PRs, labels or milestones, install or uninstall skills or plugins, or change anything under `~/.claude`, `~/.agents`, `~/Projects/z-stack` or `~/Projects/skills`. Read-only `gh`, `git` and file reads are fine. Scratch work goes in a temporary directory you remove afterwards. Close any window you open and leave no process running.

FIRST read `docs/INDEPENDENT-REVIEWER-PROMPT.md` and follow it (severity, evidence, remedy, verdict PASS / PASS WITH FOLLOW-UPS / CHANGES REQUIRED). Then read `AGENTS.md`.

## Scope

Reinspect the corrections for review Z1. Read [Z1-zstack-integration.md](../Z1-zstack-integration.md) (the findings) and [Z1-resolution.md](../Z1-resolution.md) (the claimed resolutions). For each finding M1, M2, L1–L7 and S1–S3, decide whether it is resolved, partly resolved or not resolved, by running or reading the evidence yourself. Also look for regressions the corrections introduced.

Revisions:

- BDRPG `zstack/engineering-workflow`: corrections in `4c0d09f` and `4bfb307` on top of the Z1-reviewed `7cad0d5`. Your checkout's head adds only this brief.
- Z-Stack fork `~/Projects/z-stack` `main` = `111cf06` (Z1 reviewed `396d6f4`). Installed plugin `z-stack@z-stack` `0.6.6-fork.2`.
- Skills fork `~/Projects/skills` `main` = `45a90e7` (Z1 reviewed `8116156`). Installed through skills.sh.
- PR #23 body and evidence commit `042d4aba7c55ea7391a2b09620da198060fd26e0` on the `z-stack-evidence` branch.

## Checks

1. `git diff 7cad0d5 4bfb307 --stat` and read every change. Confirm no Rust, Cargo, fixture, workshop, Master or reviewer-prompt file changed and no generated file (for example `__pycache__`) is tracked.
2. **M1, L1, L2, L7:** read `tools/capture-native.sh`. If `HYPRLAND_INSTANCE_SIGNATURE` is set, build `spikes/desktop` (debug, separate `CARGO_TARGET_DIR` in your temp dir) or reuse `spikes/desktop/target/debug/bdrpg-desktop-probe` if present, then run: the binary directly twice (compare sha256); through `sh -c "<bin>; true"` (must succeed and leave no `bdrpg-desktop-p` process); through the same wrapper with a wrong title (must fail clearly and leave nothing); with `HYPRLAND_INSTANCE_SIGNATURE` unset; with a command that exits at once. Inspect the sidecar fields. Consider races (the `setsid` session check, a window closing during the wait) and quoting of unusual titles and arguments.
3. **M2:** run `.claude/skills/bdm-editor-audit/scripts/coverage.py GLOSSARY.md`; read the vocabulary changes against `GLOSSARY.md` and the Master sections they cite. Check that phases and descriptions are faithful (no new requirements, no competing roadmap) and that SKILL.md makes the coverage check part of a full run.
4. **L6:** test `tally.py` with a trailing-space `## Totals`, an unrelated table after a blank line, idempotent `--write`, and the existing rejections (N/A without EXCLUDED, HAVE with EXCLUDED, `+ bug` on HAVE or N/A, bad column count, no rows).
5. **L3, L4, S2, Pillow fix:** `git -C ~/Projects/z-stack diff 396d6f4 111cf06`. Confirm `FORK.md` is accurate, `game-audit`, `bird` and `LICENSE` are byte-identical to `upstream/main`, and nothing private (BDRPG, home paths, emails, secrets) is in the fork diff. Run `evidence.py` on a synthetic pair with a known number of changed pixels and with `-W error::DeprecationWarning`. Compare the installed plugin cache with the fork.
6. **S1:** `git -C ~/Projects/skills diff 8116156 45a90e7`; confirm the installed copies under `~/.claude/skills` match the fork and the lock file records one revision for the fork's skills.
7. **L5:** confirm the `bdm-editor-audit` description.
8. **S3 and PR evidence:** fetch `history-raw.md`, `metrics.json` and the PNGs at `042d4ab` with `gh api -H "Accept: application/vnd.github.raw" "repos/TrainerX493/BDRPG/contents/branch-zstack-engineering-workflow/<path>?ref=042d4aba7c55ea7391a2b09620da198060fd26e0"`. Check the raw runs match the charted samples, and that `e7a34d3` still serves its original files. Read the PR body: revisions, test plan and review links must match the repository state, with no placeholder evidence.
9. Docs: relative links in changed docs resolve; WORKFLOW.md and MANAGER-HANDOFF.md record `111cf06` / `0.6.6-fork.2` and `45a90e7`.
10. `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` (expected 56 passed).

## Environment

No system Rust. Use `export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup; export PATH="$CARGO_HOME/bin:$PATH"` and `--offline`.

## Deliverable

Write the report to `docs/reviews/Z1b-reinspection.md` in your worktree (leave it uncommitted) AND return the full report as your final answer: scope, commands run with observed results, a per-finding resolution table, any new findings (ID, severity, evidence, remedy), unavailable evidence, verdict. Report only what you executed or read.
