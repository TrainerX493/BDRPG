# Manager handoff · 2026-12-06

This hands off BendyDungeonMaker after the stabilization and engineering-setup directive. The next major feature milestone (P2, editor shell) has **not** been started. Everything below was observed on the development host (x86_64 Linux, Intel Iris Xe, Mesa 26.3.1) unless marked otherwise.

## 1. Verified revision and branch

| Item | Value |
|---|---|
| Repository | `TrainerX493/BDRPG` (GitHub) |
| Stabilization | PR #19, merged into `master` on 2026-12-06 at the owner's request. Reviewed head tagged `checkpoint/handoff-2026-12-06` → `4ec1c29`. |
| Stage 1 checkpoint | tag `checkpoint/stage1-stabilized` → `cda33f9` (kernel corrections, reviewed R1–R1d) |
| Repository organization | `30fb0b8` (skills config, glossary, ADRs), `4578f0c` (backlog links), plus this handoff and the workflow doc |
| Architecture refactor 1 | `a1988d9` (collision module) and its AR1 corrections, reviewed as AR1 and reinspected as AR1b |
| Engineering setup | PR #23 (Z-Stack, the skill forks, `bdm-editor-audit`), merged as `67a12d8` after reviews Z1–Z1e. |
| Workflow updates | PR #24 (`ed43f4e`, review reports on PRs) and `be7eb75`, `e95dcf6`, `808dab2` (PRs only on request, the short PR body, fork revisions). |
| Branches | Only `master` and `z-stack-evidence`. Finished branches are merged and deleted; each PR keeps its final head as `refs/pull/<n>/head`. `z-stack-evidence` holds PR screenshots pinned by commit, so deleting it would break them. |
| Default and integration branch | `master`, which now contains all of the above. **Start new work from `master`.** Before the merge it was `f5d8d0d`; run `git pull` if your local copy is older. |

## 2. Milestone status

From the [roadmap](../ROADMAP.md):

- **P0 · feasibility: open.**
  - Done: Rust and Wasm build. The Bevy 0.20 / bevy_egui 0.43.1 desktop probe builds and opens a window ([screenshot](../reviews/evidence/2026-12-05-desktop-probe-window.png)).
  - Open:
    - Pointer input on the probe has never been checked (#4).
    - Bend 2 isn't installed, and zero proofs have been checked (#2, #3).
    - The toolchain isn't pinned (#1).
- **P1 · spatial kernel and persistence: open.**
  - Done: transactional editing, canonical boundaries, compiled revisions, project v1 with cardinal map v2, migration of v1 maps with a create-only backup, ID retirement (A06), physical traversal verdicts (A02) and straight stair flights (A03, partial).
  - Open: audit rows A03, A07, A09 and A13–A16 ([audit register](../AUDIT-FOLLOW-UP.md)), tracked as issues #5–#17, plus CI (#18).
- **P2–P9: not started**, as directed.

## 3. Engineering skills and configuration

- **Engineering skills** come from the fork [TrainerX493/skills](https://github.com/TrainerX493/skills) of mattpocock/skills, installed through skills.sh into `~/.agents/skills` with links in `~/.claude/skills`. Upstream base `3e16bfa`; the fork adds opt-in Z-Stack hooks to `pr`, `to-spec`, `to-tickets`, `implement`, `implement-spec`, `code-review` and `prototype`. The hooks are dormant in repositories without `docs/agents/z-stack.md`. The fork also rewrites `pr` to a short body: the problem, the fix, evidence, `Closes #n`, then the model and harness. Its optional visuals for the fix are in `visuals.md`.
- **Z-Stack** comes from the fork [TrainerX493/z-stack](https://github.com/TrainerX493/z-stack) of duolahypercho/z-stack, installed as the Claude Code plugin `z-stack@z-stack`, version `0.6.6-fork.4`. The fork adds generic native-app guidance to `ui-demo`, `evidence` and `pr-evidence`, commit-pinned evidence URLs, and no external provider in Claude Code (the ElevenLabs MCP entry was removed; the unused Antigravity manifest keeps it, as upstream). `game-audit` and `bird` are unchanged.
- **`bdm-editor-audit`** lives in this repository at [.claude/skills/bdm-editor-audit/](../../.claude/skills/bdm-editor-audit/). It audits BDRPG as an editor and spatial runtime and grades requirements NOW, LATER or EXCLUDED; it never treats missing game systems as defects.
- Revisions, update steps and which skills start automatically, by slash command or after owner approval are in the [workflow](WORKFLOW.md#skills). Each fork's `FORK.md` lists its changes.
- `/setup-matt-pocock-skills` was run with these settings:
  - Issue tracker: GitHub Issues on `TrainerX493/BDRPG`.
  - Triage labels: the canonical five.
  - Domain docs: single-context, with root `GLOSSARY.md` and `docs/adr/`.
  - The existing `AGENTS.md` stays canonical.
- Repo configuration lives in [docs/agents/](../agents/) (issue tracker, triage labels, domain, [Z-Stack evidence](../agents/z-stack.md)) and the "Agent skills" block of [AGENTS.md](../../AGENTS.md).
- **Evidence.** Native screenshots come from `tools/capture-native.sh` (Hyprland and grim) until the in-app capture command exists. Evidence is published to the `z-stack-evidence` branch and linked by commit SHA, so older reports keep their exact images. See [z-stack.md](../agents/z-stack.md) for what each kind of change must show.
- **Pull requests** open only when you ask, directly or through a skill you started. Reviewer reports go on the PR as comments, and the lead writes a short summary in `docs/reviews/` ([workflow](WORKFLOW.md#independent-review)).
- **Adoption PR:** #23 brought this in. Follow-ups: #21 (in-app capture command with fixture, camera, seed and scale flags), #22 (recordings and traces, blocked by #21), #20 (scratch cleanup).

## 4. Issue tracker and triage workflow

- **Issues:** [GitHub issues](https://github.com/TrainerX493/BDRPG/issues) #1–#18, in milestones "P0 · feasibility" and "P1 · spatial kernel and persistence".
- **Blocking:** native "blocked by" edges. A ticket can start when it has no open blockers: `gh api repos/TrainerX493/BDRPG/issues/<n> --jq .issue_dependencies_summary.blocked_by` returns 0.
- **Labels:** each issue has `bug` or `enhancement` plus one state label. `ready-for-human` marks your decisions and the hands-on pointer check.
- **Ticket contents:** each ticket states its kind (defect, unconfirmed defect, missing tests, incomplete implementation, research, environmental blocker, decision or process improvement) and cites its audit row, roadmap phase or test case.
- **Closing:** an issue closes only after independent review, with a comment linking the review summary and the verifying commit.
- **The full pipeline** (requirement → spec → tickets → triage → implementation → testing → review → integration → documentation) is in [WORKFLOW.md](WORKFLOW.md).

## 5. Glossary and ADRs

- [GLOSSARY.md](../../GLOSSARY.md) holds the canonical domain terms. It reconciles the owner's draft with these answers:
  - Spatial State vs State Variant.
  - Map Variant kinds: Presentation, State and Structural.
  - Runtime State includes Camera State.
  - Movement Mode, Traversal Profile and Collision Profile are distinct.
  - Cell vs Floor, Surface vs Structural Tile.
- [docs/adr/](../adr/) holds ADRs 0001–0016, the settled decisions with superseded options. Rationale that wasn't preserved in the record is marked as such rather than invented. The evidence behind each decision is in the [decision register](../DESIGN-DECISIONS.md).
- The [Master Development Directive](../MASTER-DEVELOPMENT-DIRECTIVE.md) overrides both.

## 6. Architecture and module ownership

The **lead** (integrating agent or owner) owns spatial contracts, persistence and integration ([AGENTS.md](../../AGENTS.md)).

| Module | Responsibility |
|---|---|
| `src/spatial.rs`, `src/metrics.rs` | Cells, edges, headings, elevation; configurable `Dimensions` (bounded to 100 m, step ≥ 1 mm) |
| `src/dungeon.rs` | Authored map, `Edit` commands, transactions (`edited`), undo history, per-namespace ID allocation and retirement |
| `src/layout.rs` | Integer subgrid, independent custom surfaces and anchors (ADR 0003) |
| `src/navigation.rs` | `compile`: plan boundaries, generated walls, links from authored records only, physical `Traversal` verdicts, stair flights and budget, `Preview` and `FollowError` |
| `src/navigation/collision.rs` | Private collision module: swept body box against compiled solids (AR1) |
| `src/records.rs`, `src/project.rs`, `src/storage.rs` | Record conversion, directory projects (project v1, cardinal v2, v1 migration), atomic save and create-only backup |
| `src/movement.rs`, `src/passage.rs`, `src/workshop_abi.rs` | Legacy Browser Workshop movement and the Wasm ABI. The Browser Workshop is a compatibility fixture (ADR 0015) |
| `editor/` | Browser Workshop source, built into `target/Passage Workshop.html` |
| `spikes/desktop` | Bevy/egui desktop probe, kept outside the kernel (ADR 0013) |
| `verification/` | Shared route and passage fixtures, `PROOF.bend` |

See [ARCHITECTURE.md](../ARCHITECTURE.md) and [DATA-MODEL.md](../DATA-MODEL.md) for the contracts.

## 7. Audit corrections and architecture refactors

- **Stage 1 (kernel):**
  - Physical traversal verdicts are separate from link existence and permission, with `FollowError` checked in this order: MissingLink, WrongOrigin, Blocked or AbstractStair, Denied.
  - Allocation high-water marks give ID retirement across delete, undo, reject and reload.
  - Cardinal map v2 with `spatial` records, and v1 migration with a create-only `project.pre-v2.json` backup published by hard link.
  - Positional v1 manifests are restored.
  - Dimensions are bounded.
  - Stair flights: per-flight cap of 1024 risers; per-map budget of 4096 risers with a distinct `StairBudgetExceeded` cause and a prefix rule in transition-ID order. That gives 341 default one-storey flights.
  - Details: [audit register](../AUDIT-FOLLOW-UP.md), [R1 summary](../reviews/R1.md).
- **Architecture review (Stage 5):** 9 candidates were presented to the owner, who chose candidate 1 first.
  - **AR1 · collision module** (`a1988d9` plus corrections): the obstruction sweep moved out of `compile` into a deep private module (`insert`, `at`, `sweep`). This sets up #8 (earliest obstruction) and #9 (spatial index). Its contract: all insertions precede the first query, and insertion order is part of the interface and the tie-break for the reported obstruction.
  - AR1 changed no behavior: compiled output and every follow result are byte-identical to `4578f0c` across 7,300 seeded random maps from the lead's and reviewer's probes (stacked levels, long stairs, non-default dimensions, budget-refused runs). The probes detect scan-order, earliest-contact and segment-order mutations.
- **Candidates proposed but not implemented:**
  - Strong: 2 (one identity module for all allocation namespaces, the prefactor for #15 S1), 3 (one map-loading path through the transaction rules, with typed errors) and 5 (unit conversion through `Dimensions`; `Elevation::meters` and `Cell::center_meters` silently assume default dimensions).
  - Worth exploring: 4 (Stair module, after the decisions in #10 and #12), 6 (storage owns the whole backup), 7 (thin the Browser Workshop Wasm adapter) and 8 (strict correspondence fixture schema).
  - Speculative: 9 (wire format defined in one place).
  - The report was a temporary file. To reproduce it, run `/improve-codebase-architecture` again.

## 8. Verification results

On the handoff head, with the commands in [WORKFLOW.md](WORKFLOW.md#full-verification-suite):

| Check | Result |
|---|---|
| `cargo fmt --check` | pass |
| strict Clippy, native and wasm32 | pass, no warnings |
| `cargo test` debug and release (`-D warnings`) | 56 passed: 10 lib (8 collision), 11 kernel, 4 layout, 1 movement_routes, 10 project, 4 storage, 4 structural_history, 12 traversal |
| Browser Workshop build, `node tests/workshop.mjs`, `node tests/workshop-ui.mjs` | built; 13 + 10 pass (simulated DOM) |
| `walk` routes | unchanged; `archive 5` from the start reports no connection |
| Desktop probe | built and opened a window on 2026-12-05; **pointer input not verified** (#4) |
| Bend 2 | **not available**; no proofs checked (#2) |

## 9. Review findings and resolutions

| Review | Subject | Verdict | Outcome |
|---|---|---|---|
| R1 | Stage 1 kernel (`3ed9832`) | CHANGES REQUIRED (5 Medium) | M1, M3, M5 fixed; M2 deferred to A13 and M4 to A14, both with evidence |
| R1b | R1 corrections | PASS WITH FOLLOW-UPS | N1 Medium fixed |
| R1c | R1b corrections | PASS WITH FOLLOW-UPS | F1 Medium fixed (distinct budget cause) |
| R1d | R1c corrections | PASS WITH FOLLOW-UPS | Low only (G1–G3), corrected; reinspected in Stage 7 |
| AR1 | Collision module (`a1988d9`) | PASS WITH FOLLOW-UPS (Low only) | L1–L3 fixed, S1–S2 adopted ([summary](../reviews/AR1.md)) |
| AR1b | AR1 corrections (`a5fe3ae`) | PASS WITH FOLLOW-UPS | All five AR1 findings resolved; byte-identical to `4578f0c` on 9,300 maps. N1 (Low, probes not durable) fixed by committing them to [evidence](../reviews/evidence/2026-12-06-AR1-probes/). |
| S7 | Repository organization, backlog, docs, R1d corrections | PASS WITH FOLLOW-UPS | M1–M3 and L1–L10 fixed ([summary](../reviews/S7.md)). |
| S7b | S7 corrections (`4a9a550`) | PASS WITH FOLLOW-UPS | Low-only follow-ups corrected in `61dec6c`, not yet independently reinspected. |
| Z1–Z1e | Z-Stack and engineering-skill integration (PR #23) | PASS WITH FOLLOW-UPS, then four reinspections, each PASS WITH FOLLOW-UPS | Z1's two Medium findings (capture cleanup, audit vocabulary coverage) fixed; no later finding above Low; all corrected; S4 (commit email on the public forks) accepted by the owner ([summary](../reviews/Z1.md)). Z1e's wording-only follow-ups are not yet independently reinspected. |

Summaries: [docs/reviews/](../reviews/) ([R1](../reviews/R1.md), [AR1](../reviews/AR1.md), [S7](../reviews/S7.md), [Z1](../reviews/Z1.md)). The full reviewer reports are comments on PR #19 (R1–S7b) and PR #23 (Z1–Z1e). The workflow updates after #23 are owner-directed doc changes and had no independent review.

**Handoff status: final.** Every review has run, and none has an open Critical, High or Medium finding. The stabilization head is tagged `checkpoint/handoff-2026-12-06`; the later work on `master` has no tag of its own. The S7b Low-only corrections and Z1e's wording follow-ups should be reinspected alongside the next review, as R1d's were in S7.

## 10. Technical debt and blockers

- **Environment:**
  - No system Rust; use the user-local rustup in [WORKFLOW.md](WORKFLOW.md#developer-setup).
  - Bend 2 is absent.
  - Desktop pointer input needs a person at the compositor.
  - There is no CI yet (#18).
- **Design decisions owed by you:**
  - Exterior walls at stair edges (#10, A14). Required before P2 stair authoring.
  - What counts as support under a stair flight (#12, A03).
  - The single ID-ordering rule (#15, S1).
  - Limiting the riser budget to overlapping flights, a compatibility change (#9).
- **Known debt:**
  - Compile cost grows quadratically, so P2's recompile-per-edit needs #9 first (A13).
  - The reported obstruction is the first in insertion order, not along the path (#8).
  - Hard-link-only backup (#13), and no recovery from a corrupt manifest (#14).
  - Regression gaps (#5–#7).
  - History keeps full snapshots (#17, A09).
  - Movement dialects differ on sharp turns and height joins (#16, A07).
  - The legacy module split is deferred to P3 (A12).
  - `Elevation::meters` and `Cell::center_meters` assume default dimensions (architecture candidate 5; no ticket yet).

## 11. Prioritized backlog and dependencies

Recommended order. Arrows show "blocks".

1. **#1** pin the toolchain → **#18** CI. This unblocks reproducible work for everyone.
2. **#5** stair and traversal edge-case tests → **#8** earliest obstruction → **#9** spatial index. This is the critical path to P2. AR1 has prepared the seam.
3. **#6** persistence and history edge-case tests → **#15** consistency polish (architecture candidates 2 and 3 are its prefactors).
4. **#13** backup without hard links → **#14** corrupt-manifest recovery.
5. **#7** exhaustive painted-continuation test, **#16** correspondence fixtures, **#17** history profiling. These are independent.
6. **#2** Bend 2 verdict → **#3** parity run. Environmental.
7. Owner tasks: **#4** pointer check, **#10** stair-edge walls, **#12** stair support. After #10 is decided and #5 is done, an agent can take **#11**; **#12** is also blocked by #5.

## 12. Subagent responsibilities

- **Implementer:** one per ticket, on its own branch or worktree created from `master`. Follows the ticket's scope, runs the full suite, and records commands and results. Never changes persistence contracts or ADR-settled decisions without the lead.
- **Independent reviewer:** a fresh agent that didn't implement the change. Gets [the reviewer prompt](../INDEPENDENT-REVIEWER-PROMPT.md), the change, the acceptance criteria and the checks. Executes the checks rather than reading them, and returns severity, evidence, remedy and verdict as its report, which the lead posts on the PR.
- **Reinspector:** a new reviewer for each correction round (R1b, R1c, …), never a continuation of the earlier one.
- **Explorer:** read-only, for architecture or research questions. Reports friction with evidence and doesn't change files.
- **Lead:** integrates. Owns contracts, persistence, docs and checkpoints. Fixes or defers findings (Critical and High block integration; a deferred Medium needs written justification) and asks the owner for decisions.

## 13. Development and launch

```sh
export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup
export PATH="$CARGO_HOME/bin:$PATH"

tools/verify.sh                                            # full verification suite
cargo run --offline --example walk -- archive 2 4 5 1      # headless walk
mkdir -p target && cargo run --offline --example walk -- create target/sample-dungeon
python3 editor/build.py                                    # then open target/Passage Workshop.html
(cd spikes/desktop && cargo build --locked --offline)      # desktop probe, about 3.5 min cold
spikes/desktop/target/debug/bdrpg-desktop-probe            # click the button; "Clicks" goes from 0 to 1
```

`rust-toolchain.toml` pins Rust 1.100.1, so rustup selects it in the repository. If you see `cargo: command not found`, the exports above are missing. The desktop probe binary runs without them. Setup and launch steps are in [WORKFLOW.md](WORKFLOW.md#developer-setup).

## 14. Next ticket

**#1 · Pin the Rust toolchain and dev environment.** Branch from `master`. It is unblocked and small, and every later ticket and CI (#18) depends on a reproducible toolchain. In parallel:

- An agent can take **#5** (stair and traversal edge-case tests), which starts the #8 → #9 critical path.
- You can do **#4** (the pointer check, about a minute) and decide **#10**.
