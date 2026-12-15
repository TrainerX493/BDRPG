# T19 · Select, copy, paste, turn and mirror (#46)

Base `9310136` (master). The candidate is the `p2/s6-selection-clipboard` commit named in the PR; the captures' `commit` and `dirty` fields record the base commit and an uncommitted tree, because they were taken before the first commit of the branch. The before and after PNGs, their diffs and the interaction frames are on the `z-stack-evidence` branch (see the PR's evidence section); this folder keeps the scripts, sidecars and numbers.

## Host

Linux x86-64, 4 vCPU, 15 GiB, no swap. Xvfb `:99` at 2048×1200×24, Vulkan on Mesa llvmpipe 25.2.8 (LLVM 20.1.2). Frames on this software renderer take 21–23 ms on master too, so the 16.7 ms frame goal can't be judged here.

## Builds and fixtures

```sh
cargo build --release --locked --offline --example demo_project --example dense_project
target/release/examples/demo_project FX/lantern-abbey
target/release/examples/dense_project FX/dense 128
cd desktop
cargo build --release --locked --offline                    # captures and bench
cargo build --release --locked --offline --features remote  # interaction run only
```

## Captures

[cap.sh](cap.sh) takes each state three ways: scale 1 dark, scale 1.5 dark and scale 1 light, at 1366×768 with `--map 1 --elevation 0`. The editor's `--select X0,Z0,X1,Z1` and `--paste X,Z,TURNS,MIRROR` options drive the Select brush and the paste preview with a scripted pointer before the capture.

| Name | Arguments |
|---|---|
| before (base build), after-plain | none |
| a-selection | `--select 1,1,4,5` |
| b-preview | `--select 1,1,4,5 --paste 24,15,0,0` |
| c-turned | `--select 1,1,4,5 --paste 24,15,1,0` |
| d-mirrored | `--select 1,1,4,5 --paste 24,15,0,1` |
| e-blocked | `--select 1,1,4,5 --paste 2.5,3,0,0` (over the source, so every cell clashes) |
| f-committed | none, on the project saved by the interaction run |

[captures.json](captures.json) holds every sidecar with the PNG's SHA-256. The selection reads 4 × 5, 15 floors, 1 side; the readouts are 0°, 90°, 0° mirrored and, over the source, 15 problems.

## Interaction run

With `BDRPG_REMOTE=1`, the remote build listens for Bevy Remote Protocol on `127.0.0.1:15702`. Launch it on a copy of Lantern Abbey with `--size 1366x768 --view 13,9,24 --scale 1 --map 1 --elevation 0`, then run [drive.py](drive.py) `OUT`. It presses M, drags from (1.2, 1.2) to (4.8, 5.8), presses Ctrl+C and Ctrl+V, moves to (24.5, 15.5), right-clicks, presses H, clicks, then Esc, Ctrl+Z, Ctrl+Shift+Z and Ctrl+S, saving a screenshot after each step. [brp-log.json](brp-log.json) has every request and response. [summarize.py](summarize.py) compares the saved project with the fixture: 158 → 173 floors with new IDs 291–305 at cells x 22–26, z 13–16, level 0, and 12 → 13 boundaries, a door on the east side of floor 301 ([summary](interaction-summary.txt)). The readouts showed 90° after the right-click and 270° mirrored after H.

## Bench

`bdrpg-editor FX/dense --size 1366x768 --view 64,64,4 --bench paste` copies a 64×64 block, moves its preview eight cells, places it and undoes, 40 times, then measures history after 50 pastes left on the map. Five runs, one at a time, each in a 3 GiB memory cgroup:

| | p95 median | range |
|---|---:|---:|
| Preview frame | 26.4 ms | 25.3–27.9 |
| Commit to view | 105.0 ms | 93.0–109.0 |
| Copy of the block | 0.9 ms | 0.7–0.9 |
| Peak memory | 745 MiB | 730–757 |

All 40 placements landed, 4,096 cells each. History after 50 pastes: 184.1 MiB (budget 256 MiB). The commit misses the 100 ms goal here: each placement recompiles the whole 20,480-floor map synchronously (about 54 ms measured in the model), the stall kept open under #28, then waits two software-rendered frames.

Master and the branch, five alternated runs each of `--bench fill` and `--bench paint` with the same view (p95 medians): fill commit-to-view 46.7 and 48.1 ms, frames between fills 21.8 and 22.6 ms, frames while dragging 22.7 and 22.7 ms. All 40 paint strokes are refused on both builds on this host, so the paint rows give frame times only. Raw values are in [samples.json](samples.json).

## Input probe

`desktop/src/input.rs` now holds pointer motion that follows a button release in the same update until the next frame. The [#44 probe](../2026-12-12-i44-input/) built against the release target passes all six modes in both buffer settings.

## Not covered

No physical mouse, touchpad or monitor scaling; the owner checks are in TEST-PLAN under "For #46".
