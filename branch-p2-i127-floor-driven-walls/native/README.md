# Wall Check: native Paint and Undo

A normal release editor in a private Sway Wayland session received the same 13 virtual-pointer events on master `dee9f621` and candidate `69b08751`. One disposable [fixture](fixture.json), Map 1 at elevation 0, starts with Exterior walls on and one floor at (0, −1). There is no Start or player. The 1280 × 720 window at 1× uses the dark theme, grid on and elevation colors off.

| Action | Master | Floor-driven walls |
|---|---|---|
| Hover Exterior walls | [Old help](before/02-hint.png) | [New help](after/02-hint.png) |
| Paint one floor to the east | [Shared wall is gone](before/04-joined.png) | [Shared wall is gone](after/04-joined.png) |
| Click Edit → Undo | [Outline restored](before/06-undone.png) | [Outline restored](after/06-undone.png) |

Only the help caption changes between the builds. In both, the shared side opens, the wall moves to the exposed east edge, and Undo restores the entire Map View pixel-for-pixel to its starting image. Tile Spaces read 1 → 2 → 1, revisions 0 → 1 → 0, and the authored boundary count stays 0. Both editors still displayed **Unsaved** after Undo. No save was made and the two fixture files retained the original SHA-256.

[Input sequence, image hashes and exact build receipts](trace.json). The first candidate take timed out awaiting the final visual acknowledgment **before** clicking Undo. The complete take used a fresh copy. Its five new pre-action captures matched the earlier reviewed candidate PNGs byte-for-byte. The live Undo menu also matched the verified baseline before the final click. All sessions were closed and their disposable compositor sockets removed. The compositor logged EGL device enumeration and missing-background messages; the editor produced no warnings or errors and rendered from the same Intel Vulkan/Mesa adapter in both releases.

This is stock Linux desktop input and native rendering on the private Wayland screen. It does not establish physical touchpad or Hyprland behavior, save/reopen behavior, or drawing on other scales. Separate [automated editor coverage](https://github.com/TrainerX493/BDRPG/pull/157#issuecomment-7798795972) covers two sizes and scales and the fresh-map defaults.

## Reproduce this check

Build each chosen commit cleanly with the repository's pinned toolchain and `cargo build --manifest-path desktop/Cargo.toml --release --locked --offline`. Use default features, without the remote-control listener. In an authorized fresh private Sway (headless/GLES2, one 1920 × 1080 output at 1×), start the editor with an unused synthetic folder named `Wall Check` containing `fixture.json` copied as `project.json`:

```sh
bdrpg-editor 'Wall Check' --map 1 --elevation 0 --view 1,-1,144 --size 1280x720 --scale 1 --grid on --generated-walls on --color-elevations off
```

Use the separate Sway seat and client-local event coordinates in the trace. Check the actual opening, the target cell, the painted outline and the enabled Undo menu as different frames. Record frames only from that editor, and do not send input to an unknown window. Close the fixture without saving. Compare the starting and restored Map View, and verify the manifest is unchanged. No hardware or frame-timing claim is made.

Astra 6.3 / Dots Codex
