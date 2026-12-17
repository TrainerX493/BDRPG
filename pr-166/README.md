# Choose the Preview Start facing

[Matched stock before/after](report.html) · [Outline-only comparison](outline-change/report.html) · [Raster measurements](outline-change/measurement.json) · [Native provenance](provenance.json) · [Synthetic fixture](fixture.json)

The exact final build at `d3dd6ab` is paired with stock master `04890eb` for the feature as a whole. The narrower outline is separately paired with the actual previous 100% outline build at `efb6d7f`. The intervening parent `7e6f154` added documentation only; no screenshot is attributed to an executable that was not run.

Both comparisons use the same two-tile flat fixture, 1280×720 stock editor at scale 1 in private Sway 1.12, dark theme, and Intel Iris Xe/Vulkan/Mesa 26.3.1-arch1.3.

| Matched stock state | What the final frame shows |
| --- | --- |
| [Start Inspector](before/start-inspector.png) → [after](after/start-inspector.png) | North selected in the new Facing controls; the centered up arrow replaces the dot. |
| [First Play](before/play-north.png) → [after](after/play-north.png) | Both start stationary on Tile Space #1 facing North at revision 0. |

## Candidate-only East action

The stock build has no Facing button. These are actual candidate frames rather than matched stock pairs.

1. [East selected](candidate-only/east-inspector.png): East is selected, inside the smaller outline the unchanged arrow points right, and the disposable map is revision 1/Unsaved.
2. [First Play facing East](candidate-only/east-preview.png): Tile Space #1, East, revision 1. The separate eastern floor shows ahead before any step or look input.
3. [Stopped](candidate-only/east-stopped.png): Stop returns to the edited Inspector with East still unsaved.

## Outline-only measurement

At zoom 72 the geometric rectangle is 72×72 → 57.6×57.6, exactly 80% on each axis before the unchanged 2-pixel outside stroke. The pixel-aligned outer bounds are 76×76 → 62×61 pixels. Removing the stroke gives apparent inner sizes 72×72 → 58×57, within one pixel of the geometric result. The raster center goes from (522,372) to (522,371.5) because of rounding. Only the old and new outline rings differ (1,068 pixels); the 2D arrow and center dot, the live Preview marker, and the right-side dock are pixel-identical.

All native frames used only the private virtual pointer. No physical input, owner window, native Save/Undo/Redo/reopen, picker, or menu was used. Both fixture copies remained byte-identical. Tile/Link outlines are unchanged in code, not separately clicked in this replay. This does not cover other window sizes, scales, renderers, or full regression verification.

[Phone comparison](phone-outline.png) uses equal 2× crops of the actual matched native outline frames. The original images and measurements remain above.
