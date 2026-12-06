# Development workflow

This is the permanent path from a requirement to integrated work. The engineering skills from [mattpocock/skills](https://github.com/mattpocock/skills) support each step. They do not replace the project's own rules. Where they conflict, follow the [Master Development Directive](../MASTER-DEVELOPMENT-DIRECTIVE.md), then [AGENTS.md](../../AGENTS.md), then this page.

## Pipeline

| Step | What happens | Skill support | Output |
|---|---|---|---|
| 1. Requirement | The owner states or approves a requirement. It is traced to a Master Directive section, roadmap milestone (P0–P9), audit row or test-plan case. Settled decisions in [ADRs](../adr/) are not reopened without the owner. | `grilling`, `domain-modeling` | An approved requirement. Glossary or ADR updates if a term or decision is sharpened. |
| 2. Specification | Larger work gets a spec that states behavior, scope, out-of-scope items and acceptance criteria in [glossary](../../GLOSSARY.md) terms. | `/to-spec` | A GitHub issue holding the spec. |
| 3. Tickets | The spec, plan or audit rows are broken into vertical slices with blocking edges. **The owner approves the breakdown before issues are created in bulk.** | `/to-tickets` | GitHub issues in a milestone, with native "blocked by" edges. |
| 4. Triage | Each issue gets a category (`bug`/`enhancement`) and one state label: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human` or `wontfix`. Owner decisions are `ready-for-human`. | `/triage` | Labeled issues. See [triage labels](../agents/triage-labels.md). |
| 5. Implementation | One agent or person takes one unblocked issue (no open blockers) and branches from the integration branch (see [Checkpoints](#checkpoints)). Changes go through commands and transactions. Browser Workshop compatibility fixtures and persisted IDs are preserved. The lead owns spatial contracts, persistence and integration. | `/implement`, `tdd`, `diagnosing-bugs`, `codebase-design` | Commits on a branch. |
| 6. Testing | The implementer runs the full suite (below) and records what was executed and observed. A test that passes is shown to fail under a mutation of the behavior it protects. | `tdd` | Commands and results in the commit, PR or review report. |
| 7. Independent review | **Mandatory.** See [Independent review](#independent-review). | `/code-review` may supplement it, but doesn't satisfy it | A report in `docs/reviews/`. |
| 8. Integration | After review passes, merge through a pull request. Close the issue with a comment that links the review report and the verifying commit. Issues with unresolved Critical or High findings stay open. | `pr` | A merged PR, closed issues and a recoverable checkpoint. |
| 9. Documentation | Update whatever the change touched: [roadmap](../ROADMAP.md), [audit register](../AUDIT-FOLLOW-UP.md), [test plan](../TEST-PLAN.md), [architecture](../ARCHITECTURE.md), [data model](../DATA-MODEL.md), glossary, ADRs or [decision register](../DESIGN-DECISIONS.md). Status is reported as it was observed, never in advance. | `domain-modeling` | Docs in the same PR as the change. |

Architecture work follows `/improve-codebase-architecture`. Significant refactors are presented to the owner before implementation. Each one must preserve behavior, gets its own independent review and gets its own checkpoint.

## Independent review

Every coherent implementation task requires it ([AGENTS.md](../../AGENTS.md)). The rules:

- **The reviewer did not implement the change.** Give them [the reviewer prompt](../INDEPENDENT-REVIEWER-PROMPT.md), the change (commit range or PR), the acceptance criteria and the reproducible checks. Agents use a fresh context in a separate worktree.
- **Evidence is executed, not read.** The reviewer runs the checks and their own probes, and inspects screenshots or the running application for visual work. Anything they couldn't run is listed as unavailable evidence.
- **Each finding has a severity, evidence, a remedy and a verdict.** The report ends with PASS, PASS WITH FOLLOW-UPS, CHANGES REQUIRED or REVIEW INCOMPLETE. REVIEW INCOMPLETE blocks closing the ticket until the missing evidence is obtained or the owner accepts the gap.
- **Critical and High findings block integration.** Medium findings are fixed, or deferred with a written justification and an issue or audit row. Low findings and suggestions are recorded.
- **Corrections are reinspected.** After fixes, a new reviewer (not a follow-up message to the old one) checks the corrections against the findings. Rounds are named R1, R1b, … (implementation) or AR1, AR1b, … (architecture refactors).
- **Everything is recorded.** Keep each report in `docs/reviews/`, with resolutions in a `*-resolution.md`. Label evidence files by date in `docs/reviews/evidence/`.

## Full verification suite

Until the toolchain is pinned (#1), Rust lives in a user-local install that isn't on the default PATH:

```sh
export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup
export PATH="$CARGO_HOME/bin:$PATH"
```

Run from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo clippy --workspace --all-targets --locked --offline --target wasm32-unknown-unknown -- -D warnings
RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline
RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline --release
python3 editor/build.py && node tests/workshop.mjs && node tests/workshop-ui.mjs
cargo run --offline --example walk -- archive 2 4 5 1   # and the routes in README.md
```

Desktop probe changes also build `spikes/desktop` and need a visual check on a machine with a compositor. Bend claims follow the [feasibility gate](../FORMAL-VERIFICATION.md).

## Checkpoints

- Commit on a branch. The default branch is `master`, but the **integration branch is `stabilize/p1-checkpoint-recovery` until the owner merges it into `master`**. Start new work from the integration branch: `master` lacks the Stage 1 kernel, its tests, these docs and the skills configuration.
- Mark work awaiting review "(review pending)" in the commit subject.
- Tag a reviewed, stable state `checkpoint/<topic>`.
- Keep implementation corrections, repository organization and architecture refactors in separate commits, so each can be recovered on its own.
- Never rewrite published history, force-push, or delete branches or tags without the owner's permission.

## Skills

The skills are installed globally from `mattpocock/skills@f72828b1963140a33111a18bb3c4c64ebac305bc` (2026-12-05) through skills.sh. Repo configuration lives in [docs/agents/](../agents/) and the "Agent skills" block of `AGENTS.md`. Not every installed skill is linked into `~/.claude/skills`: on the development host, Claude Code cannot see `to-spec`, `grill-me`, `grill-with-docs`, `to-questionnaire` or `writing-for-agents` until they are linked (an owner action). Don't edit the upstream skill definitions to customize this repository; put project rules here or in `docs/agents/`.

Some skills only start when a person types them as a slash command: `/setup-matt-pocock-skills`, `/to-spec`, `/to-tickets`, `/triage`, `/wayfinder`, `/implement`, `/implement-spec`, `/improve-codebase-architecture`, `/handoff`, `/retro`, `/grill-me`, `/grill-with-docs`, `/ask-matt`, `/teach`, `/to-questionnaire` and `/wait-what`. Agents may use the others (`grilling`, `domain-modeling`, `codebase-design`, `tdd`, `diagnosing-bugs`, `code-review`, `pr`, `prototype`, `research`, `wizard`, `writing-for-agents`) on their own.
