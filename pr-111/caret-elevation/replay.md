# First-click elevation after a selection or caret nudge

The paired native screenshots use the two sizes and scales in the main replay. For the no-Ctrl+A case, click the fresh 0.0 field, let its automatic selection settle, tap Down, then type 1. No Enter. The actual Floor #1 is at 1.0 after one gesture.

For the other matched cases, type the initial draft and let it settle, then use the exact keys in the pair note. The screenshot showing a focused field is a readback, not proof of an authored value. The actual authoring checks are here:

- **1x:** [carry Floor #2 at 10.4](controls/1x-partial-1-inspect.png), [whole replacement #2 at 6.0](controls/1x-selection-1-inspect.png), [whole replacement #3 at 1.0](controls/1x-selection-2-inspect.png), [Fill #9 at −0.6](controls/1x-fill-selection-inspect.png) ([first press](controls/1x-fill-selection-outcome-pressed.png)).

- **1.5x:** [carry Floor #2 at 10.4](controls/1-5x-partial-1-inspect.png), [whole replacement #2 at 6.0](controls/1-5x-selection-1-inspect.png), [whole replacement #3 at 1.0](controls/1-5x-selection-2-inspect.png), [Fill #9 at −0.6](controls/1-5x-fill-selection-inspect.png) ([first press](controls/1-5x-fill-selection-outcome-pressed.png)).

The earlier **deterministic widget** case on the disposable eight-tile −0.6 ring produced −0.61 and did not fill the center after typing 0.0, Ctrl+A, Down, −0.6. There is no old native Fill frame in this report. The new native check reads −0.6 before the click, creates exactly #9 on the first press, and its Inspector confirms −0.6.

The adjacent controls cover sign addition and removal, 10.0→9.9 contraction, one edit per gesture, and undo/redo. Keep the disposable source read-only and do not use Save for these cases. Tab ordering was checked separately with deterministic widget events, not with native Tab or in this report.
