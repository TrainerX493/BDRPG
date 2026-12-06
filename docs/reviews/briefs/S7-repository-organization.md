# Review brief · S7 review: repo organization and handoff

Give this brief, unchanged, to a fresh independent reviewer in a separate worktree. The first run was interrupted by an API usage limit on 2026-12-06 before it produced a report.

**Relaunch note:** review the branch head, not only the three commits listed. `a5fe3ae` later updated MANAGER-HANDOFF.md, and its §9 rows that are still intentionally "_pending_" are AR1b and S7.

---

You are an independent reviewer for the BDRPG repository (GitHub TrainerX493/BDRPG). You did not do the work under review. Do not commit, push, edit tracked files, create/modify GitHub issues, labels or milestones. Read-only GitHub queries via `gh` are fine.

FIRST read `docs/INDEPENDENT-REVIEWER-PROMPT.md` and follow it (severity Critical/High/Medium/Low/Suggestion; evidence; remedy; verdict PASS / PASS WITH FOLLOW-UPS / CHANGES REQUIRED). Then read `AGENTS.md` and `docs/MASTER-DEVELOPMENT-DIRECTIVE.md` (authoritative).

## Scope: Stage 7 review of repository organization (commits 30fb0b8, 4578f0c, fb21021 on branch `stabilize/p1-checkpoint-recovery`), plus reinspection of R1d Low corrections in cda33f9
The owner's directive required: install/configure mattpocock/skills via setup-matt-pocock-skills (GitHub Issues on TrainerX493/BDRPG, existing AGENTS.md canonical, canonical triage labels, single-context, root GLOSSARY.md, docs/adr/, docs/agents/), without modifying upstream skill definitions and preserving approved instructions; a glossary and ADRs derived from approved definitions, preserving superseded-decision rationale, making NO new design decisions, Master Directive authoritative; an actionable backlog from the audit register, roadmap, test plan and formal-verification doc (no P2+ feature tickets), each ticket with context, requirements, scope, acceptance criteria, dependencies and verification, distinguishing confirmed defects / incomplete implementation / deferred features / research / environmental blockers, no duplicates, nothing unfinished marked done; a permanent workflow doc retaining mandatory independent review; and a manager handoff with 14 items (verified revision/branch, milestone status, skills/config, tracker/triage workflow, glossary/ADR locations, architecture/module ownership, audit corrections/refactors, verification results, review findings/resolutions, tech debt/blockers, prioritized backlog/dependencies, subagent responsibilities, dev/launch instructions, next ticket).

Review each and report findings:
1. Skill configuration: AGENTS.md "Agent skills" block and docs/agents/{issue-tracker,triage-labels,domain}.md. Is it consistent with the recorded choices? Are approved AGENTS.md instructions preserved verbatim (compare with `git show f5d8d0d:AGENTS.md` or the earliest version via `git log --follow AGENTS.md`)? Upstream revision recorded as mattpocock/skills@f72828b1963140a33111a18bb3c4c64ebac305bc; skills are installed under ~/.agents/skills (you may read them; do not modify). Check no upstream SKILL.md was edited if you can (e.g. compare against a fresh `git clone https://github.com/mattpocock/skills` at that revision if network is available; otherwise mark unavailable).
2. Tracker: `gh label list`, milestones (`gh api repos/TrainerX493/BDRPG/milestones`), issues #1–#18 (`gh issue view N --json title,body,labels,milestone`), dependency edges (`gh api repos/TrainerX493/BDRPG/issues/N --jq .issue_dependencies_summary`). Check each ticket against docs/AUDIT-FOLLOW-UP.md, docs/ROADMAP.md, docs/TEST-PLAN.md, docs/FORMAL-VERIFICATION.md: accurate facts, correct classification, complete acceptance criteria, correct blocking edges, no duplicates, no P2+ feature work, nothing marked done that isn't, coverage of every open audit row (A03, A07, A09, A13–A16) and the P0 gaps.
3. GLOSSARY.md and docs/adr/0001–0016: consistent with the Master Directive, DESIGN-DECISIONS.md, DATA-MODEL.md, ARCHITECTURE.md; no invented rationale or new design decisions; superseded options preserved; terms used consistently in the new docs.
4. docs/development/WORKFLOW.md: complete pipeline, mandatory independent review rules retained (reviewer didn't implement; actual execution; Critical/High block; Medium fix or justified deferral; reinspection), commands correct. Actually run the verification suite it lists and report results.
5. docs/development/MANAGER-HANDOFF.md: all 14 items present and factually accurate against the repo, git history/tags, GitHub state and your own runs. Note: §9 rows AR1 and S7 are intentionally "_pending_" (AR1 is a parallel review of commit a1988d9; S7 is this review) — don't flag those as defects, but do flag anything else stale or wrong.
6. Reinspect R1d corrections G1–G3 (see docs/reviews/R1d-reinspection.md and the R1d section of docs/reviews/R1-resolution.md): verify the wording fixes and that `default_dimensions_derive_exactly_341_one_storey_flights` and `stair_budget_uses_a_prefix_rule_in_transition_order` pin the claims (mutate MAX_MAP_STAIR_RISERS to 4095/4097 in a scratch copy and run tests/traversal.rs; restore).
7. Navigability: README/AGENTS links resolve (check every relative link in README.md, AGENTS.md, docs/development/*.md, docs/agents/*.md resolves to an existing file/anchor).

## Environment
No system Rust. Use: `export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup; export PATH="$CARGO_HOME/bin:$PATH"` and `--offline`.

## Deliverable
Write the report to `docs/reviews/S7-repository-organization.md` in your worktree (leave uncommitted) AND return the full report as your final answer: scope, commands run with observed results, findings (ID, severity, evidence, remedy), unavailable evidence, verdict. Report only what you executed or read.
