# Capture conditions

- Before: master `573164d81910dc20f621354eea36674fb1c690ac`, clean detached worktree, `cargo build --release --locked --offline`.
- After: `8f3cad4` on `p3/i121-preview-survives-edits`, clean tree, same command.
- Fixture: `cargo run --example walk -- create` in a new folder named `fixture` (map 1 Cardinal: Tile Spaces #10 (-1,0), #20 (0,0), #30 (1,0) with an east wall, #40 (1,-1); start #10). Same `project.json` bytes on both sides (`sequence/*/hashes.txt`). No seed: nothing random. The edits are never saved, and the file is unchanged after each run.
- Window: native `bdrpg-editor fixture --size 1366x768 --scale 1 --map 1`, dark theme, default overlays, under a private headless Sway 1.9 (pixman renderer, one 1366x768 output at scale 1). Renderer: Vulkan on llvmpipe (Mesa 25.2.8, LLVM 20.1.2), software only.
- Input: one persistent synthetic Wayland pointer (`zwlr_virtual_pointer_v1`, `sequence/vptr.py`) driven by `sequence/capture.sh`. Both builds got the same steps on the same controls and cells. The fix opens the right column five cells wider, so its clicks are at that layout's positions: master by `sequence/capture.sh`, the fix by `sequence/capture-wide.sh` (`sequence/*/input.txt`). The fix's run also keeps `04a-erase-brush.png`, taken after choosing Erase, to show where the cells were before the erase click. No keyboard input.
- Frames: `grim` of the whole output, 3 s after the pointer parks in empty Map View. Full windows, uncropped. `contact-sheet.png` shows each whole frame at half size, side by side.
- Not shown: stepping or turning during an edit, a step in flight at Reload, Teleport after a refusal, the custom-surface and "No room to stand" refusals, scale 1.5, light theme, physical input. The desktop tests cover the first four.
