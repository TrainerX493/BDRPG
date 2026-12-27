## Independent review of the #375 measurement study

**The prototype met the owner’s 10% target.** I independently reproduced a **30.58% reduction** in median warm full-pair wall time, from 299.231 to 207.736 seconds. All three matched rounds cleared the target. I found one minor issue in the offline analysis script’s console output. It does not affect the report, saved tables or primary result.

### Scope and identity

- **Lead:** T3 Code. Local measurement study only.
- **Reviewed revision:** `820464361b12afaa02ce9c1643847831160bc22f`
- **Report SHA-256:** `63a51b2d81cdee51113a239cc528b927b1eb0437df92ff93eabe8305c4c2f615`
- **Evidence archive SHA-256:** `1f29afe1c1f05dfa2c0b26648a40861cd587a95b80936617fc29a6b34fe95440`

Both supplied hashes matched. I read the pinned project instructions, Master Directive, development workflow and independent reviewer prompt. I inspected the source, diagnostic patch, runner, profile, raw logs, recorded compiler flags and derived evidence.

### Checks and results

| Check | Independent result |
|---|---|
| Evidence integrity | All 218 archive manifest entries matched. The four offline analysis scripts reproduced the derived files byte for byte. |
| Specimen separation | A and B were clean at the pinned revision. P and Q had identical diagnostic patches. All four matched the recorded source and lockfile identities. |
| Trial protocol | The frozen order was A1 B1, B2 A2, A3 B3. Every pair ran default then remote. All 67 recorded commands exited successfully, with no recorded timeout, OOM kill or excluded trial. |
| Coverage | All 12 scored suites completed their exact inventories of 539 default or 545 remote tests. No failures, ignores, filters or recompilations appeared. |
| Phase accounting | All 2,240 diagnostic case records reconciled. Nested callback durations stayed within their enclosing phases. Unassigned time was 0.39–2.03 ms per complete test body. |
| Behavioral control | All 160 distinct case positions retained their initialization and interaction callback counts across the observed profiles and modes. Each test made 320 initialization callbacks, followed by 2,600 Escape or 2,300 held-key callbacks. |
| Candidate settings | The command-scoped test configuration targets only `egui`, `epaint`, `harfrust` and `vello_cpu` at optimization level 1. It explicitly retains debug assertions and overflow checks. The sampled compiler arguments agree with the reported settings. |
| Verification evidence | The recorded standard desktop formatting and both offline all-target checks passed. The measured suites retained their original assertions and input sequences. |

I also calculated the primary result directly from the raw command records, independently of the supplied scoring script.

| Round | Baseline pair | Prototype pair | Reduction |
|---|---:|---:|---:|
| 1 | 299.231 s | 207.736 s | 30.58% |
| 2 | 295.589 s | 207.866 s | 29.68% |
| 3 | 301.371 s | 203.582 s | 32.45% |
| **Median** | **299.231 s** | **207.736 s** | **30.58%** |

The diagnostic baseline spent 15.556 seconds after the last unrelated completions across both modes. The clean baseline median was 16.476 seconds, versus 7.660 seconds for the prototype. Escape and held-key finished last in all 12 scored suites. The report appropriately treats this interval as a scheduling observation that cannot bound earlier contention savings.

The baseline setup phases totaled approximately 45–47 ms per 80 cases, while nested workspace callbacks occupied approximately 92.5% of each isolated test body. These measurements support investigating shared UI dependencies.

The cold-cost caveat also holds. Preparing both test modes from empty targets cost the prototype an additional 35.539 seconds. Preparing them after a standard editor build cost an additional 57.244 seconds. Each preparation path had one observation.

### Finding R1-01 — Low

**Location:** Evidence archive, `analyze.py`, lines 85–89.

**Evidence:** The console summary selects exact runs by test and feature mode without distinguishing P from Q. It therefore combines six observations from two different profiles. For default Escape, it prints a pooled median of 12.6995 seconds. The respective baseline and prototype medians are 16.8449 and 8.7079 seconds.

**Impact:** A reader following the offline reproduction instructions could mistake this pooled value for a measured profile’s median. The saved phase records, separately grouped tables, report and primary score remain correct.

**Remedy:** Group this console summary by specimen as well as test and mode, or remove the redundant summary and rely on the correctly grouped output from `auditfinal.py`.

**Suggested regression:** Replay the existing archive offline and confirm each isolated specimen/test/mode group contains three observations and agrees with the report. No new timed run is necessary.

### Limits

This was an independent source and offline evidence review. I did not run Cargo, application tests, verification scripts, native or portal checks, release builds, hosted CI or proofs. The measurement reservation had ended. No visual change was proposed, and no live visual inspection was performed.

The evidence establishes the reported local warm improvement and unchanged observed test coverage. Callback equality and passing assertions cannot establish pixel identity or universal behavioral equivalence. Three local rounds and one observation per cold preparation path do not establish hosted CI performance. The report acknowledges those limits.

No Critical, High or Medium findings. The study supports reporting the result to the owner before considering a permanent change. This verdict applies to the measurement study only.

**PASS WITH FOLLOW-UPS**
