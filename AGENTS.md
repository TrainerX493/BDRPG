# Working on the BDRPG World Editor

The [Master Development Directive](docs/MASTER-DEVELOPMENT-DIRECTIVE.md) sets what to build. Owner decisions in the [decision register](docs/DESIGN-DECISIONS.md) amend it and win where the two differ. Read the Master sections your task touches; §20 was the one-time kickoff order of 2026-12-04 and is done. The [development workflow](docs/development/WORKFLOW.md) sets how work moves from requirement to merge, and wins over the Master's process sections (§15–§17). Skills support these rules; they do not replace them.

- Preserve the native Rust kernel, the two cardinal fixtures ([Cardinal](fixtures/cardinal.rs) and [Archive](fixtures/door_and_shortcut.rs)) and the Browser Workshop, whose historical files, eight-direction brushes and movement stay as compatibility fixtures ([ADR 0015](docs/adr/0015-browser-workshop-compatibility-fixture.md)).
- Keep the GUI and games outside the authoritative model, make authored changes through commands, and preserve IDs through migrations. Before changing the kernel, spatial contracts or persistence, read the [data model](docs/DATA-MODEL.md), the [architecture](docs/ARCHITECTURE.md) and the [ADRs](docs/adr/). The lead, the planning agent the owner works with outside this repository, owns these contracts and persistence: change them only as your brief allows. Test-only code that is off in normal builds is not a contract change: it needs independent review, not owner approval.
- Trace each task to a Master section, [roadmap](docs/ROADMAP.md) milestone or [test-plan](docs/TEST-PLAN.md) case. Read the [editor UI](docs/UI.md) before changing the editor's layout or controls, and the [Bend feasibility gate](docs/FORMAL-VERIFICATION.md) before making a proof claim.
- **Every change to code, tests, fixtures or the contract docs (the Master, data model, architecture and ADRs) needs an independent review before it counts as done.** Typo and link fixes don't. Give a fresh reviewer the [reviewer prompt](docs/INDEPENDENT-REVIEWER-PROMPT.md), the change, its acceptance criteria and the checks. [WORKFLOW § Independent review](docs/development/WORKFLOW.md#independent-review) sets what blocks and what gets rechecked.
- Follow [WORKFLOW § Developer setup](docs/development/WORKFLOW.md#developer-setup) for builds: Cargo under `~/.cache/bdrpg/cargo`, one Cargo command at a time with `CARGO_BUILD_JOBS=2`, and stress probes under the `systemd-run` memory cap. Concurrent builds have gotten the agent's whole session killed.
- Work in a worktree under `~/.cache/bdrpg/`, not the main checkout. Commit, push and open draft PRs without asking. Merge once the independent review passes with no open Critical, High or Medium finding and CI is green, then delete the PR's branch and worktree. Pushing branches and posting to this repository's PRs, issues and `z-stack-evidence` branch is normal work, not publication.
- Stop only for something the owner must do or decide, and name it at the top of your report. If nothing is needed from the owner, carry on to the next step.

## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues for TrainerX493/BDRPG, via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Each issue gets `bug` or `enhancement` and one state label, used verbatim: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human` or `wontfix`. See `docs/agents/triage-labels.md`.

### Evidence (Z-Stack)

Unresolved UI choices, before/after evidence, PR evidence and editor audits follow the [Z-Stack evidence policy](docs/agents/z-stack.md). Run native editor checks on a private headless Sway display ([choosing a check](docs/agents/z-stack.md#choosing-a-native-editor-check)), and use the owner's desktop only when the owner asks. [Remote control](docs/agents/remote-control.md) drives the editor through Bevy messages, not OS input: use it for state and screenshots, never as a real-input check.

### Domain docs

Single-context: root `GLOSSARY.md` plus `docs/adr/`. See `docs/agents/domain.md`.
