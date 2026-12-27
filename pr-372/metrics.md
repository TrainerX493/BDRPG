### Routine instructions for #368

Measured on Linux, Git blobs at 18667a739c4dd1623d04c2a0c659d6ed99b11177 and 3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Routine instructions | 36,603 bytes | 27,099 bytes | -26.0% | better | 1 / 1 | 36,603–36,603 → 27,099–27,099 |

How each number was measured:

- Routine instructions: `git show "$rev:AGENTS.md" "$rev:docs/development/WORKFLOW.md" | wc -c`
