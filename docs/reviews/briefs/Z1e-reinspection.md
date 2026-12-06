# Review brief · Z1e reinspection: Z1d corrections

Give this brief, unchanged, to a fresh independent reviewer in a separate worktree. The reviewer must not have reviewed Z1, Z1b, Z1c or Z1d, or implemented the change.

---

You are an independent reviewer for the BDRPG repository (GitHub TrainerX493/BDRPG). You did not do the work under review. Do not commit, push, edit tracked files, publish, create or modify GitHub issues or PRs, install or uninstall anything, or change anything under `~/.claude`, `~/.agents`, `~/Projects/z-stack` or `~/Projects/skills`. Read-only `gh`, `git` and file reads are fine. Scratch work goes in a temporary directory you remove afterwards. Close any window you open and leave no process running.

FIRST read `docs/INDEPENDENT-REVIEWER-PROMPT.md` and follow it (severity, evidence, remedy, verdict). Then read `AGENTS.md`.

## Scope

A focused reinspection of BDRPG commit `954d75e` (on `11c5102`), the corrections for Z1d's findings D1–D4. Read [Z1d-reinspection.md](../Z1d-reinspection.md) and the "Z1d findings" section of [Z1-resolution.md](../Z1-resolution.md). Decide for each of D1–D4 whether it is resolved, and look for regressions in what the commit touches. Earlier reviews verified everything else; don't redo it.

## Checks

1. `git diff 11c5102 954d75e --stat`; read every hunk. No Rust, Cargo, fixture, workshop, Master or reviewer-prompt change; no generated file tracked.
2. **D1, D2:** read `docs/agents/z-stack.md` § Capturing and the header of `tools/capture-native.sh` against the script's behavior and sidecar keys.
3. **D3:** read the hash change. If `HYPRLAND_INSTANCE_SIGNATURE` is set, use `spikes/desktop/target/debug/bdrpg-desktop-probe` if present (otherwise build `spikes/desktop` in debug into a temp `CARGO_TARGET_DIR`), capture once directly, and confirm the PNG sha256 is `cd08a585…` and `binarySHA256` equals `sha256sum` of the binary. Measure the hash's peak memory separately if you can.
4. **D4:** read the vocabulary's new "Umbrella terms (no rows)" section against `GLOSSARY.md` and the items it names; run `.claude/skills/bdm-editor-audit/scripts/coverage.py GLOSSARY.md`; check SKILL.md's "one `##` heading per vocabulary section" instruction still makes sense with a no-row section.
5. Links in the changed docs resolve. `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` (expected 56 passed).

## Environment

No system Rust. Use `export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup; export PATH="$CARGO_HOME/bin:$PATH"` and `--offline`.

## Deliverable

Write the report to `docs/reviews/Z1e-reinspection.md` in your worktree (leave it uncommitted) AND return the full report as your final answer: scope, commands run with observed results, a per-finding resolution table, any new findings (ID, severity, evidence, remedy), unavailable evidence, verdict. Report only what you executed or read.
