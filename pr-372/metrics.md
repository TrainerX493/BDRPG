### Routine instructions for #368

Measured on Linux, Git blobs at 18667a739c4dd1623d04c2a0c659d6ed99b11177 and 5b864b9ab28448612b2a57eb5c8d86836ff22c9b.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Routine instructions | 36,603 bytes | 27,144 bytes | -25.8% | better | 1 / 1 | 36,603–36,603 → 27,144–27,144 |

How each number was measured:

- Routine instructions: `git show "$rev:AGENTS.md" "$rev:docs/development/WORKFLOW.md" | wc -c`
