### Diagnostic identity

Measured on Omarchy Linux x86-64, Bend 2.0.40, Lean 4.34.0.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Open proof obligations | 1.00 TODOs | 0.00 TODOs | -100.0% | better | 1 / 1 | 1.00–1.00 → 0.00–0.00 |

How each number was measured:

- Open proof obligations: `bend identity_law.bend --verdict → bend proof.bend --verdict`
