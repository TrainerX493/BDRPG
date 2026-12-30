# The release build and native checks in CI

The desktop workflow has a fourth job, `release build and native checks`. It runs the commands a reviewer ran by hand: `cargo build --release --locked`, `tools/verify-desktop.sh`, and `tools/native-check.py` (paint, save, pan and zoom) on the `demo_project` example. Sway runs headless and llvmpipe draws, as on a cloud machine without a GPU.

## Time

GitHub's `ubuntu-24.04` runners, one run each, in seconds. Queue time isn't counted. For these runs the branch saved its own caches, which only master does now.

| Run | Commit | Release job | The slowest other job |
|---|---|---:|---:|
| [Empty cache](https://github.com/TrainerX493/BDRPG/actions/runs/52677584880) | `0efe951d` | 647 | 134 (from the branch's fallback cache) |
| [No cache at all](https://github.com/TrainerX493/BDRPG/actions/runs/52680097934), a pull request run | `592998e2` | 521 | 127 |
| [Warm cache](https://github.com/TrainerX493/BDRPG/actions/runs/52679568924) | `7f066542` | **201** | 142 |

The warm 201 seconds are 33 for the build, 101 for `verify-desktop.sh`, 22 for the native check with its example project, and the rest for setup. Its cache takes 529 MB.

By hand, a fresh review spent 291 seconds on the build and 77 on `verify-desktop.sh` (4-core cloud machine, `ddf10e28`). So a round waits about a minute longer, and a fresh review is about six minutes shorter. Both are single samples from different machines.

A pull request that changes a manifest, a lock file or `desktop.yml` starts from master's newest cache and compiles the difference. Without any cache, a round takes 9 to 11 minutes. The key covers `desktop.yml`, so the first run on master after this change starts all four jobs from nothing and saves all four caches.

## Does it fail on a broken release?

Each fault below is in release builds only, so the debug jobs can't see it.

| Fault | Where | Result |
|---|---|---|
| The editor draws nothing ([patch](planted-fault.patch)) | [CI](https://github.com/TrainerX493/BDRPG/actions/runs/52679070769), `fefdf18e` | The release job fails: `failed at open the editor: TimeoutError: no editor picture within 60 s`. The other three pass, and so do the 674 release tests |
| Save does nothing ([patch](planted-save-fault.patch)) | By hand, on `ddf10e28` | `verify-desktop.sh` fails with 13 failing tests, and `native-check.py` fails with `failed at 2-save: TimeoutError: no saved floor within 5 s` |

## What it doesn't show

No runner has a GPU, a touchpad, or Windows or macOS. The by-hand run by an editor PR's writer stays, and so do a reviewer's own probes and pictures. A cloud session may not be able to download the job's pictures, so the log also prints `result.json`.
