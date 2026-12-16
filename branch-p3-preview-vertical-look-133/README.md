# Vertical look in Preview

[Phone comparison](Preview-vertical-look.png) · [Before/after slider report](report.html) · [Input and pixel readbacks](Native-readback.json)

**Baseline:** clean stock master at 1502b7c5d3b5d5002f5cd74c52f27910ef1e446b.  
**Candidate:** clean stock vertical-look build at bf2e6d99fbab2c7582dc5809bb2c32112f1375be.

Both runs used normal Play at Tile Space #288 in the same disposable Lantern Abbey
fixture, facing north. A vertical drag leaves the baseline view unchanged; in the
candidate it reveals more sky or more floor. Both releases return to the exact
forward image, including release below the Preview image. The map marker, Tile
Space ID, North heading, revision 0 and saved fixture bytes stay unchanged.

## Native frame sequence (same 19 pointer events)

1. [Forward at the start](sequence/01-centered.png)
2. [Drag up](sequence/02-drag-up.png)
3. [Release to face forward](sequence/03-release.png)
4. [Drag down](sequence/04-drag-down.png)
5. [Release below the Preview to face forward](sequence/05-release-outside.png)

**Capture conditions:** Same clean release build profile, fixture, 1280×720
window, app and compositor scale 1, dark UI, map grid and generated walls on,
color by elevation off, no navigation/collision overlay used, no movement steps
or random seed supplied. Bevy/egui on Intel Iris Xe / TGL GT2, Vulkan with Mesa
26.3.1-arch1.3; private headless Sway/GLES2 compositor. Each evidence pair uses
the same 1:1 Preview and status crop; sequence labels and marker inset are
outside the measured app pixels. The identical release pair is an expected
control. Exact crop and original screenshot hashes accompany the input trace.

**Scope:** This is pointer interaction in the real editor via a synthetic
compositor pointer, not physical hardware validation. It is not continuous
video, traversal, another size/scale or theme, or a performance measurement.
No movement, keyboard input, save, or paused operation was performed.
