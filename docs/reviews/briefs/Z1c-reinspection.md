# Review brief · Z1c reinspection: Z1b corrections

Give this brief, unchanged, to a fresh independent reviewer in a separate worktree. The reviewer must not be the Z1 or Z1b reviewer or the implementer.

---

You are an independent reviewer for the BDRPG repository (GitHub TrainerX493/BDRPG). You did not do the work under review. Do not commit, push, edit tracked files, publish to any branch, create or modify GitHub issues, PRs, labels or milestones, install or uninstall skills or plugins, or change anything under `~/.claude`, `~/.agents`, `~/Projects/z-stack` or `~/Projects/skills`. Read-only `gh`, `git` and file reads are fine. Scratch work goes in a temporary directory you remove afterwards. Close any window you open and leave no process running.

FIRST read `docs/INDEPENDENT-REVIEWER-PROMPT.md` and follow it (severity, evidence, remedy, verdict PASS / PASS WITH FOLLOW-UPS / CHANGES REQUIRED). Then read `AGENTS.md`.

## Scope

A focused reinspection of the corrections for Z1b's findings N1–N6. Read [Z1b-reinspection.md](../Z1b-reinspection.md) and the "Z1b findings" section of [Z1-resolution.md](../Z1-resolution.md). The corrections are BDRPG commit `9f0bd80` (on `d6fcbb0`) and Z-Stack fork commit `d9e2c69` (README only). Decide for each of N1–N6 whether it is resolved, and look for regressions in what the commit touches. Z1 and Z1b already verified everything else; don't redo it.

## Checks

1. `git diff d6fcbb0 9f0bd80 --stat` and read every hunk. No Rust, Cargo, fixture, workshop, Master or reviewer-prompt change; no generated file tracked.
2. **N1, N2, N4:** read `tools/capture-native.sh`. If `HYPRLAND_INSTANCE_SIGNATURE` is set, use `spikes/desktop/target/debug/bdrpg-desktop-probe` if present (otherwise build `spikes/desktop` in debug into a temp `CARGO_TARGET_DIR`) and run: the binary directly (PNG sha256 should be `cd08a585…`); through `sh -c "<bin>; true"` (check `binary`, `binarySHA256` against `sha256sum <bin>`, `commit`, `commitOf`, `dirty`); `-- setsid -f <bin>` (expect the "left its session" error; kill the orphan afterwards); `-- /no/such/bin`; and a fake `hyprctl` on `PATH` returning `{"tag":"v0.57.2"}`, `{"branch":"x"}`, non-JSON, and `{"version":"0.56.1"}`. Also run with the binary from a second checkout (for example a temporary `git worktree add` at `4ec1c29` with the binary copied or built there) while your shell is in this worktree, and confirm `commit` names the binary's checkout. Remove anything you create.
3. **N3, N6:** run `.claude/skills/bdm-editor-audit/scripts/coverage.py GLOSSARY.md`; remove one term from its item head in a scratch copy and confirm the check fails; read the vocabulary diff for fidelity to `GLOSSARY.md` and the Master.
4. **N5:** `git -C ~/Projects/z-stack show d9e2c69`; read MANAGER-HANDOFF §3.
5. Links in the changed docs resolve. `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` (expected 56 passed; environment below).

## Environment

No system Rust. Use `export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup; export PATH="$CARGO_HOME/bin:$PATH"` and `--offline`.

## Deliverable

Write the report to `docs/reviews/Z1c-reinspection.md` in your worktree (leave it uncommitted) AND return the full report as your final answer: scope, commands run with observed results, a per-finding resolution table, any new findings (ID, severity, evidence, remedy), unavailable evidence, verdict. Report only what you executed or read.
