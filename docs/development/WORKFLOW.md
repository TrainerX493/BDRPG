# Development workflow

This is the permanent path from a requirement to integrated work. The engineering skills (our forks of [mattpocock/skills](https://github.com/mattpocock/skills) and [Z-Stack](https://github.com/duolahypercho/z-stack), see [Skills](#skills)) support each step. They do not replace the project's own rules. Where they conflict, follow [AGENTS.md](../../AGENTS.md), then this page. The [Master Development Directive](../MASTER-DEVELOPMENT-DIRECTIVE.md), as amended in the [decision register](../DESIGN-DECISIONS.md), sets what to build; this page wins over its process sections (§15–§17). The managing agent is the one the owner or lead assigns to run a ticket: it delegates the work and reviews, posts reports, merges and closes issues.

## Pipeline

| Step | What happens | Skill support | Output |
|---|---|---|---|
| 1. Requirements and domain | The owner states or approves a requirement. It is traced to a Master Directive section, roadmap milestone (P0–P9) or test-plan case. Terms are sharpened in the [glossary](../../GLOSSARY.md). Settled decisions in [ADRs](../adr/) are not reopened without the owner. | `grilling`, `domain-modeling` | An approved requirement, with glossary or ADR updates where a term or decision was sharpened. |
| 2. Interactive demo | Only when a significant layout or interaction choice is still open: a demo draws every option side by side. The agent builds its recommended option and posts the demo and its pick on the issue; the owner's feedback becomes a change. Work doesn't wait. | `z-stack:ui-demo` (from `/to-spec`, `/to-tickets` or `prototype`) | The pick and demo link, recorded in the spec, ticket or ADR. |
| 3. Spec, tickets and triage | Larger work gets a spec with behavior, scope, out-of-scope items, acceptance criteria and the evidence that will prove it. It is broken into vertical slices with blocking edges; the issues are filed as `needs-triage`, and the owner adjusts the breakdown afterwards. Each issue gets `bug`/`enhancement` and one [state label](../agents/triage-labels.md); owner decisions are `ready-for-human`. | `/to-spec`, `/to-tickets`, `/triage` | GitHub issues in a milestone with native "blocked by" edges and evidence in their acceptance criteria. |
| 4. Implementation and testing | One agent or person takes one unblocked issue and branches from the integration branch (see [Checkpoints](#checkpoints)). Changes go through commands and transactions; Browser Workshop compatibility fixtures and persisted IDs are preserved. The implementer runs the [full suite](#full-verification-suite) and shows each new test failing under a mutation of the behavior it protects. | `/implement`, `tdd`, `diagnosing-bugs`, `codebase-design` | Commits on a branch, with commands and results. |
| 5. Evidence | Before and after evidence of the kind the ticket names: real app captures for visible changes, traces, fixture round trips, measurements or checker verdicts otherwise ([evidence policy](../agents/z-stack.md)). | `z-stack:evidence` | An evidence folder with exact SHAs and capture conditions. |
| 6. Independent review | **Mandatory** for the changes [AGENTS.md](../../AGENTS.md) names. A fresh reviewer runs the checks and examines the evidence. See [Independent review](#independent-review). | `code-review` supplements it but doesn't satisfy it | The reviewer's report, posted as a comment on the PR. |
| 7. Corrections and reinspection | Findings are fixed (Critical and High block; Medium is fixed or deferred in writing). Evidence the fixes affect is recaptured, and a new reviewer reinspects fixes for Critical, High and Medium findings. | `z-stack:evidence` | Correction commits and a reinspection report, both in the PR thread. |
| 8. Pull request | Every ticket gets one PR (owner decision, 2026-12-07). The managing agent pushes the branch and opens it as a draft before the first review, without asking, with the body in the `pr` skill's short format: the problem, the fix, evidence from `z-stack:pr-evidence` pinned to its evidence commit, `Closes #n`, then the model and harness. It leaves draft once its evidence and reviews are in; owner-only checks don't hold it (see [Independent review](#independent-review)). | `pr`, `z-stack:pr-evidence` | A reviewable PR. |
| 9. Integration and documentation | Before merging, write the review summary in `docs/reviews/` when the change was reviewed (see [Independent review](#independent-review)), check whether another open PR shares the head branch (see [Checkpoints](#checkpoints)), and update the docs whose rules the change altered: [architecture](../ARCHITECTURE.md), [data model](../DATA-MODEL.md), glossary, ADRs or [decision register](../DESIGN-DECISIONS.md). Add or change a [test plan](../TEST-PLAN.md) case only when there is new behavior to check, and change a [roadmap](../ROADMAP.md) row only when a milestone's remaining work changes; results stay in the PR and `docs/reviews/`. The managing agent merges once CI is green and, when review is required, the review and any reinspection have passed (PASS or PASS WITH FOLLOW-UPS; REVIEW INCOMPLETE blocks except for owner-only checks filed in a flagged `ready-for-human` issue), every Critical and High finding is fixed, and every Medium is fixed or deferred in writing with an issue. After merging, close each issue the PR fixes with a comment linking the verifying commit and any review summary (issues with unresolved Critical or High findings stay open), and clean up as in [Checkpoints](#checkpoints). | `domain-modeling` | A merged PR, closed issues, updated docs and a recoverable checkpoint. |

Architecture work follows `/improve-codebase-architecture`. Significant refactors run on their own branch; the PR is where the owner sees them. When `/improve-codebase-architecture` offers candidates for an assigned refactor, the managing agent picks one. Each one must preserve behavior, gets its own independent review and gets its own checkpoint.

## Independent review

Every change to code, tests, fixtures or the contract docs requires it ([AGENTS.md](../../AGENTS.md)). The rules:

- **The reviewer did not implement the change.** Give them [the reviewer prompt](../INDEPENDENT-REVIEWER-PROMPT.md), the change (commit range or PR), the acceptance criteria and the reproducible checks. Agents use a fresh context in a separate worktree under `~/.cache/bdrpg/worktrees/`.
- **Evidence is executed, not read.** The reviewer runs the checks and their own probes, and inspects the captures or the running application for visual work. Screenshots show appearance; behavior needs tests or traces. Anything they couldn't run is listed as unavailable evidence.
- **Each finding has a severity, evidence, a remedy and a verdict.** The report ends with PASS, PASS WITH FOLLOW-UPS, CHANGES REQUIRED or REVIEW INCOMPLETE. REVIEW INCOMPLETE blocks closing the ticket until the missing evidence is obtained. Checks only the owner can do, such as on their own hardware, leave the ticket's acceptance once the managing agent files them in a `ready-for-human` issue and flags it to the owner; reviewers list them as limitations instead of returning REVIEW INCOMPLETE for them alone.
- **Critical and High findings block integration.** Medium findings are fixed, or deferred with a written justification and an issue. Low findings and suggestions with a clear fix are fixed on the same PR before merge. Defer one only when it needs an owner decision or falls outside the ticket, and say so before merging.
- **Corrections are reinspected.** After fixes for Critical, High or Medium findings, a new reviewer (not a follow-up message to the old one) checks the corrections against the findings. Rounds are named R1, R1b, … (implementation) or AR1, AR1b, … (architecture refactors).
- **Review discussion lives in the PR.** The managing agent posts each reviewer's report verbatim as a comment there, with the brief in a collapsed `<details>` block, and answers findings and corrections in the same thread. Reviewers return their report as their final answer and write no files.
- **The repository keeps a short summary.** When a review series ends, the managing agent writes `docs/reviews/<series>.md` (for example `R1.md`): one row per round with the reviewed commit, verdict and a link to the report comment; the fixes applied; each deferral with its justification or the issue that holds it; anything not yet reinspected; and the checkpoint. Design decisions go in the [decision register](../DESIGN-DECISIONS.md) or an [ADR](../adr/), not in the summary.
- **Evidence that a claim relies on** goes in `docs/reviews/evidence/<date>-<topic>/`.
- **Reviewers clean up before reporting.** They keep build directories and probe outputs in a `review-*` or `probe-*` directory under `~/.cache/bdrpg/`, not their session scratchpad, which `tools/clean-scratch.sh` may delete once nothing in it has changed for 24 hours. They delete them once the report records the hashes and results. They keep anything a claim depends on and name its path in the report, and the managing agent commits it to `docs/reviews/evidence/`.

## Scratch cleanup

`tools/clean-scratch.sh` lists BDRPG review and probe scratch with sizes and removes it only with `--apply` (`--help` lists the options). It looks only at this repository's session scratchpads under `/tmp/claude-$UID/` and at `review-*` and `probe-*` directories in `~/.cache/bdrpg/`, skips anything changed in the last 24 hours, and never deletes branches or tags. It removes a `review-*` or `probe-*` directory without checking whether it holds a worktree, so never give a worktree those names. It also lists linked worktrees whose commits are all on `master`. It removes those only with `--worktrees --apply`, and keeps any that are locked, recently used, dirty or holding captures in `.evidence/`.

Nothing runs it automatically. Claude Code fires its `SessionEnd` hook whenever its process exits, and T3 Code resumes the same session, with the same scratchpad, in a new process, so a session-end hook would delete a live conversation's scratchpad.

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

Run `tools/verify.sh` from any directory. It checks the pinned toolchain, the Bend proof-source bytes (without running BendTT) and formatting, then runs Clippy with `-D warnings` for the host and wasm32, the workspace tests in debug and release, the workshop build and Node tests, the README's `walk` routes and the `reachability` reports against their expected output, and the scratch-cleanup fixture test. It stops at the first failing step, names it and exits 1.

[CI](../../.github/workflows/verify.yml) runs the suite on every push and pull request, then opens the built workshop page in real Chromium with the Playwright tests in `tests/browser`. To run those yourself after the suite: `npm ci`, `npx playwright install chromium` once (add `--with-deps` on a Linux machine without the browser's system libraries), then `npm run test:browser`. CI also [checks, builds and tests the desktop editor](../../.github/workflows/desktop.yml) weekly and when the editor, the kernel or the toolchain pin changes.

When a change alters a route on purpose, update the expected output in the script and the README together. After a release desktop build, run `tools/verify-desktop.sh` on Linux to check batched pointer and modifier input and the folder picker against an isolated portal. It needs dbus-run-session and PyGObject. Desktop editor changes also need an input check of painting, panning and zoom on [private Sway](../agents/z-stack.md#choosing-a-native-editor-check). Bend claims follow the [feasibility gate](../FORMAL-VERIFICATION.md).

[Mutation testing](../../.github/workflows/mutants.yml) runs weekly and on demand from the Actions tab. cargo-mutants makes small changes to the kernel and the editor model and lists, in the run's summary and its `mutants.out` artifact, each change that no test caught. The first ten survivors also show as warnings in the run's annotations; the summary and the artifact list them all. A surviving mutant points at a test worth writing, not at a bug. Survivors in `src/passage.rs` may already be caught by the Node workshop tests, which cargo-mutants does not run, so check those first: apply the change, then run `python3 editor/build.py && node tests/workshop.mjs`. Each mutant also runs only against its own package's tests, so a survivor in the kernel (`bdrpg`) may be caught by the editor model's tests, and the other way round: confirm one with `cargo mutants --workspace --test-workspace=true -F <regex>`, for example `-F 'Project::rename_map'`, before writing a duplicate test. [`.cargo/mutants.toml`](../../.cargo/mutants.toml) leaves out `src/workshop_abi.rs`, whose wasm exports are tested almost only by the Node workshop tests, so every mutant there would show as surviving; those tests do not catch them all, so check a change there by hand the same way. It also leaves out the cleanup of the shared test helper `TestDir`. To check one file locally, run `cargo install --locked cargo-mutants@27.1.0`, then `cargo mutants --workspace -f <file>`. Add `-F <regex>` to keep only the mutants whose names, as `cargo mutants --list` prints them, match, such as a function's name.

## Checkpoints

- Commit on a branch created from the integration branch, `master` (the default branch).
- Mark work awaiting review "(review pending)" in the commit subject.
- Tag a reviewed, stable state `checkpoint/<topic>`.
- Keep implementation corrections, repository organization and architecture refactors in separate commits, so each can be recovered on its own.
- **Merged PRs.** GitHub deletes the head branch and retargets any open PR based on it. If another open PR shared that head branch (`gh pr list -R TrainerX493/BDRPG --state open --head <branch>`, checked before merging), recreate it at the PR head afterwards (`gh api -X POST repos/TrainerX493/BDRPG/git/refs -f ref=refs/heads/<branch> -f sha=<PR head>`).
- **PRs closed without merging.** Keep the branch if another open PR uses it as head or base (`--head <branch>`, then `--base <branch>`). Otherwise delete it with a lease, which fails if the branch moved past the PR head: `git push --force-with-lease=refs/heads/<branch>:<PR head> origin --delete <branch>`. The lease only adds that check; it is not a force-push.
- **Local worktrees and branches.** Leave them to `tools/clean-scratch.sh --worktrees --apply` rather than removing them by hand. It keeps any worktree that is locked, recently used, dirty, holding `.evidence/`, or whose HEAD or reflog names a commit not on `master`. It doesn't yet finish squash-merged PRs' worktrees or delete local branches (#233), so those stay until it does.
- Never delete `master`, `z-stack-evidence` (every PR evidence image is pinned to a commit there) or tags; a ruleset blocks deleting the first two. Never rewrite published history, force-push, or delete any other branch without the owner's permission.

## Skills

### Sources

| Collection | Maintained at | Installed with | Installed revision |
|---|---|---|---|
| Engineering skills | Fork [TrainerX493/skills](https://github.com/TrainerX493/skills) of [mattpocock/skills](https://github.com/mattpocock/skills), clone at `~/Projects/skills` | skills.sh: canonical copies in `~/.agents/skills`, linked into `~/.claude/skills` | 2026-12-08 · `723cad7` (upstream `9169c92` plus the Z-Stack hooks and a shorter `pr` body) |
| Z-Stack | Fork [TrainerX493/z-stack](https://github.com/TrainerX493/z-stack) of [duolahypercho/z-stack](https://github.com/duolahypercho/z-stack), clone at `~/Projects/z-stack` | Claude Code plugin `z-stack@z-stack` from the fork's marketplace | 2026-12-15 · `57d2f9c`, version `0.7.1-fork.2` (upstream `298e2eb` plus the fork changes) |
| `bdm-editor-audit` | This repository, [.claude/skills/bdm-editor-audit/](../../.claude/skills/bdm-editor-audit/) | Discovered by Claude Code in this repository only | Versioned with BDRPG |

Each fork's `FORK.md` lists its changes and update steps; after an update, record the new revision in the table above. Both forks are public, so they hold only project-neutral changes; BDRPG-specific rules live in [docs/agents/](../agents/). The engineering-skill hooks act only in repositories with `docs/agents/z-stack.md`, so other projects keep upstream behavior. The Z-Stack fork's changes apply everywhere but are generic: native-app capture guidance, commit-pinned links and no bundled provider (its `FORK.md` lists them). Each clone's `upstream` remote is fetch-only. Never push to the original authors' repositories.

### Owner approval

The owner approves publishing evidence outside this repository and any external provider for `z-stack:bird`. A full `bdm-editor-audit` runs only when the owner or lead asks. `z-stack:game-audit`, `z-stack:bird`, `z-stack:ambitious`, `z-stack:game-cinematic` and `z-stack:tpose-turnaround` aren't used for BDRPG unless asked.

Don't edit installed copies. Change a skill in its fork (or, for project rules, in [docs/agents/](../agents/)), push, and reinstall.
