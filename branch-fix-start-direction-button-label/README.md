# Start Inspector without the visible Facing label

[Matched full-window report](report.html) · [Source, build and input provenance](provenance.json) · [Phone crop](phone/start-inspector-after.png)

The Start Inspector shows North, East, South, and West without a Facing heading; North is selected.

Both real frames are after Outliner → Start, with the same disposable two-tile map in a 1280×720 private Sway 1.12 window at scale 1. The actual before executable is `efb6d7f` and is product/build-input identical to merge `977cb00b` (only two Markdown files differ); the after executable is `d6cb495`. The two Inspector crops use the same box, with no resizing or annotation. All pixels outside that crop are unchanged, including the original full-size Start outline and arrow.

The separate passive check verifies the named egui accessibility group, all four buttons, their toggled and disabled states, and no painted heading. It does not establish native screen-reader forwarding. No Preview, movement, settings, project Save/reopen, owner window, or physical input was used. The disposable file remained byte-identical and all private processes were reaped.

A separate [native East-click check](east-check.json) on the same clean executable selected East at its new position and turned the original Start arrow right. [After clicking East](after/east-selected.png) · [Enlarged phone crop of the North state](phone/presentation.png). No Preview or save was run.
