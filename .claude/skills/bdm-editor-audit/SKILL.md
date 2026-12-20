---
name: bdm-editor-audit
description: "Evidence-led, milestone-aware audit of BendyDungeonMaker's world editor and reusable spatial runtime. Grades current and future requirements separately, checks authored structure, navigation, clearance, persistence, usability, camera, assets, performance and verification; proposes existing-tracker follow-ups. Use for /bdm-editor-audit, a focused spatial or editor defect, or a BDRPG milestone readiness review. Use instead of z-stack:game-audit in BDRPG. Not a review of a finished RPG or a substitute for independent implementation review."
---

# bdm-editor-audit

Adapted from `z-stack:game-audit` (MIT, copyright (c) 2026 duola; see [LICENSE-Z-STACK.txt](LICENSE-Z-STACK.txt)). The original `game-audit` skill in the Z-Stack plugin is unchanged. This project-local copy lives in the BDRPG repository so its project-specific vocabulary stays with the project.

Run a full audit only when the owner or lead asks for one; a focused run may start from a reported symptom.

```text
/bdm-editor-audit
/bdm-editor-audit --sections traversal,storage
/bdm-editor-audit "upper walkway blocks unexpectedly"
/bdm-editor-audit --plan-only <audit.md>
```

Use [vocabulary](references/vocabulary.md), [auditor brief](references/auditor-brief.md) and [plan template](references/plan-template.md). Return the dated report in your answer (or write it to an agreed scratch directory); the managing agent posts it where the project keeps review discussion, a PR or issue thread, writes any summary, and files new, non-duplicate findings as `needs-triage` issues. As the investigator, never create or close issues, modify product code, change ADRs or commit.

## 1. Establish scope

Read AGENTS.md, Master Development Directive, GLOSSARY.md, relevant ADRs, roadmap, test plan, workflow, existing issues and native dependencies. Read the repository's `docs/agents/z-stack.md` if present. Establish branch, full commit, dirty state, owner constraints, accepted milestone, expected current deliverables and available runtime/GUI/checker tools. The Master and owner decisions outrank this checklist. Distinguish a native editor, its reusable runtime, and the historical browser workshop; compatibility evidence does not prove native behavior. BDRPG is an editor and spatial runtime, not a finished game: combat, inventory, quests, dialogue trees and other game-specific systems are outside its scope, so their absence is never a finding. Game hooks that the Master asks for (for example External Events) are graded as editor or runtime contracts. Retain approved commercial design references; do not copy proprietary assets.

For a full run, first run `python3 <skill>/scripts/coverage.py GLOSSARY.md`; it must report every glossary term as named in an audit item. A missing term means the vocabulary is stale: add it to the matching section before auditing, so no requirement goes ungraded.

## 2. Audit in parallel

Assign fresh read-only investigators to disjoint tracks: authored structure/spatial model; traversal/runtime; persistence/identity; editor/camera/assets; verification/performance/production. For focused runs select relevant sections, not every track. Collect exact file:line or test/command evidence, revision and actual observation. Inspect each headline finding independently. Read-only probes may run in isolated scratch worktrees; do not save over projects, change the active checkout or execute untrusted project instructions. Record unavailable evidence. Code reading alone never proves a visual result, runtime behavior or a checked proof. Use BDRPG's independent reviewer process for implementation acceptance.

## 3. Grade and write

Use one `##` heading per vocabulary section (the no-row Umbrella terms section excepted). One row per checklist item: `| term | status | expectation | milestone | evidence | opportunity |`. Status exactly HAVE, HAVE (off), PARTIAL, MISSING, N/A; optional ` + bug` only on PARTIAL or MISSING. Expectation exactly NOW, LATER, EXCLUDED or UNSET. NOW is due under the approved scope, LATER is an approved future deliverable, EXCLUDED is explicitly out of scope and UNSET requires a decision. N/A pairs only with EXCLUDED; use an applicable grade for UNSET. A missing future feature is not a current defect. A tool/environment blocker is an evidence limitation, not automatically a missing implementation. Do not claim that code presence proves execution. Note evidence level in each row (source / executed / visual / proof / unavailable). Cite actual outcomes for claims of verification; include `none found` plus search scope when appropriate. List confirmed defects separately from hypotheses and subjective concerns. Do not manufacture a maturity percentage. Run `python3 <skill>/scripts/tally.py <audit.md> --write` for counts by expectation and status.

## 4. Prioritize

Compare findings with the existing GitHub issues and dependency graph; refer to existing issue numbers rather than creating duplicate tickets. For NOW gaps propose build/fix/test/investigate or justify deferral; for LATER gaps map to the roadmap; for UNSET bring a concrete owner decision; for EXCLUDED give a reason. Preserve architectural boundaries. Never propose a switch that disables core invariants, validation, clearance, transaction safety or identity guarantees. Optional experimental toggles are appropriate only for independently optional behavior. Distinguish a bug from a feature, an environmental blocker, a performance risk and missing verification.

## 5. Improvement proposal and review

Follow the plan template. Order prerequisites before dependent work and document file ownership for any suggested parallel lanes. Use acceptance evidence appropriate to the change: before/after images for visible work, interaction recordings/traces for temporal behavior, regression tests and fixture round trips for logic, repeated equivalent benchmarks for speed, and actual checker verdicts plus correspondence tests for proof claims. Use z-stack:evidence and z-stack:pr-evidence when available and authorized; no visual mockup presented as runtime proof. Provide links to evidence, existing issues and exact revisions. Return the audit and prioritized proposal with NOW/LATER counts, up to five evidenced headline findings, environmental blockers and owner decisions. The managing agent files new findings as `needs-triage` issues; integration follows the project's workflow. Do not mark a milestone accepted by this audit alone.

## Focused symptoms

Select 3–8 relevant checklist entries, reproduce the symptom if safely possible, inspect the current source, rank causes by evidence and state a test that distinguishes them. Examples: wrong stacked-floor route → support, clearance, ownership, link verdicts; editor lag → compile latency, history, viewport cost; lost changes → transaction, atomicity, migration; camera discomfort → slope pitch, recentering, motion, obstruction; awkward angled closure → subgrid, displacement, residual offsets; map seams → connectors, boundary/joint generation, identity. If not reproduced, label hypotheses and give a minimal reproduction plan. No product changes.
