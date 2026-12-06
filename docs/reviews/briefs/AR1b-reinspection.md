# Review brief · AR1b reinspection: collision corrections

Give this brief, unchanged, to a fresh independent reviewer in a separate worktree. The first run was interrupted by an API usage limit on 2026-12-06 before it produced a report.

**Relaunch note:** the probe files under `/tmp/claude-1000/...` live in a session scratchpad and may have been cleared. If they are missing, write your own differential probe: build `4578f0c` and `a5fe3ae` separately and compare the `Debug` output of `compile()` and every `try_follow` result over seeded random maps. Include stacked levels, long stairs, non-default `Dimensions`, custom surfaces and runs refused by the riser budget.

---

You are an independent reinspector for the BDRPG repository (Rust crate `bdrpg`). You did not write the change or the earlier review. Do not commit, push or modify tracked files; scratch copies and untracked temporary examples (deleted afterwards) are fine.

FIRST read `docs/INDEPENDENT-REVIEWER-PROMPT.md` and follow it (severity Critical/High/Medium/Low/Suggestion; evidence from execution; remedy; verdict PASS / PASS WITH FOLLOW-UPS / CHANGES REQUIRED).

## What to reinspect
Commit `a5fe3ae` on branch `stabilize/p1-checkpoint-recovery` corrects findings from review AR1 (`docs/reviews/AR1-collision-module.md`) of architecture refactor `a1988d9` (private module `src/navigation/collision.rs`, which owns the swept-body obstruction check used by `Dungeon::compile`). The claimed resolutions are in `docs/reviews/AR1-resolution.md`. Diff: `git diff a1988d9 a5fe3ae`. Also read GitHub comments on issues #8 and #9 (`gh issue view 8 --comments`, `gh issue view 9 --comments`; read-only).

For each AR1 finding (L1, L2, L3, S1, S2), verify the resolution is real and correct, and check for new problems introduced by the corrections. In particular:
- The whole refactor (`4578f0c`→`a5fe3ae`) must remain strictly behavior-preserving for every CompiledMap, Preview and FollowError result. Verify with differential probes: build `4578f0c` and `a5fe3ae` separately (e.g. `git archive` or `git worktree add` into a scratch dir with separate target dirs) and compare. Existing probes you may reuse (copy into `examples/` temporarily): `/tmp/claude-1000/-home-trainerx493-Projects-BDRPG/a89528c8-83c2-4367-aba4-32ae8c8f3dcb/scratchpad/compile_diff_probe.rs` (arg: seeds, e.g. 3000), `/tmp/claude-1000/-home-trainerx493-Projects-BDRPG/a89528c8-83c2-4367-aba4-32ae8c8f3dcb/scratchpad/ar1-reviewer/probe.rs` (4000) and `.../ar1-reviewer/budget.rs` (300). Feel free to write your own.
- New tests `motion_that_ends_or_starts_on_a_face_grazes` and `insertion_order_breaks_ties_in_the_standing_volume`: is their geometry correct for the default body (500 mm wide, 1800 mm tall), and does each fail under the mutation it targets?
- Are the doc claims in the module doc, docs/ARCHITECTURE.md (collision paragraph in "Geometry, physical traversal and permission"), docs/AUDIT-FOLLOW-UP.md (A13 row) and AR1-resolution.md accurate and not overclaimed?

## Environment and checks
No system Rust. Use: `export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup; export PATH="$CARGO_HOME/bin:$PATH"` and `--offline`. Run: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` and with `--target wasm32-unknown-unknown`; `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` and `--release` (lead observed 56 passing); `python3 editor/build.py && node tests/workshop.mjs && node tests/workshop-ui.mjs` (13 + 10).

## Deliverable
Write the report to `docs/reviews/AR1b-reinspection.md` in your worktree (leave uncommitted) and return the full report as your final answer: scope, commands with observed results, per-finding resolution verdicts, new findings (ID, severity, evidence, remedy), unavailable evidence, overall verdict. Report only what you executed.
