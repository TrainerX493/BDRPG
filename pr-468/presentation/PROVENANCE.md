# PR #468: historical evidence presentation

Derived solely from the reviewed historical original PNGs. No editor, Cargo, native interaction, proof replay or product verification was run for this presentation.
Original pinned evidence: [7d1d0bb28e43c5dc8ab77e36b38ce61880b935a8](https://github.com/TrainerX493/BDRPG/tree/7d1d0bb28e43c5dc8ab77e36b38ce61880b935a8/pr-468/current); original SHA256SUMS verified for all selected original PNGs and the original README, visual-pairs.json and native-receipts.json. Original manifest SHA256: `148d9313a40c41c27f517d8983333a5d94048258d41c7a3623708a0ed41245fe`.
Independent actual [review](https://github.com/TrainerX493/BDRPG/pull/468#issuecomment-8298739230). Intended historical base: `2802bb56f246573dc179a6a2cf21141e46bc089b`; actual before binary/source ref **`2577b4c13bfbd67c7c4d9c6bd50b6615866a34c3`**, verified original review established product/build/native input equivalence to intended base. Actual after executed trial **`bcea96109ba569137c7db8f9846e7ecb7e1b6ae5`**; final documentation-only review establishes input identity, not a relabelled binary/capture.

## Shared capture conditions
- Synthetic exact fixture project SHA256: `b0874c3a65b986ce71ff80a277b4fa1422d4bdf6224f1e6e27a7c05597d3fa28`; same fixture both sides. Historical records do not list a random seed; no random-seed claim.
- Observed dark theme. Actual private headless Sway compositor GLES2 on Intel Iris Xe Graphics (TGL GT2), Mesa 26.3.1-arch1.3. The compact public receipt does not separately enumerate the editor backend in every pair.
- Physical window size and UI scale, view/state/action are listed per pair in generated report and manifest. Original authored data is unchanged. Historical reviewers confirmed clean release/source stamps.
- Original launch args recorded: --map 1 --elevation 0 --view 0.5,-0.5,30 --grid on; later captures selected corresponding fixture maps and Geometry Front. Grid visible in images; exact fitted view extents, separate overlay-toggle values and simulation step not independently enumerated in published pair metadata.

## Metrics
The unmodified pinned fork `87e75d4` evidence.py (Git blob `b6b5d5688fe6ab56f7f64ad16bf5e65446c103b8`) uses Pillow ImageChops RGB absolute difference converted to 8-bit L, threshold ≥24; generated percentages round to two decimal places. This is a thresholded luminance of absolute channel differences, not the unthresholded number of pixels whose channels differ. Original #468 raw pixel counts are preserved and confirmed, not relabelled.

| Pair | All any-RGB-different pixels | Z-Stack L≥24 pixels | Total pixels | Z-Stack changed % |
|---|---:|---:|---:|---:|
| wall-front | 3,393 | 3,393 | 1,049,088 | 0.32% |
| door-front | 5,119 | 5,119 | 1,049,088 | 0.49% |
| no-bar-front | 5,004 | 5,004 | 1,049,088 | 0.48% |

## What this shows
The wall and doorframe Geometry Front views show the actual flat cap, retained lower foot and opening, surviving lintel or removed bar. Executed compiled tests and replays establish metric heights and route/contact behavior; images are visual corroboration.

## Not shown
The fitted viewport changes extents with geometry; these pixel differences are descriptive, not physical-height measurements. No new sloped clipping (#450), timing improvement, alternate renderer/hardware, or newly verified motion behavior is claimed. Original incomplete attempts are excluded.

Open report.html from a local download to use its JavaScript side-by-side/slider/diff tabs. No new screenshot or private stock capture was included.
