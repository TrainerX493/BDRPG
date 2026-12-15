# Comparison overlay checks

Branch `p4/comparison-overlay` from master `9310136`. The captures and timings below were taken at `00f3c36` (clean tree), after review R1's fixes, on a cloud VM: Xvfb with Vulkan llvmpipe (LLVM 20.1.2) on Mesa 25.2.8, a software renderer. Both binaries are release builds with `--features remote`.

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
capture.sh after base-x-1 $V --elevation -8 --compare 2 --compare-band 0 --compare-offset -1,0,0   # east rooms line up
capture.sh after base-follow $V --elevation -8 --compare 2          # "No reference floors landing in band -8"
capture.sh after annex $V --elevation 4 --compare 3                 # 3000 mm cells: not drawn
W="--map 1 --view 10,6.5,36 --elevation -8 --compare 2 --compare-band 0"   # before sides omit the --compare flags
capture.sh after small --size 1280x720 $W
capture.sh after light --size 1280x720 --theme light $W
capture.sh after scale15 --size 1280x720 --scale 1.5 $W
capture.sh after min15 --size 1366x768 --scale 1.5 $W               # captured twice: same PNG and sidecar
```

## Timings

`dense_project .evidence/cmp/dense 128 --reference`, then `bdrpg-editor .evidence/cmp/dense --bench pan [--compare 2] [--compare-outline on]`. Five runs, each running master, the branch, the branch comparing and the branch in outline-only mode in turn, nothing else building. Raw lines with the load average are in [`pan.txt`](pan.txt), newest first, followed by the superseded runs at `fb7e2eb` and `5104505`; [`metrics.json`](metrics.json) holds the `00f3c36` samples.

- No comparison: p95 26.6 ms on the branch, 26.3 ms on master, within noise.
- Comparing with the full 128² reference: p50 25.7 ms against 22.0 ms on master, p95 30.5 ms against 26.3 ms, so about 4 ms more per frame. The view zooms from 4 to 24 points a cell while it pans; the hatch draws from 12 up, on every other cell.
- Outline only: p95 26.4 ms, no slower than master. The extra time is the translucent fill and hatch on a software rasterizer covering most of the view.
- At `fb7e2eb` the hatch drew on every cell from zoom 10 and the comparing p50 was about 6.7 ms over master, which is why `00f3c36` thinned it.

[`paint.txt`](paint.txt) is not a result: `--bench paint` rejects all 40 strokes on this machine, on master as well, so it measures nothing. It is kept to show why paint timings are missing.

## Mutations

[`mutate.py`](mutate.py) applies each mutation alone, runs the named tests and restores the file (`REPO=. python3 mutate.py M1`). All 23 were caught. M1-M18 ran at `944d946`; M9-M18 are the ones review R1 found surviving or asked for (draw order, offsets, culling, opacity, Show and each layer). M18 ran again at `00f3c36`, since its test's probe moved. At `7f93621`, where the fill and the edges share one placement, M9-M12 were restated for the new code and run again, and M19-M23 cover what review R2 found surviving: the edges' offset and culling, drawing an earlier reference under a map whose units differ, the greyed controls and the fixed band's range. [`mutations.json`](mutations.json) lists the failing tests.

## After review R2

`7f93621` changes how the overlay is placed in code, not what it draws. All 14 after captures were taken again from a clean release build of `7f93621` with the same commands and are byte-identical to the `00f3c36` ones, so the captures and timings above stand.
