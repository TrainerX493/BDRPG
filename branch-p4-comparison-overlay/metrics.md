### Pan frame time on the dense 128² map

Measured on Cloud VM, Xvfb, Vulkan llvmpipe (LLVM 20.1.2) on Mesa 25.2.8 (software rendering), release --features remote, runs interleaved, load 2.1-4.4; the outline-only runs came after the others, at load 2.1-3.2.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Pan p95, no comparison | 29.0 ms | 28.2 ms | -2.8% | within noise | 5 / 5 | 27.2–29.7 → 25.6–29.7 |
| Pan p50, no comparison | 23.2 ms | 22.9 ms | -1.4% | within noise | 5 / 5 | 22.6–24.6 → 21.6–24.2 |
| Pan p95, comparing with a full 128² reference | 29.0 ms | 32.7 ms | +12.6% | worse | 5 / 5 | 27.2–29.7 → 30.8–34.5 |
| Pan p50, comparing with a full 128² reference | 23.2 ms | 26.4 ms | +13.5% | worse | 5 / 5 | 22.6–24.6 → 25.5–26.8 |
| Pan p95, comparing in outline-only mode | 29.0 ms | 26.7 ms | -8.1% | better | 5 / 5 | 27.2–29.7 → 25.5–27.8 |

How each number was measured:

- Pan p95, no comparison: `bdrpg-editor .evidence/cmp/dense --bench pan (master 9310136 vs branch 5104505)`
- Pan p50, no comparison: `bdrpg-editor .evidence/cmp/dense --bench pan (master 9310136 vs branch 5104505)`
- Pan p95, comparing with a full 128² reference: `master: --bench pan; branch: --bench pan --compare 2`
- Pan p50, comparing with a full 128² reference: `master: --bench pan; branch: --bench pan --compare 2`
- Pan p95, comparing in outline-only mode: `master: --bench pan; branch: --bench pan --compare 2 --compare-outline on`
