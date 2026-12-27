**R1b — PASS. R1-01 (Low) is resolved.**

- Both archive SHA-256 hashes matched the supplied values. All 218 original and 219 corrected manifest entries verified.
- Replayed all four README analysis scripts against both archives. Every derived file reproduced byte for byte. The only console change was removal of the four pooled six-observation summaries.
- Independently calculated all eight medians from the raw diagnostic records. Each P/Q × Escape/held-key × default/remote group contained exactly three distinct trials and agreed with the report.

| Mode | Test | P baseline | Q prototype |
|---|---|---:|---:|
| Default | Escape | 16.8449 s | 8.7079 s |
| Default | Held-key | 15.0377 s | 7.9413 s |
| Remote | Escape | 16.9933 s | 8.7150 s |
| Remote | Held-key | 14.5027 s | 7.9072 s |

The raw evidence, report and scores remain unchanged. Independent recalculation confirms the **30.58% reduction** in median warm full-pair time, from 299.231 to 207.736 seconds, exceeding the 10% target.

**Remaining findings:** None within the correction scope.

**Limitations:** Offline reinspection only, against pinned revision `820464361b12afaa02ce9c1643847831160bc22f`. No new measurements, Cargo commands, application tests, builds or live UI checks were performed. The original review’s limitations still apply.

**PASS**
