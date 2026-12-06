# Raw history_cost runs

Command per side: `./target/release/examples/history_cost 32`, run 6 times in sequence. Run 1 on each side is the discarded warm-up; runs 2–6 are the samples in `metrics.json`. Base: master `4ec1c29` in a detached worktree. Head: the `zstack/engineering-workflow` working tree on `4ec1c29`, later committed as `37d22d1` (no Rust or Cargo file differs).

## Before

```text
1: size=32 fill50_us=1665 evict50_us=1533 evict_p95_us=36 undo50_ns=2400 redo50_ns=1233 fill_rss_delta_kib=5112 evict_rss_delta_kib=5816
2: size=32 fill50_us=1665 evict50_us=1496 evict_p95_us=35 undo50_ns=1893 redo50_ns=1138 fill_rss_delta_kib=5124 evict_rss_delta_kib=5828
3: size=32 fill50_us=1643 evict50_us=1414 evict_p95_us=34 undo50_ns=1987 redo50_ns=1193 fill_rss_delta_kib=5120 evict_rss_delta_kib=5824
4: size=32 fill50_us=2114 evict50_us=2813 evict_p95_us=116 undo50_ns=5371 redo50_ns=1317 fill_rss_delta_kib=5104 evict_rss_delta_kib=5808
5: size=32 fill50_us=1692 evict50_us=1456 evict_p95_us=38 undo50_ns=1886 redo50_ns=1021 fill_rss_delta_kib=5104 evict_rss_delta_kib=5808
6: size=32 fill50_us=1652 evict50_us=1503 evict_p95_us=36 undo50_ns=2291 redo50_ns=1394 fill_rss_delta_kib=5104 evict_rss_delta_kib=5808
```

## After

```text
1: size=32 fill50_us=1617 evict50_us=1518 evict_p95_us=42 undo50_ns=2093 redo50_ns=1027 fill_rss_delta_kib=5104 evict_rss_delta_kib=5808
2: size=32 fill50_us=1667 evict50_us=1485 evict_p95_us=45 undo50_ns=2216 redo50_ns=1467 fill_rss_delta_kib=5104 evict_rss_delta_kib=5808
3: size=32 fill50_us=1672 evict50_us=1509 evict_p95_us=39 undo50_ns=1948 redo50_ns=1123 fill_rss_delta_kib=5104 evict_rss_delta_kib=5808
4: size=32 fill50_us=1629 evict50_us=1456 evict_p95_us=33 undo50_ns=2075 redo50_ns=1093 fill_rss_delta_kib=5104 evict_rss_delta_kib=5808
5: size=32 fill50_us=1574 evict50_us=1492 evict_p95_us=39 undo50_ns=2241 redo50_ns=1319 fill_rss_delta_kib=5104 evict_rss_delta_kib=5808
6: size=32 fill50_us=1736 evict50_us=1484 evict_p95_us=34 undo50_ns=2442 redo50_ns=1258 fill_rss_delta_kib=5112 evict_rss_delta_kib=5816
```
