# Preview keeps walking after 2D edits: matched native evidence

[Pinned files](https://github.com/TrainerX493/BDRPG/tree/c15b38a0b8024aca8b52f21d18bdcc9814fd1f55/branch-p3-i121-preview-survives-edits) · [Contact sheet](https://github.com/TrainerX493/BDRPG/blob/c15b38a0b8024aca8b52f21d18bdcc9814fd1f55/branch-p3-i121-preview-survives-edits/sequence/contact-sheet.png) · [Conditions](https://github.com/TrainerX493/BDRPG/blob/c15b38a0b8024aca8b52f21d18bdcc9814fd1f55/branch-p3-i121-preview-survives-edits/CONDITIONS.md) · [Input, fix](https://github.com/TrainerX493/BDRPG/blob/c15b38a0b8024aca8b52f21d18bdcc9814fd1f55/branch-p3-i121-preview-survives-edits/sequence/after/input.txt) · [Input, master](https://github.com/TrainerX493/BDRPG/blob/c15b38a0b8024aca8b52f21d18bdcc9814fd1f55/branch-p3-i121-preview-survives-edits/sequence/before/input.txt) · [Pair manifest](https://github.com/TrainerX493/BDRPG/blob/c15b38a0b8024aca8b52f21d18bdcc9814fd1f55/branch-p3-i121-preview-survives-edits/manifest.json)

A disposable Cardinal project (`cargo run --example walk -- create`) starts at Tile Space #10, North, revision 0. Clean release builds of master `573164d` and the fix `967f730` each ran in a native 1366×768 window at scale 1 under a private headless Sway, and received the same clicks and one drag from a single synthetic Wayland pointer. Rendering was Vulkan on llvmpipe (Mesa 25.2.8). The project file was never saved and its bytes did not change.

| Step | Master | Fix |
|---|---|---|
| Play | Walking #10 · North · r0 | Same frame, byte for byte |
| Paint four floors north | The walk ends; **Play** is back | Still walking r0, the 3D view unchanged; **Reload** and "Map edited · showing r0" |
| Click the Reload spot | That spot is **Play**: a new walk from the start | **Reload**: #10 · North · r1, the corridor in 3D. Byte-identical to master's fresh start here, because the player hadn't moved |
| Erase #10's cell | No walk; Play disabled, start not set | Still walking r1, offer shows "showing r1" |
| Click the Reload spot | Nothing | Paused on r1, "Kept r1" and the wrapped reason: "Tile Space #10 was removed. Undo or Redo back to the map you're walking, Teleport to another Tile Space or Stop." |

The first native run found the reason cut off at the dock's width; `e627a4e` wraps it on its own line.

After the R1 fixes, a clean release build of `3c486a0` (sha256 `ffd520e0…`) got the same input and matched the `e627a4e` frames byte for byte. After R1b's fixes changed the advice, a clean release build of `967f730` (sha256 `e8a85eac…`) got the same input; the first five frames matched byte for byte and the refusal frame shows the new wording. The pinned files are from `967f730`.

This is synthetic compositor input on a software renderer, not physical input or a GPU. It doesn't show stepping or turning across an edit, a step in flight at Reload, Teleport after a refusal, the custom-surface or no-room refusals, scale 1.5 or the light theme. The desktop tests in `desktop/src/preview/panel/tests.rs` and `tests/native.rs` cover the first four.
