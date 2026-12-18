# Preview keeps walking after 2D edits: matched native evidence

[Pinned files](https://github.com/TrainerX493/BDRPG/tree/d9fecb118dd95e9b793ecee550489c1deff0e4ef/branch-p3-i121-preview-survives-edits) · [Contact sheet](https://github.com/TrainerX493/BDRPG/blob/d9fecb118dd95e9b793ecee550489c1deff0e4ef/branch-p3-i121-preview-survives-edits/sequence/contact-sheet.png) · [Conditions](https://github.com/TrainerX493/BDRPG/blob/d9fecb118dd95e9b793ecee550489c1deff0e4ef/branch-p3-i121-preview-survives-edits/CONDITIONS.md) · [Input, fix](https://github.com/TrainerX493/BDRPG/blob/d9fecb118dd95e9b793ecee550489c1deff0e4ef/branch-p3-i121-preview-survives-edits/sequence/after/input.txt) · [Input, master](https://github.com/TrainerX493/BDRPG/blob/d9fecb118dd95e9b793ecee550489c1deff0e4ef/branch-p3-i121-preview-survives-edits/sequence/before/input.txt) · [Pair manifest](https://github.com/TrainerX493/BDRPG/blob/d9fecb118dd95e9b793ecee550489c1deff0e4ef/branch-p3-i121-preview-survives-edits/manifest.json)

A disposable Cardinal project (`cargo run --example walk -- create`) starts at Tile Space #10, North, revision 0. Clean release builds of master `573164d` and the fix `8f3cad4` each ran in a native 1366×768 window at scale 1 under a private headless Sway, and received the same steps from a single synthetic Wayland pointer, on the same controls and cells; the fix's wider right column puts them at other positions. Rendering was Vulkan on llvmpipe (Mesa 25.2.8). The project file was never saved and its bytes did not change.

| Step | Master | Fix |
|---|---|---|
| Play | Walking #10 · North · r0 | The same walk in a right column five cells wider, with a bigger 3D view; Inspector starts halfway down |
| Paint four floors north | The walk ends; **Play** is back | Still walking r0, the 3D view unchanged; **Reload** and "Map edited · showing r0" |
| Click the Reload spot | That spot is **Play**: a new walk from the start | **Reload**: #10 · North · r1, the same corridor in 3D as master's fresh start, because the player hadn't moved |
| Erase #10's cell | No walk; Play disabled, start not set | Still walking r1, offer shows "showing r1" |
| Click the Reload spot | Nothing | Paused on r1 with "Kept r1" beside Reload, and "Tile Space #10 Removed." in orange in the window's status bar after "Start not set". Hovering it gives the way out |

The first native run found the reason cut off at the dock's width; `e627a4e` wraps it on its own line.

After the R1 fixes, a clean release build of `3c486a0` (sha256 `ffd520e0…`) got the same input and matched the `e627a4e` frames byte for byte. After R1b's fixes changed the advice, a clean release build of `967f730` (sha256 `e8a85eac…`) got the same input; the first five frames matched byte for byte and the refusal frame shows the new wording. Russell then asked on the PR for a short reason in the window's status bar, Inspector halfway down and a right column about five cells wider; `8f3cad4` (sha256 `2569ead8…`) does all three, and the pinned files are from it.

This is synthetic compositor input on a software renderer, not physical input or a GPU. It doesn't show stepping or turning across an edit, a step in flight at Reload, Teleport after a refusal, the custom-surface or no-room refusals, scale 1.5 or the light theme. The desktop tests in `desktop/src/preview/panel/tests.rs` and `tests/native.rs` cover the first four.
