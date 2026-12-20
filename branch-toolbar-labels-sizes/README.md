# Map View toolbar labels and sizes: evidence

- Before: master `dafb3b9` (includes #156). After: branch `toolbar-labels-sizes` at `1bb3724`, clean tree. Release builds; hashes in `editors.sha256`.
- Fixture: `walk create fixture` (Cardinal and Archive), map 1, no seed. Dark theme, grid and generated walls on, opening camera, Floor brush, Freehand.
- Display: private headless Sway 1.9 (`tools/sway.conf`), output 1366x768 at scale 1. Renderer Vulkan on llvmpipe (Mesa 25.2.8, LLVM 20.1.2), software rendering.
- Stills: `tools/capture.py` runs each editor's `--capture` at 1366x768, UI scale 1 and 1.5, `--elevation 0`, `-11.7` (Exact height −1.17) and `-119.9` (read-only −11.99, as wide as −12.00). Sidecars record the build commit.
- Field widths: `field-widths.txt` measures the Elevation field's fill in each still: 59 pt before, 45 pt after, at both scales.
- Real input: `tools/drive.py` with `tools/seat.py` clicks the after editor through Sway's virtual pointer and keyboard. `interaction/actions.jsonl` lists each click and capture with its sha256. Frames: Draw Size 1 → 2 → 3 → 1, Steps → Ramps → Steps (the controls to its right stay put), Zoom + then − (map zooms in, then returns exactly), Auto Wall on (walls appear), Elevation typed −1.2 and Enter. `interaction/toolbar-strip.png` stacks the toolbar from each frame.
