### Agent docs: fewer words to read, no broken links

Measured on Linux x86_64 (Omarchy); words counted with Python str.split() on `git show <commit>:<file>`; before 388a5a2, after 5508f80.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| AGENTS.md | 384 words | 593 words | +54.4% | worse | 1 / 1 | 384–384 → 593–593 |
| Process docs | 6,956 words | 6,591 words | -5.2% | better | 1 / 1 | 6,956–6,956 → 6,591–6,591 |
| TEST-PLAN.md | 8,135 words | 3,877 words | -52.3% | better | 1 / 1 | 8,135–8,135 → 3,877–3,877 |
| ROADMAP.md | 1,101 words | 436 words | -60.4% | better | 1 / 1 | 1,101–1,101 → 436–436 |
| Retired docs | 5,214 words | 0.00 words | -100.0% | better | 1 / 1 | 5,214–5,214 → 0.00–0.00 |
| Broken relative links | 0.00 links | 0.00 links | n/a | within noise | 1 / 1 | 0.00–0.00 → 0.00–0.00 |

How each number was measured:

- AGENTS.md: `word count of AGENTS.md`
- Process docs: `word count summed over docs/development/WORKFLOW.md and docs/agents/{z-stack,issue-tracker,remote-control,domain,triage-labels}.md`
- TEST-PLAN.md: `word count of docs/TEST-PLAN.md`
- ROADMAP.md: `word count of docs/ROADMAP.md`
- Retired docs: `word count summed over docs/AUDIT-FOLLOW-UP.md and docs/development/MANAGER-HANDOFF.md`
- Broken relative links: `every ](...) relative link in tracked Markdown outside docs/reviews/evidence/ (547 before, 492 after), checked for its file and #anchor in a git archive of each commit`
