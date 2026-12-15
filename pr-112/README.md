# Preview wall guides every 0.1 elevation

[Matched native editor screenshots](report.html) · [Exact replay metadata, inputs and native sidecars](replay.json)

On the **attached wall**, read five intervals from 0.0 to 0.5 and five from 0.5 to 1.0.
Both stepped treads and the continuous smooth surface show the same physical rise. The front edge
is closer to the observer and is not a wall ruler. The contact is 2.525 m away and the front
edge is 1.875 m away. In the close view, the same default 125 mm projects to about 22.7 pixels at
the wall and 30.5 at the front. The wall overlaps the last 100 mm of the floor footprint; the
side facing the observer is open. The three ordinary squares are 750 mm
wide. The default case uses 250 mm per elevation, so each new interval is 25 mm.
The custom case uses 300 mm per elevation, so each interval is 30 mm. It is a synthetic project
dimension, not a new editor control. The backing walls start below zero, making signed guides
available in unobscured calibration columns at the same surface depth.
The observer stands on a separate -0.90 m shelf with the regular 1.65 m eye. No private scene or image is used.

The close 1760×1000 window uses scale 1.9541985 so a ~393 pt stock Preview displays ~768 px, nearly 1:1 with the renderer’s 768 px cap. This is a larger stock capture, not an image stretch or field-of-view change. The separate 1280×720 at scale 1 and 1366×768 at scale 1.5 retain normal dock layout and native sampling.
See the native ordinary-scale and distant controls in the replay. At 1.25 pixels per tenth,
the fine guides are undersampled; the visible whole-level marks are not a minor ruler. The additional
sampling controls hold the launch pose at 3.900 m from the wall, sample an in-range and an imported
fixture with a 25 mm whole level, and inspect both generated corridor flanks from the same ordinary
eye. The [historical candidate](historical-d064a18/README.md) is apart from the paired 91d12a0 and final
releases. The camera turns supply separate oblique witness frames. Only the high-resolution lateral
view is used for the five-plus-five
count; the sidecars report its actual draw rectangle. The full originals are unannotated.
Use the slider to compare the two releases; red diffs are derived aids, not source captures.

The two releases used the same synthetic fixtures, camera poses, GPU/driver, scale, theme and steps.
The captured Map View is pixel-identical in the selected checked frames. Cross-build route traces
reconstruct exactly from the provided UTF-8 lines: ordinary travel visits #1, #2, #3, #2, #1 in both
profiles, and the low-door attempt leaves the actor at #1 with the same collision verdict. The stock
tour displays the Map View, 3D Preview and obstruction readback. It does not display navigation links;
clearance and collision **visual overlays** are unavailable in this stock capture. No missing overlay
is used as evidence. This is not a render speed benchmark.
