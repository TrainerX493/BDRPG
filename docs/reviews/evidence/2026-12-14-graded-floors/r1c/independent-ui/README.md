# R1c · Elevation ordering

**Scope.** 5679293a65d02e9c6f0bb827dcc42a39bdfb783e. Synthetic data only. No manual changes to production code. The screen captures are from the default release, not from an instrumented build.

## Deterministic replay

In a fresh clean checkout of that revision with its dependencies cached, run `python3 /path/to/this/proof/replay.py` from the repository root. Use an unused disposable checkout. The helper copies the desktop sources to a new scratch package, adjusts its name and relative paths, and appends only `ordered.rs` to the existing workspace test module. No feature switches. The test exercises the real shortcut routing, workspace, widget and authored dungeon state. On R1c it exits 101 after 64 correct and 32 incorrect cases. A fix should give 96 correct.

Start with a focused draft of 3.1 and no Enter. Replace it with Ctrl+A then 6, period, 0 or one paste of 6.0. The same Up or Down is placed before the replacement (first), after (last), or on both sides (both). Only the arrow after the replacement may shift the final value. Split means separate updates between operations. Delayed means allow the widget to settle and record its displayed value before the first click. Otherwise the click shares the final update. Values are in tenths. Every case checks one revision, the authored floor, active elevation and undo/redo. See `ordered.txt`. The additional `input-controls.rs` is the separate 160-case positive control, run in another disposable copy using the same module helpers; its test filter is `review_r1c_pressed_together`.

## Native comparison

Use only a private sandbox display with US key mapping and disposable copies of the enclosed projects. Launch the ordinary release on `legacy-lane` with `--size 1280x720 --scale 1 --view 0.5,-0.5,56 --elevation 0 --color-elevations on`; repeat at `--size 1366x768 --scale 1.5`. Keep Floor selected. No Enter in any sequence.

* Click Elevation, select all, type 3.1, settle. Send Up, Ctrl+A, 6, period, 0 with a pause between operations. See `spaced.png` (6.0). Click (0,0).
* Focus and type 3.1 again, settle. Send the exact same sequence without inter-key delays. See `burst.png` (6.1). After seeing the value, click (0,−1). Switch to Outliner and inspect the second tile: `comparison.png` shows both authored heights together.
* In a fresh run, reset to a settled draft of 3.1 before each burst. (0,0): Ctrl+A, 6.0, Up → 6.1; (0,−1): Down, Ctrl+A, 6.0 → 5.9; (0,−2): Up, Ctrl+A, 6.0 → 6.1. See `ordering.png`.
* Open `ring`, choose Fill (B). From a settled 3.1, burst Up, Ctrl+A, −0.6. The field now reads −0.5. Click the empty center: eight tiles remain, no revision (`fill-burst.png`). The ordinary sequence −0.5 then Down fills the center at −0.6, making nine tiles (`fill-ordinary.png`).

The native bursts used an isolated virtual US keyboard, with no delay between the key transitions within each burst and a pause before the map press. Input scheduling is variable. The native screenshots demonstrate the visible outcome, not a claim about the frame containing each event. The deterministic replay above controls the boundary explicitly. The widget and tile agree: the error is that the earlier adjustment survives full replacement of the field.

`receipts.txt` gives additional check results, exact hashes and the camera comparison rectangle. Capture counts are for frame/trace validation, not counts of images manually inspected. The two legacy tours finished and their traces and frames passed independent validation; a trailing invocation error in the disposable launcher after both tours is not counted as a passing launcher check.
