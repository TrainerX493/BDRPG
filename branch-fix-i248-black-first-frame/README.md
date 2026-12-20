# Issue #248: the editor stays black until a 5 s wake-up

- **Before:** master `9b6299b`, release build, sha256 `d08a2889d50d28f693800e7aa0da1deed7a9300596977a97c4e7beb5b1cbe53f`.
- **After:** `ab2c848` on `fix/i248-black-first-frame`, release build from a clean tree, sha256 `5d56260b0ed3c3e2ffe377cd473306febd99b6924d6b00ce002c1079a9647ef8`.
- **Host:** Ubuntu 24.04 cloud VM, 4 CPUs, no GPU. Private headless Sway 1.9, `WLR_RENDERER=pixman` (gles2 needs a DRM device the VM lacks). Editor on llvmpipe (Mesa 25.2.8), Vulkan. 1280×720, scale 1, dark theme, `--map 1 --scale 1`.
- **Fixture:** `cargo run --release --example strata_project` at `9388ac2`, copied fresh for every run. Map 1, B2F Cistern.
- **Input:** none for the startup runs. The input check uses the #160 `seat.py` virtual pointer and keyboard, plus wheel and middle-button events added in `tools/inputcheck.py`.

## Cause

[frame-log/master-slowed-diag.txt](frame-log/master-slowed-diag.txt) is a diagnostic build of master (not committed) that logs each main-world frame and the number of render pipelines still waiting. On one slowed run the editor drew 17 frames in its startup burst, the last at 1.57 s, with pipelines still compiling. Nothing drew again until Bevy's 5 s reactive wake-up (`WinitSettings::desktop_app`), when every pipeline was ready. A frame drawn before its pipelines are ready leaves the window black, so the window stayed black for those seconds.

## Results

- **Slowed startups:** master stalled 2 of 12 times, showing the editor at 5.44 s (11 runs in the [table](startup-transitions/table.md)) and 5.6 s (the timeline run; [before timeline](slowed-timeline/before): black from 1.2 s through 5.1 s, editor at 5.6 s). After the fix, 0 of 12 stalled; the editor showed by 1.69 s at most ([after timeline](slowed-timeline/after)).
- **Normal startups:** unchanged. The editor shows 0.14 to 0.77 s after the window appears on both sides. The first master run came straight after the build and its window took 4.3 s to appear.
- **Still black:** the window's first frame is still black for about 0.1 to 0.8 s before the editor draws. Bevy presents once before the first full frame so a Wayland window can appear at all. This change doesn't remove that frame.
- **Idle cost:** 0.17 CPU s (before) and 0.16 CPU s (after) over 8 s idle, from 4 s after launch. The redraws stop once no pipeline is waiting.
- **Input check:** paint a five-cell floor stroke, scroll-pan, middle-drag pan and Ctrl+scroll zoom. Frames are byte-identical before and after at every step ([before](input-check/before), [after](input-check/after)).
