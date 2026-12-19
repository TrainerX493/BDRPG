### Agent docs: fewer words to read, no broken links

Measured on Linux x86_64 (Omarchy), word counts with Python str.split() on `git show <commit>:<file>`; before 388a5a2, after 680eca1.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| AGENTS.md | 384 words | 555 words | +44.5% | worse | 1 / 1 | 384–384 → 555–555 |
| Process docs (WORKFLOW.md and docs/agents/) | 6,956 words | 6,517 words | -6.3% | better | 1 / 1 | 6,956–6,956 → 6,517–6,517 |
| TEST-PLAN.md | 8,135 words | 3,877 words | -52.3% | better | 1 / 1 | 8,135–8,135 → 3,877–3,877 |
| ROADMAP.md | 1,101 words | 435 words | -60.5% | better | 1 / 1 | 1,101–1,101 → 435–435 |
| Retired docs (audit register and 12-06 handoff) | 5,214 words | 0.00 words | -100.0% | better | 1 / 1 | 5,214–5,214 → 0.00–0.00 |
| Broken relative links in tracked Markdown (of 547 before, 490 after; review evidence excluded) | 0.00 links | 0.00 links | n/a | within noise | 1 / 1 | 0.00–0.00 → 0.00–0.00 |

How each number was measured:

- AGENTS.md: `git show <commit>:AGENTS.md | python3 -c 'import sys;print(len(sys.stdin.read().split()))'`
- Process docs (WORKFLOW.md and docs/agents/): `same count, summed over WORKFLOW.md and the five docs/agents files`
- TEST-PLAN.md: `same count`
- ROADMAP.md: `same count`
- Retired docs (audit register and 12-06 handoff): `same count, summed over docs/AUDIT-FOLLOW-UP.md and docs/development/MANAGER-HANDOFF.md`
- Broken relative links in tracked Markdown (of 547 before, 490 after; review evidence excluded): `parse every ](...) link in git archive of each commit; check the file and any #anchor exist`
