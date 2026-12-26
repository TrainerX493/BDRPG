# Development workflow

This is the permanent path from a requirement to integrated work. The engineering skills (our forks of [mattpocock/skills](https://github.com/mattpocock/skills) and [Z-Stack](https://github.com/duolahypercho/z-stack), see [Skills](#skills)) support each step. They do not replace the project's own rules. Where they conflict, follow [AGENTS.md](../../AGENTS.md), then this page. The [Master Development Directive](../MASTER-DEVELOPMENT-DIRECTIVE.md), as amended in the [decision register](../DESIGN-DECISIONS.md), sets what to build; this page wins over its process sections (§15–§17). The managing agent is the one the owner or Lead assigns to run a ticket: it delegates the work and reviews, posts reports, merges and closes issues. For work shared between the Lead and Second Lead, [Roles and handoffs](#roles-and-handoffs) says who does which.

## Roles and handoffs

This section is only for work shared between Claude in Claude Duet (the Lead) and Dot with its Codex (the Second Lead). Sessions the owner runs directly, such as Codex, Claude or Pi through T3 Code, don't follow it: they need no lead, handoff marker, PR queue or handover. The rest of this page and [AGENTS.md](../../AGENTS.md) apply to them as before, and their managing agent merges once the same gates pass.

- **Lead (Claude):** owns the established kernel and spatial contracts and persistence; coordinates the integration queue and the primary full independent review. For a Second Lead PR, that review covers the ordinary applicable verification requirements as its own work: the type checks that [preflight](#local-preflight-before-push-and-review) leaves to it, the full suite (matching green CI may supply it, as below), evidence that each new test catches the behavior it protects (by mutation), release build, native desktop checks and any required Bend replay. Only the Lead merges, once every existing gate passes.
- **Second Lead (Codex):** prepares assigned source, test, documentation and Bend work and fixes review findings on PRs it owns. Self-review the candidate before handing it off; no second review of its own work is needed. The Lead coordinates the full independent review of that candidate, and the Second Lead reviews the Lead's PRs. Independent reviews follow the [reviewer prompt](../INDEPENDENT-REVIEWER-PROMPT.md) and the requirements below, and no reviewer may have implemented the change under review. Record the scope and actual findings of each review. The Second Lead's review of Lead work may be scoped to source and available evidence. Neither self-review nor a scoped secondary result by itself satisfies the full independent review gate; outstanding required evidence stays explicitly recorded. Missing required evidence keeps the overall review `REVIEW INCOMPLETE`, subject only to the owner-only exception below.
- **Dot/Dots:** coordinates verified owner messages and decisions. Relaying them does not confer authorship, independent review, signing or integration authority.
- **PR ownership:** one managing owner and one branch per PR; record the current owner on the PR. Only that owner and its assigned workers edit the branch; no competing edits. Queue at most one PR as ready for the next ownership handoff at a time. Separate research, preparation and review lanes may continue without competing edits. The handoff marker transfers ownership, and the receiving lead starts without a separate acknowledgment.
- **Handoff record:** before handing off or parking a draft, record its exact head, any reviewed revision and required merge trial, evidence and findings, missing or unavailable checks, outstanding decisions and whether it is ready for handoff or parked. Only when a PR is ready for its next ownership transfer, end the update with a separate marker as the last comment: the Second Lead posts `Codex Handoff`, which makes it the Lead's turn; the Lead posts `Claude Handoff`, which makes it the Second Lead's turn. A parked draft gets a factual status comment without a marker. The review verdict goes in the review report, not the marker. All existing review, test, signing and merge gates remain in force.

## Pipeline

| Step | What happens | Skill support | Output |
|---|---|---|---|
| 1. Requirements and domain | The owner states or approves a requirement. It is traced to a Master Directive section, roadmap milestone (P0–P9) or test-plan case. Terms are sharpened in the [glossary](../../GLOSSARY.md). Settled decisions in [ADRs](../adr/) are not reopened without the owner. | `grilling`, `domain-modeling` | An approved requirement, with glossary or ADR updates where a term or decision was sharpened. |
| 2. Interactive demo | Only when a significant layout or interaction choice is still open: a demo draws every option side by side. The agent builds its recommended option and posts the demo and its pick on the issue; the owner's feedback becomes a change. Work doesn't wait, unless the ticket asks for the owner's pick. | `z-stack:ui-demo` (from `/to-spec`, `/to-tickets` or `prototype`) | The pick and demo link, recorded in the spec, ticket or ADR. |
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

- **The reviewer did not implement the change.** Give them [the reviewer prompt](../INDEPENDENT-REVIEWER-PROMPT.md), the change (commit range or PR), the acceptance criteria and the reproducible checks. Agents use a fresh context in a separate worktree under `~/.cache/bdrpg/worktrees/`.
- **Evidence is executed, not read.** The reviewer runs the required checks and their own probes, and inspects the captures or the running application for visual work. Screenshots show appearance; behavior needs tests or traces. A completed green GitHub CI result may supply the identical check instead of a duplicate execution. Verify the actual checkout is the exact reviewed head or required merge trial; match the command, toolchain, target, features, profile and scope as applicable. Link the run, job and relevant completed steps or logs, and distinguish CI evidence from checks run by the reviewer. A green workflow label alone does not establish an omitted, skipped, interrupted or mismatched check. This does not waive the release build, native input and visual evidence, the reviewer's own probes, proof checker replays or owner signatures. In particular, a debug Desktop build/test does not establish the required release build or the separate `tools/verify-desktop.sh` result. Anything unavailable or uncertain is listed as such.
- **A check that stopped early is reported as interrupted**, with the reason if known. If no reason was recorded, rerun it once. If a safety or permission rule refused it, don't rerun or rework it: report the exact message to the owner. Between the Lead and Second Lead, any other check that stopped, or that one side has no way to run (for example, no display or tool), is recorded on the PR and the other lead takes it over. Its recorded result counts as evidence for that check, and the Lead's independent review still judges it.
- **Each finding has a severity, evidence, a remedy and a verdict.** The report ends with PASS, PASS WITH FOLLOW-UPS, CHANGES REQUIRED or REVIEW INCOMPLETE. REVIEW INCOMPLETE blocks closing the ticket until the missing evidence is obtained. Checks only the owner can do, such as on their own hardware, leave the ticket's acceptance once the managing agent files them in a `ready-for-human` issue and flags it to the owner; reviewers list them as limitations instead of returning REVIEW INCOMPLETE for them alone.
- **Critical and High findings block integration.** Medium findings are fixed, or deferred with a written justification and an issue. Low findings and suggestions with a clear fix are fixed on the same PR before merge. Defer one only when it needs an owner decision or falls outside the ticket, and say so before merging.
- **Corrections are reinspected.** After fixes for Critical, High or Medium findings, a new reviewer (not a follow-up message to the old one) checks the corrections against the findings. Rounds are named R1, R1b, … (implementation) or AR1, AR1b, … (architecture refactors).
- **Review discussion lives in the PR.** The managing agent posts each reviewer's report verbatim as a comment there, with the brief in a collapsed `<details>` block, and answers findings and corrections in the same thread. Reviewers return their report as their final answer and write no files.
- **The repository keeps a short summary.** When a review series ends, the managing agent writes `docs/reviews/<series>.md` (for example `R1.md`): one row per round with the reviewed commit, verdict and a link to the report comment; the fixes applied; each deferral with its justification or the issue that holds it; anything not yet reinspected; and the checkpoint. Design decisions go in the [decision register](../DESIGN-DECISIONS.md) or an [ADR](../adr/), not in the summary.
- **Evidence that a claim relies on** goes in `docs/reviews/evidence/<date>-<topic>/`.
- **Reviewers clean up before reporting.** They keep build directories and probe outputs in a `review-*` or `probe-*` directory under `~/.cache/bdrpg/`, not their session scratchpad, which `tools/clean-scratch.sh` may delete once nothing in it has changed for 24 hours. They delete them once the report records the hashes and results. They keep anything a claim depends on and name its path in the report, and the managing agent commits it to `docs/reviews/evidence/`.

## Scratch cleanup

`tools/clean-scratch.sh` lists BDRPG review and probe scratch with sizes and removes it only with `--apply` (`--help` lists the options). It looks only at this repository's session scratchpads under `/tmp/claude-$UID/` and at `review-*` and `probe-*` directories in `~/.cache/bdrpg/`, skips anything changed in the last 24 hours, and never deletes tags. It skips any session scratchpad or `review-*` or `probe-*` directory that is or holds a registered worktree, or has a `.git` file at most three levels below it (a worktree moved there by hand; `git worktree repair` reconnects one), and stops without removing anything if git can't list the worktrees. Worktrees still belong under `~/.cache/bdrpg/worktrees/`, not under those names. It also lists linked worktrees whose HEAD and reflog name only commits that are on `master` or reachable from the head of a merged or closed PR. It removes those only with `--worktrees --apply`, and keeps any that are locked, recently used, dirty, holding captures in `.evidence/`, holding another worktree or clone, in the middle of a rebase, merge or bisect, or holding `refs/worktree/` refs or files marked `assume-unchanged` or `skip-worktree`. Every other ignored file, such as build output or anything in `/lead/`, goes with the worktree, so keep nothing there that exists nowhere else. A worktree without commits of its own, such as a reviewer's, is listed as unused and never removed. With each worktree it removes, it deletes the local branch that was checked out there if the same rule holds for the branch and its reflog; it never deletes `master`, `z-stack-evidence` or any other branch.

PRs are squash-merged, so their commits never reach `master`. When a worktree has commits that aren't there, the script asks GitHub (`gh`, signed in) which PRs are merged or closed and fetches the PR heads into `refs/remotes/origin/pr/`, also when it only lists. If either fails, it says so and only commits on `master` count. An amend, rebase or reset leaves the old commits in the reflog, so a worktree with one that was never pushed to its PR is kept while any reflog entry names it.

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

Memory: run one Cargo command at a time with `CARGO_BUILD_JOBS=4`, and run stress probes under a cap (`systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- <cmd>`, so the kernel kills the probe, not the session). Concurrent Bevy builds and an unbounded probe each pushed swap past 90% on 2026-12-10, and systemd-oomd ended the agent's whole session both times.

To launch each part:

- **`walk`:** `cargo run --example walk -- archive 2 4 5 1`, and the other routes in the [README](../../README.md#run-the-rust-spatial-kernel).
- **Browser Workshop:** `python3 editor/build.py`, then open `target/Passage Workshop.html`.
- **Desktop editor:** `(cd desktop && cargo build --release --locked)` takes several minutes cold. Run `desktop/target/release/bdrpg-editor PROJECT_DIR` under a Wayland or X11 compositor; `walk create DIR` makes a project with both cardinal fixtures, and `cargo run --release --example dense_project -- DIR` makes the filled 128×128 map. `--map ID`, `--elevation N` and `--view X,Z,ZOOM` start in a given state for captures; `--bench pan|paint|walls|fill|paste` prints frame and commit timings. The built binary runs without the exports.

### Optional faster local desktop iteration (#365)

For repeated local editor changes, use incremental compilation at the ordinary release settings, in a separate target directory belonging only to this worktree. This is an opt-in iteration build, not a release verification or performance-sign-off build. [The #365 benchmark](https://github.com/TrainerX493/BDRPG/issues/365#issuecomment-8102644231) on `aac54f65` measured these warm compile/link medians (three trials per change, default features):

| Edit | Ordinary release | Incremental only | Speedup |
|---|---:|---:|---:|
| Desktop dialog | 17.41 s | 2.61 s | 6.7× |
| Desktop canvas math | 17.08 s | 3.83 s | 4.5× |
| Core crate | 26.42 s | 3.18 s | 8.3× |

The benchmark used an i7-1185G7 and the pinned Rust 1.100.1. Incremental-only setup took 29.24 s **after** making a private reflink copy of a warm release target; that excludes copying and is not the cold build time of an empty iteration directory. The restored target measured 2.64 GiB of apparent file size versus release's 2.29 GiB, including inherited files, and edit-build peak charged memory was 1.05 versus 0.89 GiB. Retaining both independent targets needs disk space; a fresh target may need several minutes to build. In the limited three-round paint benchmark, median drag frame time was 1.55 versus 1.54 ms and commit-to-view was 48.70 versus 43.97 ms. Use normal release for real-editor performance and all acceptance evidence.

Apply the existing provisioned-toolchain exports above. From the worktree root, with the single guarded build slot available, use the following. Check that your ordinary native Cargo configuration has no unrelated profile, Rust flags, `build.incremental`, `build.target` or `build.build-dir` overrides (check worktree/ancestor and Cargo home config as well as the environment); the measurements did not cover those. Do not add permanent profile or incremental settings to your shell or Cargo config.

```sh
(
    set -eu
    rust_pin=$(sed -nE 's/^channel = "([0-9]+\.[0-9]+\.[0-9]+)"$/\1/p' rust-toolchain.toml)
    test -n "$rust_pin"
    rust_version=$(rustup run "$rust_pin" rustc --version)
    printf '%s\n' "$rust_version"
    case "$rust_version" in
        "rustc $rust_pin "*) ;;
        *) echo "Wrong Rust toolchain" >&2; exit 1 ;;
    esac
    systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
        env -u CARGO_INCREMENTAL -u CARGO_PROFILE_RELEASE_INCREMENTAL \
        -u CARGO_BUILD_INCREMENTAL -u CARGO_TARGET_DIR -u CARGO_BUILD_TARGET_DIR \
        -u CARGO_BUILD_BUILD_DIR -u CARGO_BUILD_TARGET \
        CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true \
        rustup run "$rust_pin" cargo build --manifest-path desktop/Cargo.toml \
        --release --locked --offline --jobs 4 --config profile.release.incremental=true \
        --target-dir "$PWD/desktop/target-iteration"
)
```

The command changes only the incremental setting at the release profile, uses four jobs, offline locked dependencies and a 6 GiB/zero-swap scope. Cargo's incremental defaults can change effective codegen units; deliberately leave the unit count unspecified (the benchmark's fixed-16 control was slower). The environment changes and Cargo configuration override apply to this invocation only. If the pin, cache or guard is unavailable, stop rather than building outside the guard. Do not run another Cargo command concurrently or share/symlink the iteration target between worktrees or with the ordinary target.

Launch the resulting **iteration** editor explicitly from the same worktree (after a successful build):

```sh
desktop/target-iteration/release/bdrpg-editor PROJECT_DIR
```

On first adoption, record the actual setup time and available disk space, check the expected binary exists and opens a disposable project, and compare a real small edit/rebuild with an unchanged invocation (check Cargo's compile/link output, not only elapsed time). Restore only your own trial edit. Verify the iteration target is ignored and ordinary `desktop/target` is not used by the iteration command. Repeat measurements on your hardware if choosing another optimization setting. The iteration directory is disposable; remove just that directory with `cargo clean --manifest-path desktop/Cargo.toml --target-dir "$PWD/desktop/target-iteration"` using the pinned toolchain when no build is running. Scratch/worktree cleanup may remove it along with its worktree; do not keep unique evidence there.

**Normal work remains unchanged:** use ordinary release settings and a non-iteration target (normally `desktop/target`) for the release build, type checks, `tools/verify-desktop.sh`, native checks and performance evidence. Leave CI's `CARGO_INCREMENTAL=0` and other settings alone. Defer editor-only optimization level 1 (at most another 0.8 s faster on the reported edit medians), fixed codegen units, global profile changes, a separate root-workspace study, broader runtime/refactor benchmarks and narrowing `desktop/build.rs` source watches. The watch preserves capture provenance; avoid rewriting unchanged source, rather than narrowing it without validation.

## Local preflight before push and review

Before pushing Rust changes, check formatting in each affected workspace. Before asking for independent review, run the applicable type checks below. Pick checks by the affected targets, not just by the changed file: shared kernel, editor-model or toolchain changes can affect both workspaces. The root workspace does not include `desktop/`.

The Second Lead's preflight is formatting and self-review only. It then pushes, lists the type checks, builds and tests as left to the Lead, and hands off. The Lead runs them under the same memory limits. They were never started, so the stopped-check rule doesn't apply to them.

Apply the `CARGO_HOME`, `RUSTUP_HOME` and `PATH` exports from [Developer setup](#developer-setup) for your already-provisioned toolchain and dependency cache. Use the equivalent paths if yours differ; do not run the setup's install or fetch commands during preflight.

Keep each worktree's own Cargo target output, using its default target directories or a dedicated `CARGO_TARGET_DIR`. Give each disposable control a fresh target directory, even when its package name and version match the clean example. The registry cache may be shared, but target output must not be shared between specimens.

From the candidate worktree root, use the installed Rust version from [rust-toolchain.toml](../../rust-toolchain.toml). Confirm the reported version matches before continuing. Keep Cargo offline, run one Cargo command at a time, and use the [guarded build slot](#developer-setup) for builds and type checks (four jobs, 6 GiB, no swap).

```sh
rust_pin=$(sed -nE 's/^channel = "([0-9]+\.[0-9]+\.[0-9]+)"$/\1/p' rust-toolchain.toml)
rustup run "$rust_pin" rustc --version
export CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true
```

| Check | Command from the worktree root |
|---|---|
| Root workspace format | `rustup run "$rust_pin" cargo fmt --all -- --check` |
| Desktop format | `(cd desktop && rustup run "$rust_pin" cargo fmt -- --check)` |
| Native kernel | `rustup run "$rust_pin" cargo check --locked --offline -p bdrpg --all-targets` |
| Native editor model | `rustup run "$rust_pin" cargo check --locked --offline -p editor-model --all-targets` |
| Desktop, default features | `(cd desktop && rustup run "$rust_pin" cargo check --locked --offline --all-targets)` |
| Desktop, when `remote` is affected | `(cd desktop && rustup run "$rust_pin" cargo check --locked --offline --all-targets --features remote)` in addition to the default check |
| Workshop's Rust/Wasm library | `rustup run "$rust_pin" cargo check --locked --offline -p bdrpg --lib --target wasm32-unknown-unknown` |

Use `--lib`, `--example NAME` or `--test NAME` instead of `--all-targets` if the change is confined to that target. Run the affected optional features explicitly with `--features NAME`; a default check does not cover an opt-in feature. A formatting failure reports a diff without rewriting the files. `cargo check` type-checks the selected configuration; it does not run tests or replace an actual build. A Desktop check need not start the editor.

For changed Bend sources, check the exact entry and its import closure before review. Verify the package's source manifest or record and recheck the digests for a new candidate. Use the executable and adjacent Base identified by the [applicable tool lock](../FORMAL-VERIFICATION.md#toolchain-for-new-verification-work). Stage only those sources in disposable scratch, preserving package paths and using the isolated offline environment in the [current toolchain instructions](../../verification/toolchains/bend-2.0.41/README.md#replay-one-manifest-entry). From the staged entry's directory, invoke the verified absolute executable with telemetry disabled:

```sh
BEND_NO_TELEMETRY=1 "$BEND" "$ENTRY_BASENAME" --check-only
```

Record this as a frontend syntax/type result only. Do not start Lean or use `--verdict` for this step. The proof, intended-failure controls, independent review and exact-law signatures still follow the [formal verification rules](../FORMAL-VERIFICATION.md).

Report the exact revision, whether the tree was dirty (and which patch was checked), commands, exit results and anything not run. If a pinned tool, cache, required target or guarded slot is unavailable, record the check as not run rather than installing, switching tools or running unguarded. A green preflight is early feedback, not a replacement for the full suite or GitHub Verify.

## Full verification suite

Run `tools/verify.sh` from any directory. It checks the pinned toolchain, the Bend proof-source bytes (without running BendTT) and formatting, then runs Clippy with `-D warnings` for the host and wasm32, the workspace tests in debug and release, the tests for the mutation-report summary (`tests/mutants-report.py`) and for the native check's reports (`tests/native-check.py`), the workshop build and Node tests, the README's `walk` routes and the `reachability` reports against their expected output, and the scratch-cleanup fixture test. It stops at the first failing step, names it and exits 1.

[CI](../../.github/workflows/verify.yml) runs the suite on every push and pull request, then opens the built workshop page in real Chromium with the Playwright tests in `tests/browser`. To run those yourself after the suite: `npm ci`, `npx playwright install chromium` once (add `--with-deps` on a Linux machine without the browser's system libraries), then `npm run test:browser`. CI also [checks, builds and tests the desktop editor](../../.github/workflows/desktop.yml) weekly and when the editor, the kernel or the toolchain pin changes.

When a change alters a route on purpose, update the expected output in the script and the README together. After a release desktop build, run `tools/verify-desktop.sh` on Linux to check batched pointer and modifier input and the folder picker against an isolated portal. It needs dbus-run-session and PyGObject. Desktop editor changes also need an input check of painting, panning and zoom: run [`tools/native-check.py`](../agents/z-stack.md#choosing-a-native-editor-check) last, on a release build of the change merged with current master. Bend claims follow the [feasibility gate](../FORMAL-VERIFICATION.md).

[Mutation testing](../../.github/workflows/mutants.yml) runs weekly and on demand from the Actions tab. cargo-mutants makes small changes to the kernel and the editor model and lists each change that no test caught. The mutants are split round-robin across eight shards that run side by side, each with a 100-minute budget inside its 120-minute job limit (#76). The `report` job's summary adds up all shards and lists every survivor; each shard's own summary and its `mutants-shard-N` artifact (`run.json` and `mutants.out`) cover that shard. The first ten survivors of each shard also show as warnings in the run's annotations. A shard that runs out of budget is stopped, reports the mutants it finished and fails, and the report names it, as it names a shard that failed or uploaded nothing, so a red run can still be read (a run cancelled by hand or by a newer push gets no combined report); mutants a shard did not reach were not tested. The tables give each shard's minutes, and the summary notes any shard that finished but took more than 70% of its budget; when that happens, add shards: list 1 to N in the matrix and set `SHARD_COUNT` to N. A run started by hand on master waits for a weekly run that is still going, while a newer push to a pull request cancels its older run. `tools/mutants-report.py` writes the summaries, and `tests/mutants-report.py` tests it in `tools/verify.sh`; a change to the script alone doesn't start the workflow, so start it from the Actions tab to see a change on real results. A surviving mutant points at a test worth writing, not at a bug. Survivors in `src/passage.rs` may already be caught by the Node workshop tests, which cargo-mutants does not run, so check those first: apply the change, then run `python3 editor/build.py && node tests/workshop.mjs`. Each mutant also runs only against its own package's tests, so a survivor in the kernel (`bdrpg`) may be caught by the editor model's tests, and the other way round: confirm one with `cargo mutants --workspace --test-workspace=true -F <regex>`, for example `-F 'Project::rename_map'`, before writing a duplicate test. [`.cargo/mutants.toml`](../../.cargo/mutants.toml) leaves out `src/workshop_abi.rs`, whose wasm exports are tested almost only by the Node workshop tests, so every mutant there would show as surviving; those tests do not catch them all, so check a change there by hand the same way. It also leaves out the cleanup of the shared test helper `TestDir`. To check one file locally, run `cargo install --locked cargo-mutants@27.1.0`, then `cargo mutants --workspace -f <file>`. Add `-F <regex>` to keep only the mutants whose names, as `cargo mutants --list` prints them, match, such as a function's name.

## Checkpoints

- Commit on a branch created from the integration branch, `master` (the default branch).
- Mark work awaiting review "(review pending)" in the commit subject.
- Tag a reviewed, stable state `checkpoint/<topic>`.
- Keep implementation corrections, repository organization and architecture refactors in separate commits, so each can be recovered on its own.
- **One branch per PR.** Never open a second PR from a branch that already has one.
- **Merged PRs.** GitHub automatically deletes a merged head branch in this repository and retargets open PRs based on it. A fork's branch follows the fork's own setting, so don't report it deleted.
- **PRs closed without merging.** Delete the head branch only when it belongs to this repository (`gh pr view <n> -R TrainerX493/BDRPG --json headRepositoryOwner --jq .headRepositoryOwner.login` prints `TrainerX493`) and no open PR uses it as its base (`gh pr list -R TrainerX493/BDRPG --state open --base <branch>` is empty). Name every ref in full, so the push fails if the branch moved or is gone and can never touch a tag: `git push --force-with-lease="refs/heads/<branch>:<PR head>" git@github.com:TrainerX493/BDRPG.git --delete "refs/heads/<branch>"`. The lease only adds that check; it is not a force-push. Leave branches in forks alone.
- **Local worktrees and branches.** Leave them to `tools/clean-scratch.sh --worktrees --apply` rather than removing them by hand. It keeps any worktree that is locked, recently used, dirty, holding `.evidence/` or another worktree or clone, in the middle of a git operation, or whose HEAD or reflog names a commit that is neither on `master` nor in a merged or closed PR, and deletes a removed worktree's local branch by the same rule ([§ Scratch cleanup](#scratch-cleanup)).
- Never delete `master`, `z-stack-evidence` (every PR evidence image is pinned to a commit there) or tags; a ruleset blocks deleting the first two. Never rewrite published history, force-push, or delete any other branch without the owner's permission.

## Skills

### Sources

| Collection | Maintained at | Installed with | Installed revision |
|---|---|---|---|
| Engineering skills | Fork [TrainerX493/skills](https://github.com/TrainerX493/skills) of [mattpocock/skills](https://github.com/mattpocock/skills), clone at `~/Projects/skills` | skills.sh: canonical copies in `~/.agents/skills`, linked into `~/.claude/skills` | 2026-12-22 · `49eb2ec` (upstream `6634aff` plus the Z-Stack hooks and a shorter `pr` body) |
| Z-Stack | Fork [TrainerX493/z-stack](https://github.com/TrainerX493/z-stack) of [duolahypercho/z-stack](https://github.com/duolahypercho/z-stack), clone at `~/Projects/z-stack` | Claude Code and Codex plugin `z-stack@z-stack` from the fork's marketplace; pi package `git:github.com/TrainerX493/z-stack` | 2026-12-23 · `87e75d4`, version `0.10.0-fork.2` (upstream `0371b3c` plus the fork changes, without its 3D asset and lookdev skills) |
| `bdm-editor-audit` | This repository, [.claude/skills/bdm-editor-audit/](../../.claude/skills/bdm-editor-audit/) | Discovered by Claude Code in this repository only | Versioned with BDRPG |

Each fork's `FORK.md` lists its changes and update steps; after an update, record the new revision in the table above. Both forks are public, so they hold only project-neutral changes; BDRPG-specific rules live in [docs/agents/](../agents/). The engineering-skill hooks act only in repositories with `docs/agents/z-stack.md`, so other projects keep upstream behavior. The Z-Stack fork's changes apply everywhere but are generic: native-app capture guidance, commit-pinned links and no bundled provider (its `FORK.md` lists them). Each clone's `upstream` remote is fetch-only. Never push to the original authors' repositories.

### Owner approval

The owner approves publishing evidence outside this repository and connecting any external provider. A full `bdm-editor-audit` runs only when the owner or lead asks. `z-stack:game-audit` and `z-stack:ambitious` aren't used for BDRPG unless asked.

Don't edit installed copies. Change a skill in its fork (or, for project rules, in [docs/agents/](../agents/)), push, and reinstall.
