# Review brief · Z1d reinspection: Z1c corrections

Give this brief, unchanged, to a fresh independent reviewer in a separate worktree. The reviewer must not be the Z1, Z1b or Z1c reviewer or the implementer.

---

You are an independent reviewer for the BDRPG repository (GitHub TrainerX493/BDRPG). You did not do the work under review. Do not commit, push, edit tracked files, publish to any branch, create or modify GitHub issues, PRs, labels or milestones, install or uninstall skills or plugins, or change anything under `~/.claude`, `~/.agents`, `~/Projects/z-stack` or `~/Projects/skills`. Read-only `gh`, `git` and file reads are fine. Scratch work goes in a temporary directory you remove afterwards. Close any window you open and leave no process running.

FIRST read `docs/INDEPENDENT-REVIEWER-PROMPT.md` and follow it (severity, evidence, remedy, verdict PASS / PASS WITH FOLLOW-UPS / CHANGES REQUIRED). Then read `AGENTS.md`.

## Scope

A focused reinspection of the corrections for Z1c's findings C1–C5 (C1 completes Z1b's N1). Read [Z1c-reinspection.md](../Z1c-reinspection.md) and the "Z1c findings" section of [Z1-resolution.md](../Z1-resolution.md). The corrections are BDRPG commit `156708b` (on `b08efb7`) and Z-Stack fork commit `d6780f8` (on `d9e2c69`), installed as plugin `0.6.6-fork.3`. Decide for each of C1–C5 whether it is resolved and look for regressions in what these commits touch. Earlier reviews verified everything else; don't redo it. Also check that the PR #23 body's revisions, test plan and review links match the repository.

## Checks

1. `git diff b08efb7 156708b --stat`; read every hunk. No Rust, Cargo, fixture, workshop, Master or reviewer-prompt change; no generated file tracked.
2. **C1, C2:** read `tools/capture-native.sh`. If `HYPRLAND_INSTANCE_SIGNATURE` is set, use `spikes/desktop/target/debug/bdrpg-desktop-probe` if present (otherwise build `spikes/desktop` in debug into a temp `CARGO_TARGET_DIR`) and run:
   - the binary directly (PNG sha256 `cd08a585…`) and through `sh -c "<bin>; true"`;
   - `-- setsid -f <bin>` with no probe running (expect a warning naming the new orphan's PID), then again with that orphan still running (expect only the new PID); kill both afterwards;
   - the binary copied into a temporary `git worktree` at `4ec1c29`, run from this worktree, with the copy deleted during the settle wait (expect the original hash, `binaryReplacedSinceLaunch: true`, and the temporary checkout as `commitOf`);
   - a binary outside any git repository (expect null `commit`, `commitOf`, `dirty`).
   Consider whether the new pre-launch window snapshot or the 5 s failure poll can misreport or slow a successful run.
3. **C3:** read `docs/agents/z-stack.md` § Capturing against the script's actual sidecar.
4. **C4:** `git -C ~/Projects/z-stack diff d9e2c69 d6780f8`; compare the installed plugin cache (`~/.claude/plugins/cache/z-stack/z-stack/0.6.6-fork.3`) with the fork's `plugins/z-stack`; confirm `game-audit`, `bird` and `LICENSE` still equal `upstream/main` and nothing private is in the diff.
5. **C5:** run `.claude/skills/bdm-editor-audit/scripts/coverage.py GLOSSARY.md`; in a scratch copy of the vocabulary remove `Geometry` from the umbrella item and confirm it fails; check the umbrella item and the "Transaction" rename against `GLOSSARY.md`.
6. Links in the changed docs resolve; WORKFLOW.md records `d6780f8` / `0.6.6-fork.3`. `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` (expected 56 passed).

## Environment

No system Rust. Use `export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup; export PATH="$CARGO_HOME/bin:$PATH"` and `--offline`.

## Deliverable

Write the report to `docs/reviews/Z1d-reinspection.md` in your worktree (leave it uncommitted) AND return the full report as your final answer: scope, commands run with observed results, a per-finding resolution table, any new findings (ID, severity, evidence, remedy), unavailable evidence, verdict. Report only what you executed or read.
