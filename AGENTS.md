# Working on the BDRPG World Editor

Preserve the native Rust kernel, both cardinal fixtures and the browser workshop. Read the [approved Master Development Directive](docs/MASTER-DEVELOPMENT-DIRECTIVE.md) in full. It supersedes conflicting Initial Directive and workshop requirements. Read the [Independent Reviewer Prompt](docs/INDEPENDENT-REVIEWER-PROMPT.md) and give it to every independent implementation reviewer. Use the [decision register](docs/DESIGN-DECISIONS.md) for the evidence behind each decision and the [audit register](docs/AUDIT-FOLLOW-UP.md) for outstanding work.

- Keep construction, graph connectivity, physical space, runtime permissions and camera presentation independent. Use commands for authored changes and a compiled revision for exploration. Keep games and the GUI outside the authoritative model.
- Preserve the workshop's historical files, eight-direction brushes and movement behavior as compatibility fixtures. Use the Master’s integer displacement vectors on a configurable subgrid for directional construction. Nominal compass labels do not determine geometric endpoints.
- Read the [data model](docs/DATA-MODEL.md) and [architecture](docs/ARCHITECTURE.md) before changing spatial contracts or persistence. The lead owns these contracts, persistence and integration. Label cardinal records by version and preserve IDs during migration.
- Follow the [roadmap](docs/ROADMAP.md) and [test plan](docs/TEST-PLAN.md). Use the [UI workflow](docs/UI.md) for editor changes and the [Bend feasibility gate](docs/FORMAL-VERIFICATION.md) for proof claims.
- **Every coherent implementation task requires independent review before completion.** Give a separate review agent the change, its acceptance criteria and reproducible checks. Request findings on correctness, edge cases, clarity, architecture, performance, tests, formal claims, usability and observable visual behavior where applicable. Record findings and evidence, fix defects, and submit corrections for independent reinspection. Require the prompt’s severity, evidence, remedy and verdict. Critical and High findings block integration. Correct Medium findings or document the justification for deferral. Identify unavailable evidence and record a recoverable checkpoint.

Follow the [development workflow](docs/development/WORKFLOW.md) from requirement to integration. Skills support these rules; they do not replace them.

## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues for TrainerX493/BDRPG, via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

The five canonical labels are used verbatim: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Evidence (Z-Stack)

Unresolved UI choices, before/after evidence, PR evidence and editor audits follow the [Z-Stack evidence policy](docs/agents/z-stack.md). It supplements the mandatory independent review and never replaces it.

To check a change in the running desktop editor (screenshots, keys, mouse input), use its opt-in remote control: see [docs/agents/remote-control.md](docs/agents/remote-control.md).

### Domain docs

Single-context: root `GLOSSARY.md` plus `docs/adr/`. See `docs/agents/domain.md`.
