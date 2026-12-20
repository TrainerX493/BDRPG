# Intel startup verification for PR #264

The normal editor opened a disposable Lantern Abbey map at 1280×720, scale 1, in private headless Sway. Every arm logged Intel Iris Xe Vulkan in the editor and Intel Iris Xe GLES2 in the compositor. No input or application capture mode was used. The map bytes stayed unchanged.

| Shader cache | Stock first complete sample | Patched first complete sample | Editor CPU during the later idle window, stock / patched |
| --- | ---: | ---: | ---: |
| Fresh 1 | 7.437 s | 2.875 s | 0.01 / 0.01 s |
| Fresh 2 | 2.456 s | 2.657 s | 0.01 / 0.01 s |
| Fresh 3 | 2.634 s | 2.849 s | 0.01 / 0.01 s |
| Warm | 7.427 s | 2.433 s | 0.02 / 0.01 s |

Times are from process launch to the end of the first matching sampled frame, not an instrumented presentation or shader-compilation timestamp. Frames were sampled about every 0.2 seconds. The matched idle intervals lasted at least 8.25 seconds without capture or input. Fresh runs used new cache directories; the warm pair reused each arm's own earlier cache.

[Stock](intel-stock-2.8s.png) and [patched](intel-candidate-2.8s.png) were captured at the same 2.8 s sampling deadline in the first fresh-cache pair. The stock window was all black; the patched window showed the complete map. The [stock window at 7.4 s](intel-stock-7.4s.png) is pixel-identical to that complete patched frame. In two of four stock launches the long black period lasted about five seconds after sampled focus. No patched run waited that long. This is not a claim that an already-fast launch becomes faster or that the first black frame is gone. [Issue #248](https://github.com/TrainerX493/BDRPG/issues/248) remains open.

[Exact timing, source, binary and capture pins](startup-and-idle.json). The measured candidate and `5719230e` have the same complete source tree. The stock release was built from the #263 merge trial; its editor build inputs match the newer master used for integration. This input-free evidence is separate from the native paint/pan/zoom smoke and hosted CI.

### Ordinary input smoke on the same Intel build

The current-build smoke began with the exact complete frame above. Native Floor paint placed [one new tile](smoke-painted.png), raising the count from 158 to 159 and revision from 0 to 1. Native middle-drag [panned the canvas](smoke-panned.png) by 80×36 pixels. [Zoom +](smoke-zoomed.png) grew the grid from 26 to 32 pixels. Pan and zoom left the tile count and revision unchanged. The disposable map file was not saved or modified. This is ordinary private-compositor input, not a physical display or touchpad check.

[Exact input receipt and image digests](ordinary-input.json).
