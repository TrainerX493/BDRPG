# Working on the BDRPG World Editor

The [Master Development Directive](docs/MASTER-DEVELOPMENT-DIRECTIVE.md) sets what to build. Owner decisions in the [decision register](docs/DESIGN-DECISIONS.md) amend it and win where the two differ. Read the Master sections your task touches; §20's kickoff steps of 2026-12-04 are done; its report at the end of each checkpoint still applies. The [development workflow](docs/development/WORKFLOW.md) sets how work moves from requirement to merge, and wins over the Master's process sections (§15–§17). Skills support these rules; they do not replace them.

- Preserve the native Rust kernel, the two cardinal fixtures ([Cardinal](fixtures/cardinal.rs) and [Archive](fixtures/door_and_shortcut.rs)) and the Browser Workshop, whose historical files, eight-direction brushes and movement stay as compatibility fixtures ([ADR 0015](docs/adr/0015-browser-workshop-compatibility-fixture.md)).
- Keep the GUI and games outside the authoritative model, make authored changes through commands, and preserve IDs through migrations. Before changing the kernel, spatial contracts or persistence, read the [data model](docs/DATA-MODEL.md), the [architecture](docs/ARCHITECTURE.md) and the [ADRs](docs/adr/). The Lead (Claude) owns these contracts and persistence: change them only as your brief allows. [WORKFLOW § Roles and handoffs](docs/development/WORKFLOW.md#roles-and-handoffs) covers only work shared between Claude in Claude Duet (the Lead) and Dot with its Codex (the Second Lead). Sessions the owner runs directly, such as Codex, Claude or Pi through T3 Code, don't follow it. Test-only code that is off in normal builds is not a contract change: it needs independent review, not owner approval.
- Trace each task to a Master section, [roadmap](docs/ROADMAP.md) milestone or [test-plan](docs/TEST-PLAN.md) case. Read the [editor UI](docs/UI.md) before changing the editor's layout or controls, and the [Bend feasibility gate](docs/FORMAL-VERIFICATION.md) before making a proof claim.
- **Every change to code, tests, fixtures or the contract docs (the Master, data model, architecture and ADRs) needs an independent review before it counts as done.** Typo and link fixes don't. Give a fresh reviewer the [reviewer prompt](docs/INDEPENDENT-REVIEWER-PROMPT.md), the change, its acceptance criteria and the checks. [WORKFLOW § Independent review](docs/development/WORKFLOW.md#independent-review) sets what blocks and what gets rechecked.
- Follow [WORKFLOW § Developer setup](docs/development/WORKFLOW.md#developer-setup) for builds: Cargo under `~/.cache/bdrpg/cargo`, one Cargo command at a time with `CARGO_BUILD_JOBS=4`, and stress probes under the `systemd-run` memory cap. Concurrent builds have gotten the agent's whole session killed.
- Work in a worktree under `~/.cache/bdrpg/worktrees/`, not the main checkout; `review-*` and `probe-*` names in `~/.cache/bdrpg/` are reserved for disposable scratch. Commit, push and open draft PRs without asking. Merge (for Lead and Second Lead work, only the Lead does) once the required review and any reinspection have passed (PASS or PASS WITH FOLLOW-UPS; REVIEW INCOMPLETE blocks except for owner-only checks filed in a flagged `ready-for-human` issue), every Critical and High finding is fixed, every Medium is fixed or deferred in writing, and CI is green. Clean up branches as [WORKFLOW § Checkpoints](docs/development/WORKFLOW.md#checkpoints) says. Pushing branches and posting to this repository's PRs, issues and `z-stack-evidence` branch is normal work, not publication. The repository is public, so check everything you post for secrets and personal data first.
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
