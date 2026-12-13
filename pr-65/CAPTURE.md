# Rebinding editor shortcuts

Both releases were built offline with `cargo build --manifest-path desktop/Cargo.toml --release --offline --locked` from clean checkouts. The revisions predate the built-in capture mode. The Hyprland-only capture script would target a live desktop. Instead, each editor filled the sole 1366×768 output of a private headless Sway session with no panel, hardware input or other windows. Virtual Wayland pointer and keyboard; grim recorded the real displayed pixels after focus and window geometry were checked.

| State | Commit | Release executable SHA-256 |
|---|---|---|
| Before | `b0d9b908baf073a2d569946c4d2db79f71e8385a` | `fa1933c04a7425b37956fe4327b39d1725cbe3a62e1843011b7e28a49cd05abd` |
| After | `d8960d6735440b0e76754ba3cf77bc9c91fcbc4a` | `3ac4ef2c92a4ee5d433bd78c209b636541aa358869e912e1875c6f5cdc9a8369` |

Lantern Abbey (synthetic, project.json SHA-256 `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe`), map 1, elevation 0, dark theme, default opening camera and overlays. Bevy Vulkan, Intel Iris Xe, Mesa 26.3.1. No simulation or random seed. Each condition and scale began with an empty per-user config and a fresh fixture; only the restart reused the corresponding settings. No owner maps or preferences were read or edited.

## Replay

1. After 1.1 s idle, press Edit for 55 ms. In both earlier captures the menu stayed closed. At baseline Edit offers Undo and Redo but no keymap dialog. The new release accepted both short clicks. The menu pair shows 1×.
2. Choose Shortcuts, click Wall, press Ctrl+Y. At 1.5× read the conflict with Alternate redo. Press Ctrl+Shift+Y, save and close the editor. Check Wall and Quick Tool Palette in the separate XDG shortcut file. The palette action itself is tracked in #50.
3. Restart. Press W and confirm Floor stays selected. Press Ctrl+Shift+Y and inspect Wall in the left panel. Compare the 1.5× restart pair. Both scales also passed the per-state pixel checks. All eight keymap and restart fixtures matched the initial project bytes.
4. Separately, in a disposable project, type the four default tool keys e, d, o, b while renaming a second map, then into the Open dialog after a simulated missing portal. The name persisted, the first map stayed unchanged and Wall remained selected. These dialog images are deliberately excluded.

5. In a separate copy, choose Wall with the new chord and try W again. Select Floor with F. Paint and save three cells (16 through 18, row 13), pan, zoom and save. Navigation alone must not change any records. Undo restores the old floors and boundaries.

Separately, the #65 independent reviewer’s event streams exercise batched cancellation, key changes while Shift is held, rapid brush changes in both orders, and text entry. The screenshots alone do not establish those results.

This evidence checks application behavior under scripted input, not physical mouse or touchpad latency. For a manual pass keep the active brush visible while recording a conflict, save a new chord, restart, and verify the old key is free in both the map and text entry.
