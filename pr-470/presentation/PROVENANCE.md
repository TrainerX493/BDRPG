# PR #470: historical evidence presentation

Derived solely from the reviewed historical original PNGs. No editor, Cargo, native interaction, proof replay or product verification was run for this presentation.
Original pinned evidence: [baa109bcd2863e437c93d1baf8387229f6689cb4](https://github.com/TrainerX493/BDRPG/tree/baa109bcd2863e437c93d1baf8387229f6689cb4/pr-470/current); original SHA256SUMS verified for all selected original PNGs and the original README, visual-pairs.json and native-receipts.json. Original manifest SHA256: `7fab7ccb611e5600d0955862990b72665d7eb781a1c7c351edb702d6b99714da`.
Independent actual [review](https://github.com/TrainerX493/BDRPG/pull/470#issuecomment-8301022179). Intended historical base: `ebd99e4beb1a6cc1bf5e5a2057ab7b4d7fb64691`; actual before binary/source ref **`bcea96109ba569137c7db8f9846e7ecb7e1b6ae5`**, verified original review established product/build/native input equivalence to intended base. Actual after executed trial **`ccb7d91c3f0ee3a81c94c5ee85913decf72bcfcc`**; final documentation-only review establishes input identity, not a relabelled binary/capture.

## Shared capture conditions
- Synthetic exact fixture project SHA256: `022c6fa420000cf6306f2928a8d377b5fe6c5a1c573612725097676bfb06c692`; same fixture both sides. Historical records do not list a random seed; no random-seed claim.
- Observed dark theme. Actual private headless Sway compositor GLES2 on Intel Iris Xe Graphics (TGL GT2), Mesa 26.3.1-arch1.3. The compact public receipt does not separately enumerate the editor backend in every pair.
- Physical window size and UI scale, view/state/action are listed per pair in generated report and manifest. Original authored data is unchanged. Historical reviewers confirmed clean release/source stamps.
- Map View in Hover fixture, Pencil Wall/Door states as listed; grid and Diagnostics pane visible, Preview not playing. Exact numeric camera pose, overlay-toggle values and simulation step not independently enumerated in published pair metadata.

## Metrics
The unmodified pinned fork `87e75d4` evidence.py (Git blob `b6b5d5688fe6ab56f7f64ad16bf5e65446c103b8`) uses Pillow ImageChops RGB absolute difference converted to 8-bit L, threshold ≥24; generated percentages round to two decimal places. This is a thresholded luminance of absolute channel differences, not the unthresholded number of pixels whose channels differ. The any-RGB-different counts here are newly derived from the exact historical image bytes; they are not the Z-Stack threshold counts.

| Pair | All any-RGB-different pixels | Z-Stack L≥24 pixels | Total pixels | Z-Stack changed % |
|---|---:|---:|---:|---:|
| wall-cap | 3,102 | 2,302 | 921,600 | 0.25% |
| retained-lintel-tight | 11,082 | 7,545 | 921,600 | 0.82% |
| no-lintel | 12,509 | 7,645 | 1,049,088 | 0.73% |
| visible-offset | 5,708 | 3,997 | 1,049,088 | 0.38% |

## What this shows
The actual Map View hover captures show the exact visible Wall/Door identity, base, nominal versus capped compiled dimensions, actual lintel or no lintel, and the visible boundary versus exact brush target. The native interaction and independent test evidence establish preservation of existing input and authored state.

## Not shown
The captures show static hover/readout behavior, not new editing, traversal, model, persistence or timing behavior. The two interrupted original arms remain uncredited; the successful matched arms do not establish signal cause or timing equivalence. No other GPU, owner-only hardware, or newly executed checks are claimed.

Open report.html from a local download to use its JavaScript side-by-side/slider/diff tabs. No new screenshot or private stock capture was included.
