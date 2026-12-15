# Comparison overlay checks

Branch `p4/comparison-overlay` from master `9310136`. The captures, timings and mutations below were taken at `5104505` (clean tree) on a cloud VM: Xvfb with Vulkan llvmpipe (LLVM 20.1.2) on Mesa 25.2.8, a software renderer. Both binaries are release builds with `--features remote`.

## Captures

Fixture: `cargo run --release --example strata_project -- .evidence/cmp/strata`. [`capture.sh`](capture.sh) runs one capture under Xvfb. [`captures.json`](captures.json) lists every sidecar's commit, dirty flag, PNG hash and recorded comparison. The images are on the `z-stack-evidence` branch, linked from the PR.

```sh
V="--map 1 --view 10,6.5,40 --size 1366x768"
capture.sh before landing $V --elevation 4
capture.sh after landing-off $V --elevation 4                       # byte-identical to before/landing
capture.sh after landing-45 $V --elevation 4 --compare 2 --compare-offset 0,0,4   # also 20, 70, 100 with --compare-opacity
capture.sh after landing-outline $V --elevation 4 --compare 2 --compare-offset 0,0,4 --compare-outline on
capture.sh before base $V --elevation -8
capture.sh after base-band0 $V --elevation -8 --compare 2 --compare-band 0
capture.sh after base-follow $V --elevation -8 --compare 2          # "No reference floors landing in band -8"
capture.sh after annex $V --elevation 4 --compare 3                 # 3000 mm cells: not drawn
W="--map 1 --view 10,6.5,36 --elevation -8 --compare 2 --compare-band 0"   # before sides omit the --compare flags
capture.sh after small --size 1280x720 $W
capture.sh after light --size 1280x720 --theme light $W
capture.sh after scale15 --size 1280x720 --scale 1.5 $W
capture.sh after min15 --size 1366x768 --scale 1.5 $W               # captured twice: same PNG and sidecar
```

## Timings

`dense_project .evidence/cmp/dense 128 --reference`, then `bdrpg-editor .evidence/cmp/dense --bench pan [--compare 2] [--compare-outline on]`, five runs per side, interleaved, nothing else building. Raw lines with the load average are in [`pan.txt`](pan.txt); [`metrics.json`](metrics.json) holds the samples.

- No comparison: p95 29.0 ms on master, 28.2 ms on the branch, within noise.
- Comparing with the full 128² reference: p95 32.7 ms, p50 26.4 ms (master 23.2 ms), about 3 ms more per frame.
- Outline only: p95 26.7 ms, no slower than master. The extra time is the translucent fill on a software rasterizer covering most of the view. The outline runs came last, at a lower load (2.1–3.2), so their small gain is not a speedup.

[`paint.txt`](paint.txt) is not a result: `--bench paint` rejects all 40 strokes on this machine, on master as well, so it measures nothing. It is kept to show why paint timings are missing.

## Mutations

[`mutate.py`](mutate.py) applies each mutation alone, runs the named tests and restores the file (`REPO=. python3 mutate.py M1`). All eight were caught; [`mutations.json`](mutations.json) lists the failing tests.
