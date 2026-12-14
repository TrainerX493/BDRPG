### Scripted camera travel



| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Peak camera travel per frame | 0.84 m | 0.84 m | +0.0% | within noise | 1 / 1 | 0.84–0.84 → 0.84–0.84 |

How each number was measured:

- Peak camera travel per frame: `python3 tools/record-tour.py .evidence/bridge fixtures/bridge-tour.json .evidence/take-2 --compare .evidence/take-1`
