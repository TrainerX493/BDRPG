### Pan frame time on the dense 128² map

Measured on Cloud VM, Xvfb, Vulkan llvmpipe (LLVM 20.1.2) on Mesa 25.2.8 (software rendering), release --features remote, four configurations interleaved per run, load 0.5-4.5.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Pan p95, no comparison | 26.3 ms | 26.6 ms | +1.0% | within noise | 5 / 5 | 24.4–27.9 → 26.0–28.3 |
| Pan p50, no comparison | 22.0 ms | 22.1 ms | +0.2% | within noise | 5 / 5 | 20.6–22.9 → 21.6–22.9 |
| Pan p95, comparing with a full 128² reference | 26.3 ms | 30.5 ms | +16.0% | worse | 5 / 5 | 24.4–27.9 → 29.4–31.0 |
| Pan p50, comparing with a full 128² reference | 22.0 ms | 25.7 ms | +17.0% | worse | 5 / 5 | 20.6–22.9 → 24.8–26.2 |
| Pan p95, comparing in outline-only mode | 26.3 ms | 26.4 ms | +0.4% | within noise | 5 / 5 | 24.4–27.9 → 25.0–30.2 |

How each number was measured:

- Pan p95, no comparison: `bdrpg-editor .evidence/cmp/dense --bench pan (master 9310136 vs branch 00f3c36)`
- Pan p50, no comparison: `bdrpg-editor .evidence/cmp/dense --bench pan (master 9310136 vs branch 00f3c36)`
- Pan p95, comparing with a full 128² reference: `master: --bench pan; branch: --bench pan --compare 2`
- Pan p50, comparing with a full 128² reference: `master: --bench pan; branch: --bench pan --compare 2`
- Pan p95, comparing in outline-only mode: `master: --bench pan; branch: --bench pan --compare 2 --compare-outline on`
