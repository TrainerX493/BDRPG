# Doors and opening scale

Native release builds at `7ca658a` and `7bf7990` on Hyprland 0.57.2, Vulkan, Intel Iris Xe, Mesa 26.3.1. Default dark theme, elevation 0, grid and authored plan, no simulation or RNG. Clean checkout for the opening captures. The pointer run uses the same binaries against Lantern Abbey from `a8d8046` on both sides.

## Pointer trace

Run the editor at 1366×768, scale 1, with `--view 11.5,6.5,32`. Coordinates are relative to the window. A Wayland virtual pointer selected Rectangle (675,34), Door (30,324), pressed at (577,469), moved to (769,469) and released. Both sides started with 12 boundaries and revision 0. The old preview outlined a cell and released at 27 boundaries. The corrected preview held one side and released at 13 boundaries and revision 1. Choosing Wall (28,303) restored Rectangle. View → Frame map fit the floor plan. A wheel event at (630,300) zoomed in and a middle drag to (700,340) panned.

## Scale and cost

[Measurements](measurements.log) give the drawable width divided by the observed grid pitch in pixels. The display is 1920×1080 with 28 pixels reserved above the maximized window. The other sizes are the default and supported desktop check. Cardinal is the first map from `walk create`. The empty fixture has no floors, boundaries or start. The dense fixture comes from `dense_project`.

Run `bdrpg-editor DENSE_DIR --size 1366x768 --view 64,64,4 --bench MODE` three times for each of pan, paint, walls and fill, one process at a time, 6 GiB cap, no swap. Both builds use the same explicit view for the comparison. [Before](before.log) and [after](after.log) give the raw per-run summaries. One paint run exceeded the 100 ms p95 target on each side. The synchronous release stall remains open in #28.
