# Desktop selection tests and shared UI costs

**The prototype reduced the median full default + remote pair by 30.58%, from 299.23 to 207.74 seconds.** That saves 91.50 seconds per warm pair on this host. Every round cleared 10%. The measured change applies to a separate debug test profile. The project’s settings are unchanged.

## Full-pair trials

Each row compares two runs of the full suites, with the order shown. A means baseline and B means prototype. Both executables were warm. All 12 scored commands passed, with 539 default and 545 remote tests per pair, no failures, ignores, filters, retries or rebuilds. Elapsed times include Cargo and are in seconds.

| Round | First | Baseline D | Baseline R | Baseline pair | Prototype D | Prototype R | Prototype pair | Reduction |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | Baseline | 147.02 | 152.21 | 299.23 | 105.11 | 102.62 | 207.74 | 30.58% |
| 2 | Prototype | 149.41 | 146.18 | 295.59 | 104.43 | 103.44 | 207.87 | 29.68% |
| 3 | Baseline | 151.43 | 149.94 | 301.37 | 103.39 | 100.19 | 203.58 | 32.45% |

Medians with ranges, computed from unrounded values. CPU seconds sum user and system time across the work. The peak is the larger per-command scope peak within a pair, including charged cache.

| Measure | Baseline | Prototype |
|---|---:|---:|
| Default command | 149.41 (147.02–151.43) | 104.43 (103.39–105.11) |
| Remote command | 149.94 (146.18–152.21) | 102.62 (100.19–103.44) |
| Pair wall | 299.23 (295.59–301.37) | 207.74 (203.58–207.87) |
| Pair libtest | 298.68 (295.11–300.87) | 207.05 (203.03–207.35) |
| Pair Cargo | 0.42 (0.40–0.45) | 0.46 (0.44–0.58) |
| Pair CPU | 2135.89 (2125.68–2138.12) | 1489.15 (1470.54–1490.75) |
| Peak MiB | 214.46 (214.45–215.07) | 216.89 (215.82–218.52) |
| After the last unrelated test, both modes | 16.48 (16.20–17.67) | 7.66 (7.28–9.91) |

## Why these two tests alone were unlikely to save 10%

The separate baseline diagnostic pair took 294.65 seconds. After all unrelated tests finished, only 7.84 seconds remained in default and 7.72 in remote. Together those intervals sum to 15.56 seconds, about half the 29.46 seconds needed to save 10%. Faster tests could also affect contention earlier in the run, so the interval is only an estimate of the opportunity at the end.

All times below are seconds from the start of each diagnostic suite. Escape and held-key times overlap one another and other work. The finish times come from successful libtest lines.

| Mode | Escape start → finish | Held-key start → finish | Last unrelated finish | Tail |
|---|---:|---:|---:|---:|
| D | 117.003 → 150.133 | 120.100 → 149.903 | 142.295 | 7.838 |
| R | 110.685 → 143.909 | 114.522 → 143.927 | 136.209 | 7.718 |

The six uninstrumented baseline suites confirm the same pattern. The median pair spent 16.48 seconds after the final unrelated tests. The prototype spent 7.66 seconds there. The change in this interval was much smaller than the overall wall-time change. Most of the improvement occurred while other tests could still be running.

| Clean full run | D tail | R tail | D last test | R last test |
|---|---:|---:|---|---|
| A1 | 6.840 | 9.361 | Held | Escape |
| B1 | 5.004 | 4.905 | Escape | Escape |
| B2 | 3.760 | 3.517 | Escape | Escape |
| A2 | 9.073 | 7.403 | Escape | Escape |
| A3 | 9.879 | 7.796 | Held | Escape |
| B3 | 3.287 | 4.372 | Escape | Escape |

The final two test names were Escape and held-key in all 12 scored suites. The last success outside that pair sometimes came from toolbar alignment, first-click shortcuts or focus handling. The events files give the full finish order and timestamps relative to command launch.

## Where the time goes

Each cell below is the median of three isolated baseline runs in seconds for all 80 cases of one test. D is default and R is remote. Phase medians need not sum to the median total. The same phases in the parallel diagnostic pair and the case-level records are in the archive.

| Mode | Test | Creation | Save | Open | Harness | Interaction | Drop | Total |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| D | Escape | 0.0073 | 0.0138 | 0.0256 | 7.0648 | 9.7077 | 0.0264 | 16.8449 |
| D | Held | 0.0072 | 0.0135 | 0.0254 | 6.9172 | 8.0268 | 0.0257 | 15.0377 |
| R | Escape | 0.0071 | 0.0137 | 0.0252 | 7.0837 | 9.8013 | 0.0263 | 16.9933 |
| R | Held | 0.0068 | 0.0136 | 0.0249 | 6.7249 | 7.7172 | 0.0253 | 14.5027 |

The combined creation, save and open phases took about 45–47 milliseconds per 80 cases. The nested workspace callbacks accounted for about 92% of the test body. Setup in the callback table means creation, save and open together. Reusing mutable project or UI state would risk carrying focus, selection or undo history between cases.

| Mode | Test | Init callbacks | Init callback s | UI callbacks | UI callback s | Callback % | Setup s |
|---|---|---:|---:|---:|---:|---:|---:|
| D | Escape | 320 | 6.801 | 2600 | 8.801 | 92.50 | 0.0467 |
| D | Held | 320 | 6.657 | 2300 | 7.227 | 92.47 | 0.0461 |
| R | Escape | 320 | 6.814 | 2600 | 8.866 | 92.47 | 0.0461 |
| R | Held | 320 | 6.475 | 2300 | 6.940 | 92.47 | 0.0454 |

## The prototype and behavior check

I selected one command-scoped Cargo configuration after profiling. It sets opt-level 1 only for egui, epaint, harfrust and vello_cpu. These cover shared UI, painting, text shaping and glyph rasterization. The test profile keeps debug assertions and overflow checks enabled. During candidate preparation, compiler arguments showed opt-level 1 and debug assertions on for those four crates. The editor’s test binary remained at its normal debug settings. No test logic, events, frame budgets, thread settings or assertions changed in the scored builds.

The extra diagnostic builds use the same timers. The table shows medians over three isolated runs per mode. I compared initialization and interaction callback counts for each case in source order across both profiles and feature modes.

| Mode | Test | Baseline body | Prototype body | Baseline init | Prototype init | Baseline interaction | Prototype interaction |
|---|---|---:|---:|---:|---:|---:|---:|
| D | Escape | 16.845 | 8.708 | 7.065 | 5.089 | 9.708 | 3.542 |
| D | Held | 15.038 | 7.941 | 6.917 | 5.094 | 8.027 | 2.779 |
| R | Escape | 16.993 | 8.715 | 7.084 | 5.074 | 9.801 | 3.575 |
| R | Held | 14.503 | 7.907 | 6.725 | 5.062 | 7.717 | 2.781 |

Every observed case kept its callback counts. Each run made 320 initialization callbacks and then 2,600 interaction callbacks for Escape or 2,300 for held-key. The original assertions passed in every case. This checks the exercised behavior and number of passes. It does not prove pixel identity or all possible behavior.

The frozen configuration SHA-256 is `3a9aec45eb0360381b5222112dc03b93ac5139aec1fe2c5b6a999701c554016c`. I froze the configuration and trial order at 14:45:26 UTC before building B. The archive includes the configuration, executable identities, timing patch and raw measurements.

## Preparation and verification

I measured each preparation path once using fresh private targets. Only the initial prototype preparation sampled compiler arguments, so its time includes a small monitoring cost. The first sequence prepares both modes directly. The second starts with an ordinary debug editor build in a different empty target per side, then prepares the two test executables. It models the build-before-test order in [Desktop CI](https://github.com/TrainerX493/BDRPG/blob/820464361b12afaa02ce9c1643847831160bc22f/.github/workflows/desktop.yml#L56-L65) on this host. It does not reproduce the hosted runner, earlier lint builds, cache transfers or cache keys. No extra scored trials entered this comparison.

| Command wall seconds | Baseline | Prototype | Extra seconds |
|---|---:|---:|---:|
| Both test modes from empty | 277.875 | 313.414 | +35.539 |
| Both modes warm, no run | 0.489 | 0.441 | -0.048 |
| Ordinary editor build | 156.383 | 151.857 | -4.526 |
| Default tests after build, no run | 10.909 | 48.110 | +37.201 |
| Remote tests after default, no run | 113.784 | 133.826 | +20.043 |
| Both tests after build, no run | 124.692 | 181.936 | +57.244 |

After the ordinary editor build, the default test preparation printed 4 Cargo compilation lines on baseline and 19 on the prototype. The prototype log includes parley, bevy_text, bevy_sprite and bevy_ui. The [locked dependency graph](https://github.com/TrainerX493/BDRPG/blob/820464361b12afaa02ce9c1643847831160bc22f/desktop/Cargo.lock#L4913) connects harfrust to parley and then to Bevy’s text stack. The scope of recompilation can therefore extend beyond the four optimized libraries.

The build-first sequence printed 156 baseline and 171 prototype compilation lines across the two preparation commands. The extra 57.24 seconds matter when the test artifacts are missing. There is only one observation for each preparation path. The repeated comparison above establishes a warm local result only.

The unchanged prototype checkout passed standard desktop formatting and offline all-target checks for default and remote. I made no permanent change or pull request. This experiment did not run a release build, native or portal checks, the entire repository verification pipeline, hosted CI, or formal proofs.

The measured commands ran from 2026-12-27 14:27:45 to 15:35:07 UTC. All 67 recorded commands exited 0. No measured trial was interrupted or excluded.

## How to read the measurements

I used the same [master revision](https://github.com/TrainerX493/BDRPG/commit/820464361b12afaa02ce9c1643847831160bc22f) as [#375](https://github.com/TrainerX493/BDRPG/issues/375#issuecomment-8119701883), tree `60c715cc48101194b6f93fb102d9e45bb8912f1f`. The host ran Omarchy Linux 7.3.10-6-omarchy on an i7-1185G7 with four cores, eight logical CPUs and about 31 GiB RAM. It had about 23 GiB available and 46 GiB of disk space free before preparation. The owner reserved the host for 90 minutes. I ran one command at a time and checked for competing build and verification processes before each. The machine was still running its normal desktop workload.

Rust and Cargo 1.100.1 ran offline and locked from each worktree’s desktop directory with four build jobs, incremental compilation and debug info off, a 6 GiB memory limit and zero scope swap. The tests used standard libtest parallelism and output capture. Neither the remote server nor a graphical editor ran. The archive contains exact child commands and an offline check of the results. I used new private targets with the provisioned dependency registry and did not clear OS caches.

### Timing boundaries

- The primary comparison uses two clean worktrees. Each full command starts just before spawning rustup and ends after the child exits. It includes Cargo, executable startup and reporting. Scope launch and postprocessing fall outside the timer. Cargo’s test-profile figure includes its freshness check. Libtest reports its own elapsed time. I added default and remote within each trial before taking medians.
- A monotonic clock timestamps each successful result line as the parent receives it. The completion tail starts at the last success outside Escape and held-key. It ends at the final success of any test. It can be zero. This measures the observed schedule. Faster earlier work can change contention, start times and which tests finish last.
- The diagnostic patch times a copy of [the same workspace helper](https://github.com/TrainerX493/BDRPG/blob/820464361b12afaa02ce9c1643847831160bc22f/desktop/src/workspace/tests/selection.rs#L14-L68) in [Escape ordering](https://github.com/TrainerX493/BDRPG/blob/820464361b12afaa02ce9c1643847831160bc22f/desktop/src/workspace/tests/selection.rs#L720-L782) and [held keys and dragging](https://github.com/TrainerX493/BDRPG/blob/820464361b12afaa02ce9c1643847831160bc22f/desktop/src/workspace/tests/selection.rs#L854-L924). Each test runs 80 cases. Creation includes a temporary root, edits, maps and the project directory. Save and open time the serialization and session calls separately. Initialization includes keymap and editor construction, harness creation, its first settling run and the map assertion. Interaction includes input, UI work, queries and assertions. Drop includes disposing of the harness and temporary root.
- Nested timers cover the workspace callback, including shortcut routing, settling, drawing and dialogs. The remaining time includes the surrounding framework and test code. Callback times are included in the phase totals. Neither callback time nor the number of callback invocations identifies a specific library’s cost. The diagnostics accumulate each case in memory and write after the test body. They never enter the full-pair score.
- The prototype changes test code generation for four dependencies together. It does not isolate each dependency’s contribution. The clean worktrees use identical code, fixtures, feature modes, assertions and lockfiles. The three local rounds do not establish performance on hosted CI, release performance, or behavioral equivalence beyond the observed tests and traces. Existing release, native, portal, independent review and proof requirements remain in place.
