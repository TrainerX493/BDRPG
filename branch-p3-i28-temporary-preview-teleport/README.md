# Paused Preview teleport: native before and after

Open [report.html](report.html) for the six full-frame comparisons. The [phone poster](Preview-Teleport-poster.png) shows the release in a matched crop. The [frame map](phone/frame-map.json) preserves the source of each captioned step; the crop is not real-time playback. All project data is synthetic.

## What changed

While paused facing South at authored Start #1, inspect Tile Space #2 in Outliner. The old toolbar has no Teleport, so the matching click lands in blank space and the actor stays at #1. In the new toolbar, holding the button doesn't move the actor. On the sampled release the first-person view and gold marker move to #2, while the status still reads South and Paused. Left does not move it while paused; Resume without another input does not resume an old move. Stop still shows Start #1 and the existing, separate Play here command.

The orange markers are existing route warnings, including the blocked onward route between #2 and #3. They don't mean the actor can't stand on #2 in the exact-fit fixture. A separate test adds 1 mm to body height and shows the disabled button and “#2: No room to stand”. The stepped control removes Smooth uphill and fits the same taller body. The upper-stack control takes the actor to #4 rather than #2 at the same plan cell. The flat cardinal-v2 project keeps its original bytes and does not migrate.

The candidate-only interrupted-turn control is separate from the matched runs. Pause release arrived 126.665 ms after the second turn press. Both its frozen oblique first-person view and slightly angled marker nose show that the right turn had not fully drawn. Its logical status already read South. On Teleport release it matches the settled South landing at #2 and shows the same camera pixels through Resume.

## How it was checked

Stock clean default release binaries, without remote control. Release source heads, trees, hashes and command are in [release.json](release.json). Both apps loaded a fresh copy of the same measured fixture, default dark appearance, no RNG, grid/elevation colors/generated walls enabled, navigation links off, on a private 1920×1080 headless Wayland compositor at output scale 1.0. Window profiles were 1280×720 at editor UI 1× and 1366×768 at editor UI 1.5×. Both sizes use Vulkan, Intel Iris Xe, Mesa 26.3.1-arch1.3.

Two real virtual-seat Right presses, then Pause. Type the target ID, select its exact Outliner row, then click the left button at the measured target. The matched screenshots use completed presses from a fixed tape. All case receipts record actual monotonic send, compositor acknowledgement and capture brackets, and verified unchanged fixture bytes/stat. The full frames are the evidence; no screenshot is a UI mock or a drawing. The phone excerpt preserves native pixels and has captions only outside the matched crops. Inspect [phone/frame-map.json](phone/frame-map.json) for intervals, source hashes and rectangles. Case traces index the other original private frames by checksum.

The South marker stencil translated by exactly 76 pixels at 1× and 114 at 1.5× with no horizontal shift. [readback.json](readback.json) records exact camera interior and marker pixel measurements. The first native release sample starts about 117 ms after the complete visible input; it is not proof of the first app draw or any internal tick. The implementation’s exact-head release-draw tests check pose, support, unchanged authored data and undo separately. The screenshots do not measure eye height, physical touchpad input, fractional monitor scaling, render speed or arbitrary maps.
