# Development workflow

This is the permanent path from a requirement to integrated work. The engineering skills (our forks of [mattpocock/skills](https://github.com/mattpocock/skills) and [Z-Stack](https://github.com/duolahypercho/z-stack), see [Skills](#skills)) support each step. They do not replace the project's own rules. Where they conflict, follow the [Master Development Directive](../MASTER-DEVELOPMENT-DIRECTIVE.md), then [AGENTS.md](../../AGENTS.md), then this page.

## Pipeline

| Step | What happens | Skill support | Output |
|---|---|---|---|
| 1. Requirements and domain | The owner states or approves a requirement. It is traced to a Master Directive section, roadmap milestone (P0–P9), audit row or test-plan case. Terms are sharpened in the [glossary](../../GLOSSARY.md). Settled decisions in [ADRs](../adr/) are not reopened without the owner. | `grilling`, `domain-modeling` | An approved requirement, with glossary or ADR updates where a term or decision was sharpened. |
| 2. Interactive demo | Only when a significant layout or interaction choice is still open: a demo draws every option side by side, and **the owner picks**. Work that depends on the choice waits; unrelated tickets continue. | `z-stack:ui-demo` (from `/to-spec`, `/to-tickets` or `prototype`) | The pick and demo link, recorded in the spec, ticket or ADR. |
| 3. Spec, tickets and triage | Larger work gets a spec with behavior, scope, out-of-scope items, acceptance criteria and the evidence that will prove it. It is broken into vertical slices with blocking edges; **the owner approves the breakdown before issues are created in bulk.** Each issue gets `bug`/`enhancement` and one [state label](../agents/triage-labels.md); owner decisions are `ready-for-human`. | `/to-spec`, `/to-tickets`, `/triage` | GitHub issues in a milestone with native "blocked by" edges and evidence in their acceptance criteria. |
| 4. Implementation and testing | One agent or person takes one unblocked issue and branches from the integration branch (see [Checkpoints](#checkpoints)). Changes go through commands and transactions; Browser Workshop compatibility fixtures and persisted IDs are preserved. The implementer runs the [full suite](#full-verification-suite) and shows each new test failing under a mutation of the behavior it protects. | `/implement`, `tdd`, `diagnosing-bugs`, `codebase-design` | Commits on a branch, with commands and results. |
| 5. Evidence | Before and after evidence of the kind the ticket names: real app captures for visible changes, traces, fixture round trips, measurements or checker verdicts otherwise ([evidence policy](../agents/z-stack.md)). | `z-stack:evidence` | An evidence folder with exact SHAs and capture conditions. |
| 6. Independent review | **Mandatory.** A fresh reviewer runs the checks and examines the evidence. See [Independent review](#independent-review). | `code-review` supplements it but doesn't satisfy it | The reviewer's report, posted as a comment on the PR. |
| 7. Corrections and reinspection | Findings are fixed (Critical and High block; Medium is fixed or deferred in writing). Evidence the fixes affect is recaptured, and a new reviewer reinspects. | `z-stack:evidence` | Correction commits and a reinspection report, both in the PR thread. |
| 8. Pull request | Every ticket gets one PR (owner decision, 2026-12-07). The lead pushes the branch and opens it as a draft before the first review, with the body in the `pr` skill's short format: the problem, the fix, evidence from `z-stack:pr-evidence` pinned to its evidence commit, `Closes #n`, then the model and harness. It leaves draft only when its evidence and reviews are in. | `pr`, `z-stack:pr-evidence` | A reviewable PR. |
| 9. Integration and documentation | The lead merges the PR after review passes. Write the review summary in `docs/reviews/` (see [Independent review](#independent-review)). Close each issue with a comment linking the review summary and the verifying commit; issues with unresolved Critical or High findings stay open. Update what the change touched: [roadmap](../ROADMAP.md), [audit register](../AUDIT-FOLLOW-UP.md), [test plan](../TEST-PLAN.md), [architecture](../ARCHITECTURE.md), [data model](../DATA-MODEL.md), glossary, ADRs or [decision register](../DESIGN-DECISIONS.md). Status is reported as observed, never in advance. | `domain-modeling` | A merged PR, closed issues, updated docs and a recoverable checkpoint. |

Architecture work follows `/improve-codebase-architecture`. Significant refactors are presented to the owner before implementation. Each one must preserve behavior, gets its own independent review and gets its own checkpoint.

## Independent review

Every coherent implementation task requires it ([AGENTS.md](../../AGENTS.md)). The rules:

- **The reviewer did not implement the change.** Give them [the reviewer prompt](../INDEPENDENT-REVIEWER-PROMPT.md), the change (commit range or PR), the acceptance criteria and the reproducible checks. Agents use a fresh context in a separate worktree.
- **Evidence is executed, not read.** The reviewer runs the checks and their own probes, and inspects the captures or the running application for visual work. Screenshots show appearance; behavior needs tests or traces. Anything they couldn't run is listed as unavailable evidence.
- **Each finding has a severity, evidence, a remedy and a verdict.** The report ends with PASS, PASS WITH FOLLOW-UPS, CHANGES REQUIRED or REVIEW INCOMPLETE. REVIEW INCOMPLETE blocks closing the ticket until the missing evidence is obtained or the owner accepts the gap.
- **Critical and High findings block integration.** Medium findings are fixed, or deferred with a written justification and an issue or audit row. Low findings and suggestions are recorded.
- **Corrections are reinspected.** After fixes, a new reviewer (not a follow-up message to the old one) checks the corrections against the findings. Rounds are named R1, R1b, … (implementation) or AR1, AR1b, … (architecture refactors).
- **Review discussion lives in the PR.** The lead posts each reviewer's report verbatim as a comment there, with the brief in a collapsed `<details>` block, and answers findings and corrections in the same thread. Reviewers return their report as their final answer and write no files.
- **The repository keeps a short summary.** When a review series ends, the lead writes `docs/reviews/<series>.md` (for example `R1.md`): one row per round with the reviewed commit, verdict and a link to the report comment; the fixes applied; each deferral with its justification or the audit row or issue that holds it; anything not yet reinspected; and the checkpoint. Design decisions go in the [decision register](../DESIGN-DECISIONS.md) or an [ADR](../adr/), not in the summary.
- **Evidence that a claim relies on** goes in `docs/reviews/evidence/<date>-<topic>/`.
- **Reviewers clean up before reporting.** They keep build directories and probe outputs in a `review-*` or `probe-*` directory under `~/.cache/bdrpg/`, not their session scratchpad, which `tools/clean-scratch.sh` may delete once nothing in it has changed for 24 hours. They delete them once the report records the hashes and results. They keep anything a claim depends on and name its path in the report, and the lead commits it to `docs/reviews/evidence/`.

## Scratch cleanup

`tools/clean-scratch.sh` lists BDRPG review and probe scratch with sizes, and removes it only with `--apply`. It looks in two places:

- **Session scratchpads** under `/tmp/claude-$UID/`, only in directories named after this repository or one of its worktrees. Other projects' scratchpads are never listed.
- **`~/.cache/bdrpg/`**, only `review-*` and `probe-*` directories. It lists everything else there, such as the toolchains, as skipped. It never looks at `~/.bend/`.

It skips anything modified in the last 24 hours, so it doesn't remove files a running session is using. Change the window with `--age HOURS`, or ignore it with `--all`. It also lists linked worktrees. A worktree is finished when it has commits of its own and its HEAD, and every commit its HEAD reflog names, are on `master`. It keeps a finished worktree that is locked, used in the last 24 hours, has uncommitted or untracked changes, or holds captures in `.evidence/`, and keeps it whenever git or the file system can't answer one of those checks. One without commits is listed as unused and never removed. It removes finished worktrees only with `--worktrees --apply`, after the owner approves (see [Checkpoints](#checkpoints)). It never deletes branches or tags.

Nothing runs it automatically. Claude Code fires its `SessionEnd` hook whenever its process exits, and T3 Code resumes the same session, with the same scratchpad, in a new process. A session-end hook would therefore delete a live conversation's scratchpad.

## Developer setup

[rust-toolchain.toml](../../rust-toolchain.toml) pins Rust 1.100.1 with rustfmt, Clippy and the wasm32-unknown-unknown target, and rustup selects it inside the repository. You also need a C linker (`cc`), Python 3 and Node.js (verified with 3.14 and 26). The desktop editor also needs [Bevy's Linux system packages](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md), which your distribution installs with root. Rust itself installs in your home directory without root:

```sh
export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup
export PATH="$CARGO_HOME/bin:$PATH"
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path --default-toolchain none
rustup toolchain install    # from the repository root: installs the pinned toolchain
cargo fetch --locked        # the suite runs offline
```

Any user-local `CARGO_HOME` and `RUSTUP_HOME` work; these are the ones the development host uses. If a shell reports `cargo: command not found`, `$CARGO_HOME/bin` isn't on its PATH: run the exports again or add them to your shell profile. `tools/verify.sh` finds Cargo through `CARGO_HOME`, or `~/.cargo` when it is unset.

Memory: run one Cargo command at a time with `CARGO_BUILD_JOBS=2`, and run stress probes under a cap (`systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- <cmd>`, so the kernel kills the probe, not the session). Concurrent Bevy builds and an unbounded probe each pushed swap past 90% on 2026-12-10, and systemd-oomd ended the agent's whole session both times.

To launch each part:

- **`walk`:** `cargo run --example walk -- archive 2 4 5 1`, and the other routes in the [README](../../README.md#run-the-rust-spatial-kernel).
- **Browser Workshop:** `python3 editor/build.py`, then open `target/Passage Workshop.html`.
- **Desktop editor:** `(cd desktop && cargo build --release --locked)` takes several minutes cold. Run `desktop/target/release/bdrpg-editor PROJECT_DIR` under a Wayland or X11 compositor; `walk create DIR` makes a project with both cardinal fixtures, and `cargo run --release --example dense_project -- DIR` makes the filled 128×128 map. `--map ID`, `--elevation N` and `--view X,Z,ZOOM` start in a given state for captures; `--bench pan|paint|walls|fill|paste` prints frame and commit timings. The built binary runs without the exports.

## Full verification suite

Run `tools/verify.sh` from any directory. It runs these steps in order, stops at the first failure, names the failing step and exits 1:

1. `rustc --version`, which must match the channel in `rust-toolchain.toml`; rustup installs the pinned toolchain first if it is missing
2. Check the Bend connection definitions and the connection, diagnostic identity, first-contact, coplanar support/route, ordinary Wall Height history and Wall Height Apply confirmation proof sources, then run `cargo fmt --all -- --check`. The offline proof-source gates check bytes, including manifests and file inventories for the coplanar, ordinary history and Apply confirmation packages. They do not run BendTT.
3. Clippy with `-D warnings` on all targets, for the host and for wasm32
4. `cargo test --workspace --locked --offline` with `RUSTFLAGS="-D warnings"`, in debug and in `--release`
5. `python3 -IB tests/mutants-report.py`, which tests `tools/mutants-report.py`, the summary of the weekly mutation run described below
6. `python3 editor/build.py`, then `node tests/workshop.mjs` and `node tests/workshop-ui.mjs`
7. The `walk` routes in the README, compared line for line with their expected output
8. The `reachability` reports on both fixtures and on an edited project, and its error messages, compared line for line with their expected output
9. `tests/clean-scratch.sh`, the [scratch cleanup](#scratch-cleanup) fixture test, which must leave git's global config untouched

[CI](../../.github/workflows/verify.yml) runs the suite on every push and pull request, then opens the built workshop page in real Chromium with the Playwright tests in `tests/browser`. To run those yourself after the suite: `npm ci`, `npx playwright install chromium` once (add `--with-deps` on a Linux machine without the browser's system libraries), then `npm run test:browser`. CI also [checks, builds and tests the desktop editor](../../.github/workflows/desktop.yml) weekly and when the editor, the kernel or the toolchain pin changes.

When a change alters a route on purpose, update the expected output in the script and the README together. After a release desktop build, run `tools/verify-desktop.sh` on Linux to check batched pointer and modifier input and the folder picker against an isolated portal. It needs dbus-run-session and PyGObject. Desktop editor changes also need a real-input check of painting, panning and zoom. Bend claims follow the [feasibility gate](../FORMAL-VERIFICATION.md).

[Mutation testing](../../.github/workflows/mutants.yml) runs weekly and on demand from the Actions tab. cargo-mutants makes small changes to the kernel and the editor model and lists each change that no test caught. The mutants are split round-robin across eight shards that run side by side, each with a 100-minute budget inside its 120-minute job limit (#76). The `report` job's summary adds up all shards and lists every survivor; each shard's own summary and its `mutants-shard-N` artifact (`run.json` and `mutants.out`) cover that shard. The first ten survivors of each shard also show as warnings in the run's annotations. A shard that runs out of budget is stopped, reports the mutants it finished and fails, and the report names it, as it names a shard that failed or uploaded nothing, so a red run can still be read (a run cancelled by hand or by a newer push gets no combined report); mutants a shard did not reach were not tested. The tables give each shard's minutes, and the summary notes any shard that finished but took more than 70% of its budget; when that happens, add shards: list 1 to N in the matrix and set `SHARD_COUNT` to N. A run started by hand on master waits for a weekly run that is still going, while a newer push to a pull request cancels its older run. `tools/mutants-report.py` writes the summaries, and `tests/mutants-report.py` tests it in `tools/verify.sh`; a change to the script alone doesn't start the workflow, so start it from the Actions tab to see a change on real results. A surviving mutant points at a test worth writing, not at a bug. Survivors in `src/passage.rs` may already be caught by the Node workshop tests, which cargo-mutants does not run, so check those first: apply the change, then run `python3 editor/build.py && node tests/workshop.mjs`. Each mutant also runs only against its own package's tests, so a survivor in the kernel (`bdrpg`) may be caught by the editor model's tests, and the other way round: confirm one with `cargo mutants --workspace --test-workspace=true -F <regex>`, for example `-F 'Project::rename_map'`, before writing a duplicate test. [`.cargo/mutants.toml`](../../.cargo/mutants.toml) leaves out `src/workshop_abi.rs`, whose wasm exports are tested almost only by the Node workshop tests, so every mutant there would show as surviving; those tests do not catch them all, so check a change there by hand the same way. It also leaves out the cleanup of the shared test helper `TestDir`. To check one file locally, run `cargo install --locked cargo-mutants@27.1.0`, then `cargo mutants --workspace -f <file>`. Add `-F <regex>` to keep only the mutants whose names, as `cargo mutants --list` prints them, match, such as a function's name.

## Checkpoints

- Commit on a branch created from the integration branch, `master` (the default branch).
- Mark work awaiting review "(review pending)" in the commit subject.
- Tag a reviewed, stable state `checkpoint/<topic>`.
- Keep implementation corrections, repository organization and architecture refactors in separate commits, so each can be recovered on its own.
- Never rewrite published history, force-push, or delete branches or tags without the owner's permission.

## Skills

### Sources

| Collection | Maintained at | Installed with | Installed revision |
|---|---|---|---|
| Engineering skills | Fork [TrainerX493/skills](https://github.com/TrainerX493/skills) of [mattpocock/skills](https://github.com/mattpocock/skills), clone at `~/Projects/skills` | skills.sh: canonical copies in `~/.agents/skills`, linked into `~/.claude/skills` | 2026-12-08 · `723cad7` (upstream `9169c92` plus the Z-Stack hooks and a shorter `pr` body) |
| Z-Stack | Fork [TrainerX493/z-stack](https://github.com/TrainerX493/z-stack) of [duolahypercho/z-stack](https://github.com/duolahypercho/z-stack), clone at `~/Projects/z-stack` | Claude Code plugin `z-stack@z-stack` from the fork's marketplace | 2026-12-15 · `57d2f9c`, version `0.7.1-fork.2` (upstream `298e2eb` plus the fork changes) |
| `bdm-editor-audit` | This repository, [.claude/skills/bdm-editor-audit/](../../.claude/skills/bdm-editor-audit/) | Discovered by Claude Code in this repository only | Versioned with BDRPG |

Each fork's `FORK.md` lists its changes and update steps. Both forks are public, so they hold only project-neutral changes; BDRPG-specific rules live in [docs/agents/](../agents/). The engineering-skill hooks act only in repositories with `docs/agents/z-stack.md`, so other projects keep upstream behavior. The Z-Stack fork's changes apply everywhere but are generic: native-app capture guidance, commit-pinned links and no bundled provider (its `FORK.md` lists them). Each clone's `upstream` remote is fetch-only. Never push to the original authors' repositories.

**Updating.** Merge upstream into the fork's `main`, push, then reinstall:

```sh
# Engineering skills: reinstall the same 27 skills from the fork
npx skills add TrainerX493/skills -g -a claude-code -a codex -y --skill <name> ...   # or: npx skills update -g
# Z-Stack
claude plugin marketplace update z-stack && claude plugin update z-stack@z-stack
```

Name both `claude-code` and `codex`: with a single agent the installer copies into `~/.claude/skills` and leaves `~/.agents/skills` stale. The full skill list and the reasons are in each `FORK.md`. Record the new revisions in the table above.

### How skills start

- **Automatically (model-invoked):** `grilling`, `domain-modeling`, `codebase-design`, `tdd`, `diagnosing-bugs`, `code-review`, `pr`, `prototype`, `research`, `wizard`, `writing-for-agents`, `z-stack:evidence`, `z-stack:pr-evidence`, `z-stack:ui-demo`, and focused runs of `bdm-editor-audit`.
- **Only when a person types them:** `/setup-matt-pocock-skills`, `/to-spec`, `/to-tickets`, `/triage`, `/wayfinder`, `/implement`, `/implement-spec`, `/improve-codebase-architecture`, `/handoff`, `/retro`, `/grill-me`, `/grill-with-docs`, `/ask-matt`, `/teach`, `/to-questionnaire` and `/wait-what`.
- **Owner approval:** the pick in a `z-stack:ui-demo`, a full `bdm-editor-audit`, ticket breakdowns before bulk creation, publishing evidence outside this repository, and any external provider for `z-stack:bird`. `z-stack:game-audit`, `z-stack:bird`, `z-stack:ambitious`, `z-stack:game-cinematic` and `z-stack:tpose-turnaround` aren't used for BDRPG unless asked.

Don't edit installed copies. Change a skill in its fork (or, for project rules, in [docs/agents/](../agents/)), push, and reinstall.
