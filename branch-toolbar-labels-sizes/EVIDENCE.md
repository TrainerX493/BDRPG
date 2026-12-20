# Map View toolbar labels and sizes: capture conditions

- Before: master `9b6299b`. After: `toolbar-labels-sizes` at `36bfb9d`, clean tree. Release builds; hashes in [editors-sha256.md](editors-sha256.md). Each still's JSON sidecar records its build commit.
- Fixture: `walk create fixture` (Cardinal and Archive), map 1, no seed. Dark theme, grid and generated walls on, opening camera, Floor brush, Freehand.
- Display: private headless Sway 1.9 ([sway.conf](tools/sway.conf.md)), output 1366x768 at scale 1. Editor renderer Vulkan on llvmpipe (Mesa 25.2.8, LLVM 20.1.2).
- Stills ([capture.py](tools/capture.py.md)): each editor's `--capture` at 1366x768 and 1280x720, UI scale 1 and 1.5, `--elevation 0`, `-11.7` (Exact height −1.17) and `-119.9` (read-only −11.99, as wide as −12.00). All 24 are in `stills/`; six are paired in the report.
- Field widths: [field-widths.md](field-widths.md). 59 pt before, 45 pt after, at every size and scale.
- Real input ([drive.py](tools/drive.py.md), [seat.py](tools/seat.py.md)): the after editor at 1366x768 scale 1, clicked through Sway's virtual pointer and keyboard. [Action log and pixel checks](interaction/actions.md). Frames in `interaction/`: Draw Size 1 → 2 → 3 → 1, Steps → Ramps → Steps with the controls to its right unchanged, Zoom + then − (the map zooms in, then returns pixel for pixel), Auto Wall on (walls appear), Elevation typed −1.2 and Enter. `interaction/toolbar-strip.png` stacks the toolbar from each frame.
