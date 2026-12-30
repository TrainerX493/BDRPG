# GitHub's checks side by side, and faster desktop tests

Seconds are job durations from GitHub's API, without the queue. "Before" is the single `build` job of `desktop.yml` and the single `verify` job.

## The desktop checks

| Run | Commit | Slowest job | Its parts |
|---|---|---:|---|
| Before: all 34 green pull request runs started from 2026-12-28 00:00 to 2026-12-29 22:00 UTC | several | 468.5 (median), 377 to 728 | restore 77, default tests 157.5, remote tests 163.5 (medians) |
| Before: [master](https://github.com/TrainerX493/BDRPG/actions/runs/52655286929) | `08c5f982` | 435 | restore 73, tests 151 and 157 |
| After, empty cache: [push](https://github.com/TrainerX493/BDRPG/actions/runs/52646670106) | `083a9c0b` | 306 | the three jobs took 306, 269 and 264 |
| After, warm cache: [dispatch](https://github.com/TrainerX493/BDRPG/actions/runs/52648352288) | `7a0ae213` | **124** | the three jobs took 124, 103 and 95 |
| After, a [pull request run](https://github.com/TrainerX493/BDRPG/actions/runs/52669414290) that finds no cache | `aee9c99b` | 347 | the three jobs took 347, 275 and 229 |

`7a0ae213` has the same editor sources as master `45b98853`, and ran the same 662 default and 668 remote tests.

Three things made the single job slow:

- Its steps ran one after the other, though none needs another's result.
- Its cache was saved before #377 changed the test profile. The key didn't cover the profile, and an exact match is never saved again, so every run compiled the same 15 to 20 libraries twice, 54 and 60 seconds in [this run](https://github.com/TrainerX493/BDRPG/actions/runs/52616134602). The new key covers the files that decide how dependencies compile.
- The tests themselves took 136 and 137 seconds there.

The three caches take 1.9 GB together (570, 607 and 755 MB). The old one took 2.1 GB. Only master saves these three, because a pull request run can't read what its branch's pushes saved, and the branch's second key had already grown to 2.5 GB.

So a branch that changes a manifest, the test profile or `desktop.yml` compiles the difference from master's cache on every push. Other branches get master's cache whole.

Verify's two caches are saved as before, by branches and pull requests too.

## The verify checks

| Run | Commit | Slowest job |
|---|---|---:|
| Before: all 61 green pull request runs in the same period | several | 197 (median), 165 to 500 |
| After: [push](https://github.com/TrainerX493/BDRPG/actions/runs/52646905148) | `31179c9c` | **130**, beside the release tests' 111 |

## The desktop tests on one machine

`cargo test --locked --offline`, then with `--features remote`, with the CI job's environment, alternating the two sides with both already compiled. 4-core Xeon at 2.3 GHz. `local-tests.txt` has every run; `base` is master `45b98853` and `ci` is `7a0ae213`.

| Round | Before, default + remote | After |
|---|---:|---:|
| 1 | 109.7 + 82.0 | 31.8 + 32.0 |
| 2 | 82.1 + 84.4 | 31.6 + 31.9 |
| 3, beside another build | 151.2 + 192.7 | 77.6 + 81.3 |

These choices rest on single runs on the same machine, whose raw output wasn't kept. A sampling profile of the default tests put 20% of the time in `ecolor`, 14% in `vello_common`, 11% in `read_fonts` and 4% in `skrifa`, all at opt-level 0 because #377 named only the crates that call them. The list now covers those and the other small libraries of that kind.

- Optimizing every dependency too brought the run to 21 s, but the first compile took 265 s.
- Optimizing the editor itself saves 5 s of running and costs 12 s more on every compile.
- `rustc` gets `-C debug-assertions=on` for all 15 libraries, which also turns overflow checks on.
