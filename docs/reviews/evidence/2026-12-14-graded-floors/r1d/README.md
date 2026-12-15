# R1d: the shared wall edge and rapid edits

The [third review](../History.md) reported two more problems, both confined to the desktop editor. The two correction branches met at `dc93d7023c6f0b10738cef44bf9f23001be2a909`. The [integrated build](worker-gates.txt), `73958d1ac9c7d2cc64c04b100cf22e28165a8de9`, also updates the two checks in the test plan. Its only changes relative to `5679293a` are in Preview's scene, the elevation control and its tests, and the test plan.

## Where the wall meets the ramp

Three wall samples at the original 768 × 432 texture resolution showed the floor material instead. This was distinct from the visible 75 mm wedges addressed in R1c. The wall's projected span and a second height comparison on the zero-thickness inside face both excluded the same shared row. The renderer now uses the projected span to own that row. Its lower limit still follows the actual ramp plane. No physical body, opening, camera, block or foot support changed.

In a fresh disposable scratch copy only, [repeat the precise pixel checks](contact/README.md). The R1c [independent comparison](../r1c/independent-scene/README.md) and corrected [probe](contact/scene.rs.txt) use identical oracle source bytes. The [new counts](contact/oracle.txt) show zero shared-edge misses, down from 32 in 552 views. The 290 isolated one-channel rounding differences near the plan limits remained. The observer also checks air outside and below the wall. The pixel steps along a diagonal on the screen are not a hole in the mesh. A filtered window image cannot settle an individual texture sample.

## Order of text and Up or Down

The R1c [input replay](../r1c/independent-ui/README.md) found 32 wrong authored elevations in 96 cases. The revised field applies a nudge at the point in the edit where it occurs. Replacing all the text after a nudge replaces that nudge's result. A later nudge still applies. Discarding earlier nudges indiscriminately would break a partial edit: after 1.9, Up, Backspace, 4, the field should say 2.4.

The [focused correction](input/receipt.md) explains the scope and tests. See the actual [ordered rows](input/ordered.txt) and [recipe](input/README.md). All 96 expected heights matched. The tests use the same 96 inputs as the earlier reviewer. Native bursts show the user-visible result. Only a widget test can establish which events occupied the same update. OS input method composition was not tested.

## Integrated checks

The [stock receipt](worker-gates.txt) includes the exact command order and artifact digests. The local checks used default features only. Neither the kernel nor storage nor the signed verification sources changed in these corrections. The receipt is not independent approval, a cross-platform result or a formal proof of production behavior.

## Native checks after the two corrections

The [pinned evidence](https://github.com/TrainerX493/BDRPG/tree/f79e6db28991926675b06968ef21c87769b61904/pr-111) contains 347 synthetic files, including 53 matched pairs. The [replay recipe](https://github.com/TrainerX493/BDRPG/blob/f79e6db28991926675b06968ef21c87769b61904/pr-111/README.md) describes the two display scales, project inputs and controls; [proof hashes](https://github.com/TrainerX493/BDRPG/blob/f79e6db28991926675b06968ef21c87769b61904/pr-111/proof-hashes.json) identify the exact default Linux editor and assets.

- At 1× and 1.5×, type 3.1, press Up, select all and type 6.0. Both rapid and spaced input authored 6.0. Reversing the order so Up followed 6.0 authored 6.1. The ring's ninth floor was at −0.6. The original uncommitted and invalid input checks were repeated in both scales. The field can still be clicked and dragged. A partial recording after an interruption was excluded; these results use a complete run on both scales.
- The R1c and R1d lane poses matched byte for byte across all 100 frames. In 15 views the inside edge changed: 126 RGB pixels in total across the sequence, at most 17 in one frame. Ten exterior views stayed identical. The extra 28-view diagnostic used a 768 × 432 viewport in a larger window. The three center samples changed to wall color. Oblique views let you check both former gaps. The displayed pixels are filtered; see the [texture checks](contact/README.md) to assess the exact material. This correction did not change geometry.
- The copy reopened with the same Start, heights, Smooth settings and IDs as in [R1c](../r1c/README.md). Its read-only source, new project and all 55 movement rows have the same three hashes as in that receipt. The middle Tile Space is a stop on the way up and on the return. The body rides the highest point under its footprint, not an artificial landing. Only the first copy is tested here.
- The 190-frame Culvert Crossing trace, 82-frame Lantern Abbey trace and 10 protected stacked views were unchanged. Their respective SHA-256 digests are `859ce10d076b3e169cdc9d522e3a6eb263c4d2161d3b56bc5959c683269ef0e7`, `12664fcd7860a6f62f4e830864f1b787c0abfc03337cabcd53ee8f7ac274e94c` and `55aa0e2c60d18cd50b715582833015aa8cef873f63fd936f89a251317b473e29`.

## Independent reinspection

The [scene replay](independent-scene/README.md) covers the original 552 views and 380 more. The [editor replay](independent-ui/README.md) verifies the earlier 96 cases but exposes two other mistakes affecting committed Tile Space elevations. See the [fourth candidate](../History.md#fourth-candidate) for the findings and [hosted jobs](hosted.json) for the exact checkouts.
