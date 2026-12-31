# Development workflow

This is the permanent path from a requirement to integrated work. Read the linked operational guides when their activity applies; their commands and detailed safeguards remain part of this workflow. The engineering skills (our forks of [mattpocock/skills](https://github.com/mattpocock/skills) and [Z-Stack](https://github.com/duolahypercho/z-stack), see [Skills](#skills)) support each step. They do not replace the project's own rules. Where they conflict, follow [AGENTS.md](../../AGENTS.md), then this page. The [Master Development Directive](../MASTER-DEVELOPMENT-DIRECTIVE.md), as amended in the [decision register](../DESIGN-DECISIONS.md), sets what to build; this page wins over its process sections (§15–§17). The managing agent is the one the owner or Lead assigns to run a ticket: it delegates the work and reviews, posts reports, merges and closes issues. For work shared between the Lead and Second Lead, [Roles and handoffs](#roles-and-handoffs) says who does which.

## Roles and handoffs

This section is only for work shared between Claude in Claude Duet (the Lead) and Dot with its Codex (the Second Lead). Sessions the owner runs directly, such as Codex, Claude or Pi through T3 Code, don't follow it: they need no lead, handoff marker, PR queue or handover. The rest of this page and [AGENTS.md](../../AGENTS.md) apply to them as before, and their managing agent merges once the same gates pass.

- **Lead (Claude):** owns the established kernel and spatial contracts and persistence; coordinates the integration queue and the primary full independent review. For a Second Lead PR, that review covers the ordinary applicable verification requirements as its own work: the type checks that [preflight](#local-preflight-before-push-and-review) leaves to it, the full suite, the release build and the standard desktop checks (matching green CI may supply these, as below), evidence that each new test catches the behavior it protects (by mutation), any other native checks and any required Bend replay. When the PR changes the desktop editor, the Lead also runs every desktop check once by hand (see [Full verification suite](#full-verification-suite)). Only the Lead merges, once every existing gate passes.
- **Second Lead (Codex):** prepares assigned source, test, documentation and Bend work and fixes review findings on PRs it owns. Self-review the candidate before handing it off; no second review of its own work is needed. The Lead coordinates the full independent review of that candidate, and the Second Lead reviews the Lead's PRs. Independent reviews follow the [reviewer prompt](../INDEPENDENT-REVIEWER-PROMPT.md) and the requirements below, and no reviewer may have implemented the change under review. Record the scope and actual findings of each review. The Second Lead's review of Lead work may be scoped to source and available evidence. Neither self-review nor a scoped secondary result by itself satisfies the full independent review gate; outstanding required evidence stays explicitly recorded. Missing required evidence keeps the overall review `REVIEW INCOMPLETE`, subject only to the owner-only exception below.
- **Dot/Dots:** coordinates verified owner messages and decisions. Relaying them does not confer authorship, independent review, signing or integration authority.
- **PR ownership:** one managing owner and one branch per PR; record the current owner on the PR. Only that owner and its assigned workers edit the branch; no competing edits. Queue at most one PR as ready for the next ownership handoff at a time. Separate research, preparation and review lanes may continue without competing edits. The handoff marker transfers ownership, and the receiving lead starts without a separate acknowledgment.
- **Handoff record:** before handing off or parking a draft, record its exact head, any reviewed revision and required merge trial, evidence and findings, missing or unavailable checks, outstanding decisions and whether it is ready for handoff or parked. Only when a PR is ready for its next ownership transfer, end the update with a separate marker as the last comment: the Second Lead posts `Codex Handoff`, which makes it the Lead's turn; the Lead posts `Claude Handoff`, which makes it the Second Lead's turn. A parked draft gets a factual status comment without a marker. The review verdict goes in the review report, not the marker. All existing review, test, signing and merge gates remain in force.

## Pipeline

| Step | What happens | Skill support | Output |
|---|---|---|---|
| 1. Requirements and domain | The owner states or approves a requirement. It is traced to a Master Directive section, roadmap milestone (P0–P9) or test-plan case. Terms are sharpened in the [glossary](../../GLOSSARY.md). Settled decisions in [ADRs](../adr/) are not reopened without the owner. | `grilling`, `domain-modeling` | An approved requirement, with glossary or ADR updates where a term or decision was sharpened. |
| 2. Interactive demo | For a significant unresolved layout or interaction choice, [compare all options side by side](../agents/z-stack.md#design-references-for-demos). Post the interactive demo and recommendation on the issue. Wait for a required owner pick before implementation. Otherwise build the recommendation and apply feedback. | `z-stack:ui-demo` (from `/to-spec`, `/to-tickets` or `prototype`) | The pick and demo link, recorded in the spec, ticket or ADR. |
| 3. Spec, tickets and triage | Larger work gets a spec with behavior, scope, out-of-scope items, acceptance criteria and the evidence that will prove it. It is broken into vertical slices with blocking edges; the issues are filed as `needs-triage`, and the owner adjusts the breakdown afterwards. Each issue gets `bug`/`enhancement` and one [state label](../agents/triage-labels.md); owner decisions are `ready-for-human`. | `/to-spec`, `/to-tickets`, `/triage` | GitHub issues in a milestone with native "blocked by" edges and evidence in their acceptance criteria. |
| 4. Implementation and testing | One agent or person takes one unblocked issue and branches from the integration branch (see [Checkpoints](#checkpoints)). Changes go through commands and transactions; Browser Workshop compatibility fixtures and persisted IDs are preserved. The implementer runs the [full suite](#full-verification-suite) and shows each new test failing under a mutation of the behavior it protects. For a Second Lead PR, those full-suite and mutation requirements are part of the Lead's ordinary applicable primary review under [Roles and handoffs](#roles-and-handoffs), rather than required implementer runs. The Second Lead records what actually ran and what did not, with the reason and unavailable evidence. | `/implement`, `tdd`, `diagnosing-bugs`, `codebase-design` | Commits on a branch, with commands and results. |
| 5. Evidence | Before and after evidence of the kind the ticket names: real app captures for visible changes, traces, fixture round trips, measurements or checker verdicts otherwise ([evidence policy](../agents/z-stack.md)). | `z-stack:evidence` | An evidence folder with exact SHAs and capture conditions. |
| 6. Independent review | **Mandatory** for the changes [AGENTS.md](../../AGENTS.md) names. A fresh reviewer runs required independent checks and examines the evidence, including matching CI results as allowed below. See [Independent review](#independent-review). | `code-review` supplements it but doesn't satisfy it | The reviewer's report, posted as a comment on the PR. |
| 7. Corrections and reinspection | Findings are fixed (Critical and High block; Medium is fixed or deferred in writing). Evidence the fixes affect is recaptured, and a new reviewer reinspects fixes for Critical, High and Medium findings. | `z-stack:evidence` | Correction commits and a reinspection report, both in the PR thread. |
| 8. Pull request | Every ticket gets one PR (owner decision, 2026-12-07). The managing agent pushes the branch and opens it as a draft before the first review, without asking, with the body in the `pr` skill's short format: the problem, the fix, evidence from `z-stack:pr-evidence` pinned to its evidence commit, `Closes #n`, then the model and harness. It leaves draft once its evidence and reviews are in; owner-only checks don't hold it (see [Independent review](#independent-review)). | `pr`, `z-stack:pr-evidence` | A reviewable PR. |
| 9. Integration and documentation | Before merging, write the review summary in `docs/reviews/` when the change was reviewed (see [Independent review](#independent-review)), and update the docs whose rules the change altered: [architecture](../ARCHITECTURE.md), [data model](../DATA-MODEL.md), glossary, ADRs or [decision register](../DESIGN-DECISIONS.md). Add or change a [test plan](../TEST-PLAN.md) case only when there is new behavior to check, and change a [roadmap](../ROADMAP.md) row only when a milestone's remaining work changes; results stay in the PR and `docs/reviews/`. The managing agent (for Lead and Second Lead work, only the Lead) merges once CI is green and, when review is required, the review and any reinspection have passed (PASS or PASS WITH FOLLOW-UPS; REVIEW INCOMPLETE blocks except for owner-only checks filed in a flagged `ready-for-human` issue), every Critical and High finding is fixed, and every Medium is fixed or deferred in writing with an issue. After merging, close each issue the PR fixes with a comment linking the verifying commit and any review summary (issues with unresolved Critical or High findings stay open), and clean up as in [Checkpoints](#checkpoints). | `domain-modeling` | A merged PR, closed issues, updated docs and a recoverable checkpoint. |

Architecture work follows `/improve-codebase-architecture`. Significant refactors run on their own branch; the PR is where the owner sees them. When `/improve-codebase-architecture` offers candidates for an assigned refactor, the managing agent picks one. Each one must preserve behavior, gets its own independent review and gets its own checkpoint.

## Independent review

Every change to code, tests, fixtures or the contract docs requires it ([AGENTS.md](../../AGENTS.md)). The rules:

- **Reviewer.** Choose a fresh reviewer who did not implement the change. Give them the [reviewer prompt](../INDEPENDENT-REVIEWER-PROMPT.md), PR or commit range, acceptance criteria and reproducible checks. Agents use a fresh context in a separate worktree under `~/.cache/bdrpg/worktrees/`.
- **Scope.** Name the PR owner, exact head, scope and whether any owner threshold is met. Source-only reviewers inspect source and existing evidence within the brief. No branch edits, builds, tests, proof checks, merges or ownership changes. Record the primary review’s revision and executed checks separately from this verdict.
- **Full review.** Run required checks and independent probes. Inspect captures or the running app for visual changes. Screenshots show appearance. Behavior needs tests or traces. Record each result, every check not run, the reasons and any uncertainty.
- **CI evidence.** Link the successful run, job and completed steps or logs. Verify checkout of the reviewed head or required merge trial. Match command, toolchain, target, features, profile and scope. Count only identical completed checks, separately from reviewer runs. A green `release build and native checks` job on the exact revision counts as the reviewer's own release build, `tools/verify-desktop.sh` and standard `tools/native-check.py` run. The debug jobs count for none of these. CI cannot waive any other native input or visual evidence, independent probes, proof replays, owner signatures or the [run by hand](#full-verification-suite) that every editor change needs.
- **A check that stopped early is reported as interrupted**, with the reason if known. If no reason was recorded, rerun it once. If a safety or permission rule refused it, don't rerun or rework it: report the exact message to the owner. Between the Lead and Second Lead, any other check that stopped, or that one side has no way to run (for example, no display or tool), is recorded on the PR and the other lead takes it over. Its recorded result counts as evidence for that check, and the Lead's independent review still judges it.
- **Findings.** Record each finding’s severity, source location, evidence, impact and remedy. End the report with PASS, PASS WITH FOLLOW-UPS, CHANGES REQUIRED or REVIEW INCOMPLETE. REVIEW INCOMPLETE blocks closing the ticket until the missing evidence is obtained. Checks only the owner can do, such as on their own hardware, leave the ticket's acceptance once the managing agent files them in a `ready-for-human` issue and flags it to the owner; reviewers list them as limitations instead of returning REVIEW INCOMPLETE for them alone.
- **Critical and High findings block integration.** Medium findings are fixed, or deferred with a written justification and an issue. Low findings and suggestions with a clear fix are fixed on the same PR before merge. Defer one only when it needs an owner decision or falls outside the ticket, and say so before merging.
- **Corrections.** Rerun affected checks and refresh affected evidence at the corrected head. A new reviewer checks each Critical, High or Medium fix against the finding. Rounds are named R1, R1b, … (implementation) or AR1, AR1b, … (architecture refactors).
- **Review discussion lives in the PR.** The managing agent posts each reviewer's report verbatim as a comment there, with the brief in a collapsed `<details>` block, and answers findings and corrections in the same thread. Reviewers return their report as their final answer and write no files.
- **The repository keeps a short summary.** When a review series ends, the managing agent writes `docs/reviews/<series>.md` (for example `R1.md`): one row per round with the reviewed commit, verdict and a link to the report comment; the fixes applied; each deferral with its justification or the issue that holds it; anything not yet reinspected; and the checkpoint. Design decisions go in the [decision register](../DESIGN-DECISIONS.md) or an [ADR](../adr/), not in the summary.
- **Evidence that a claim relies on** goes in `docs/reviews/evidence/<date>-<topic>/`.
- **Reviewers preserve evidence before retiring outputs.** Use private `review-*` or `probe-*` directories under `~/.cache/bdrpg/`, not session scratchpads. Once the independently reviewed [manager retirement policy](GENERATED-CLEANUP.md#manager-policy-first-ordinary-profile-slice) is activated, register new ordinary private profiles as managed before building, claim before reuse, use the shared build/cleanup slot around managed verification, publish sufficient compact durable evidence, and atomically hand back with explicit retire/keep disposition after verified merge, then run the serial sweep. Until activation, use report only. Keep at most three routine release targets through the named retention slots; active, genuinely unique required, protected or unverified output stays held. No per-target owner prompts for the verified class, no legacy or whole-worktree deletion by this path.

## Scratch cleanup

Before any cleanup, read [Worktree and scratch cleanup](WORKTREE-CLEANUP.md). List with `tools/clean-scratch.sh` first; it keeps worktrees with unpushed reflog commits, held `.evidence/` captures, active/otherwise protected worktrees even after squash merge. Do not manually remove worktrees or bypass safeguards; use the documented cleanup only when eligible.

## Developer setup

Use the installed Rust version pinned in [rust-toolchain.toml](../../rust-toolchain.toml). If setup is needed, read [toolchain provisioning, cache and PATH](TOOLCHAIN-SETUP.md); routine checks use the already-provisioned offline toolchain.

Memory: run one Cargo command at a time with `CARGO_BUILD_JOBS=4`, and run stress probes under a cap (`systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- <cmd>`, so the kernel kills the probe, not the session). Concurrent Bevy builds and an unbounded probe each pushed swap past 90% on 2026-12-10, and systemd-oomd ended the agent's whole session both times.

To launch each part:

- **`walk`:** `cargo run --example walk -- archive 2 4 5 1`, and the other routes in the [README](../../README.md#run-the-rust-spatial-kernel).
- **Browser Workshop:** `python3 editor/build.py`, then open `target/Passage Workshop.html`.

### Desktop builds

Run from the worktree root with default Cargo settings and no target overrides. Both commands enforce the memory guard.

- Release, verification and benchmarks — `tools/build-desktop.sh` → `desktop/target/release/bdrpg-editor PROJECT_DIR`
- Repeated local edits — `tools/build-desktop.sh --iteration` → `desktop/target-iteration/release/bdrpg-editor PROJECT_DIR` (first build may be cold)

See [fixtures and captures](../agents/z-stack.md#capturing).

## Local preflight before push and review

Before pushing Rust changes, check formatting in each affected workspace. Before asking for independent review, run the applicable type checks linked below. Pick checks by the affected targets, not just by the changed file: shared kernel, editor-model or toolchain changes can affect both workspaces. The root workspace does not include `desktop/`.

The Second Lead's preflight is formatting and self-review only. It then pushes, lists the type checks, builds and tests as left to the Lead, and hands off. The Lead runs them under the same memory limits. They were never started, so the stopped-check rule doesn't apply to them.

Apply the `CARGO_HOME`, `RUSTUP_HOME` and `PATH` exports from [toolchain setup](TOOLCHAIN-SETUP.md) for your already-provisioned toolchain and dependency cache. Use the equivalent paths if yours differ; do not run the setup's install or fetch commands during preflight.

Keep each worktree's own Cargo target output, using its default target directories or a dedicated `CARGO_TARGET_DIR`. Give each disposable control a fresh target directory, even when its package name and version match the clean example. The registry cache may be shared, but target output must not be shared between specimens.

From the candidate worktree root, use the installed Rust version from [rust-toolchain.toml](../../rust-toolchain.toml). Confirm the reported version matches before continuing. Keep Cargo offline, run one Cargo command at a time, and use the [guarded build slot](#developer-setup) for builds and type checks (four jobs, 6 GiB, no swap).

Use the [Rust formatting and type-check commands](PREFLIGHT-COMMANDS.md#rust-formatting-and-type-checks), selecting affected workspaces, targets and optional features. Type checks are not builds or tests.

For changed Bend sources follow [Bend frontend preflight](PREFLIGHT-COMMANDS.md#bend-frontend-preflight): exact entry/import closure, pinned tool/Base and source digests, isolated offline frontend check only (no Lean or --verdict). This is syntax/type evidence, not proof; checker replay, controls, independent review and exact owner signatures still follow [formal verification](../FORMAL-VERIFICATION.md).

Report the exact revision, whether the tree was dirty (and which patch was checked), commands, exit results and anything not run. If a pinned tool, cache, required target or guarded slot is unavailable, record the check as not run rather than installing, switching tools or running unguarded. A green preflight is early feedback, not a replacement for the full suite or GitHub Verify.

## Full verification suite

Run [`tools/verify.sh`](../../tools/verify.sh) from any directory. It checks the pinned toolchain, Bend proof-source bytes (without running BendTT), formatting, host and Wasm Clippy, debug and release workspace tests, development tools, the Browser Workshop and CLI examples. It stops at the first failure and names the failed step.

[CI](../../.github/workflows/verify.yml) runs the suite on every push and pull request, split over two jobs: one runs the release tests, and the other runs everything else, then opens the built workshop page in real Chromium with the Playwright tests in `tests/browser`. To run those yourself after the suite: `npm ci`, `npx playwright install chromium` once (add `--with-deps` on a Linux machine without the browser's system libraries), then `npm run test:browser`. CI also [checks, builds and tests the desktop editor](../../.github/workflows/desktop.yml) in four jobs, weekly and when the editor, the kernel, the toolchain pin or a desktop check changes. One of them builds the release, runs `tools/verify-desktop.sh` and `tools/native-check.py` on it, and keeps the pictures and logs for a week. A run counts only when all its jobs pass.

For proposed Workshop CI skips, use the [shadow study checklist](../agents/z-stack.md#ci-shadow-studies).

When a change alters a route on purpose, update the expected output in the script and the README together. After a release desktop build, run `tools/verify-desktop.sh` on Linux to check batched pointer and modifier input and the folder picker against an isolated portal. It needs dbus-run-session and PyGObject. Desktop editor changes also need a [native input check](../agents/z-stack.md#choosing-a-native-editor-check) of painting, panning and zoom. Run `tools/native-check.py` last, on a release build of the change merged with current master. CI's release job doesn't replace this: when a PR changes the desktop editor, its writer still runs every desktop check here by hand once before handing it off. For a Second Lead PR, the Lead does that before merging. Bend claims follow the [feasibility gate](../FORMAL-VERIFICATION.md).

For scheduled/on-demand mutation testing, interpreting sharded reports or checking a survivor, see [the mutation campaign guide](MUTATION-TESTING.md). New tests still need intended-failure mutation evidence under [the pipeline](#pipeline).

## Checkpoints

- Commit on a branch created from the integration branch, `master` (the default branch).
- Mark work awaiting review "(review pending)" in the commit subject.
- Tag a reviewed, stable state `checkpoint/<topic>`.
- Keep implementation corrections, repository organization and architecture refactors in separate commits, so each can be recovered on its own.
- **One branch per PR.** Never open a second PR from a branch that already has one.
- **Merged PRs.** GitHub automatically deletes a merged head branch in this repository and retargets open PRs based on it. A fork's branch follows the fork's own setting, so don't report it deleted.
- **PRs closed without merging.** Before deleting an own-repo head with no dependent PRs, follow [the exact branch/ref and lease checks](WORKTREE-CLEANUP.md#closed-pr-branches). Leave fork branches alone.
- **Local worktrees and branches.** Use [the protected cleanup procedure](WORKTREE-CLEANUP.md#scratch-cleanup), not manual removal.
- Never delete `master`, `z-stack-evidence` (every PR evidence image is pinned to a commit there) or tags; a ruleset blocks deleting the first two. Never rewrite published history, force-push, or delete any other branch without the owner's permission.

## Skills

### Sources

For skill versions, fork remotes, installation and updates, see [Skill maintenance](SKILL-MAINTENANCE.md). Do not change installed copies or push to original upstream repositories.

### Owner approval

The owner approves publishing evidence outside this repository and connecting any external provider. A full `bdm-editor-audit` runs only when the owner or lead asks. `z-stack:game-audit` and `z-stack:ambitious` aren't used for BDRPG unless asked.
