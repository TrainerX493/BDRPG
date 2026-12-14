### Eight 128×128 maps: edited history vs clean process RSS

Measured on Linux x86-64, Intel Iris Xe, Vulkan, Mesa 26.3.1, Rust 1.100.1 release.

| Metric | Before (median) | After (median) | Change | Verdict | Runs | Range before → after |
|---|---:|---:|---:|---|---:|---|
| Retained undo after wide strokes | 350 MiB | 144 MiB | -58.8% | better | 1 / 1 | 350–350 → 144–144 |
| Retained undo after 64-side strokes | 108 MiB | 94.7 MiB | -12.6% | better | 1 / 1 | 108–108 → 94.7–94.7 |
| Whole app RSS, 8 clean tours | 377 MiB | 391 MiB | +3.7% | within noise | 8 / 8 | 366–384 → 366–396 |

How each number was measured:

- Retained undo after wide strokes: `bash history/run.sh (8 maps, two bands, redone)`
- Retained undo after 64-side strokes: `bash history/run.sh (8 maps, ordinary, redone)`
- Whole app RSS, 8 clean tours: `bdrpg-editor native-8 --size 1366x768 --scale 1 --map 1 --elevation 0 --color-elevations on (live-byte probe, eight tours)`
