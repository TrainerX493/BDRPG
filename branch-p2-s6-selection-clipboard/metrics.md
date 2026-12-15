### Master and branch take the same time on the dense map

Measured on Linux x86-64, 4 vCPU, Xvfb 2048x1200x24, Vulkan on Mesa llvmpipe 25.2.8 (LLVM 20.1.2), release builds, editor 1366x768 scale 1, filled 128x128 map (dense_project), --view 64,64,4.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Fill commit-to-view p95 | 46.7 ms | 48.1 ms | +3.0% | within noise | 5 / 5 | 43.2–48.2 → 44.5–49.0 |
| Frame time between fills p95 | 21.8 ms | 22.6 ms | +3.6% | within noise | 5 / 5 | 20.5–23.4 → 21.1–23.8 |
| Frame time while dragging p95 | 22.7 ms | 22.7 ms | -0.1% | within noise | 5 / 5 | 20.9–23.5 → 21.3–23.5 |

How each number was measured:

- Fill commit-to-view p95: `bdrpg-editor DENSE --size 1366x768 --view 64,64,4 --bench fill (5 runs each, builds alternated)`
- Frame time between fills p95: `bdrpg-editor DENSE --size 1366x768 --view 64,64,4 --bench fill (5 runs each, builds alternated)`
- Frame time while dragging p95: `bdrpg-editor DENSE --size 1366x768 --view 64,64,4 --bench paint (5 runs each, builds alternated)`
