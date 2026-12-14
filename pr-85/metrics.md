### Repeatability of the camera trace

Measured on Intel Core i7-1185G7, Iris Xe, Linux, Vulkan, Mesa 26.3.1. Two takes from the same release 4e6a5d1.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Peak camera travel per frame | 0.47 m | 0.47 m | +0.0% | within noise | 1 / 1 | 0.47–0.47 → 0.47–0.47 |

How each number was measured:

- Peak camera travel per frame: `python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-b --compare .evidence/take-a`
