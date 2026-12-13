# Open the Quick Tool Palette on the map

Private Sway session, 1366×768, dark theme, full-window real native editor on the only output. The two revisions predate the built-in capture command; the Hyprland capture script targets a live desktop. Used an isolated compositor instead. A virtual Wayland pointer and keyboard drove the real app. grim captured its displayed pixels after a focus and window-size check. No owner maps, settings or windows used.

| State | Commit | Release executable SHA-256 |
|---|---|---|
| Before | `0593f076724808cab088e6ff6a3745dd1c423e1f` | `3ac4ef2c92a4ee5d433bd78c209b636541aa358869e912e1875c6f5cdc9a8369` |
| After | `16917e04b5750c2e8012402026b53b612cc25d22` | `52afe71dfdbfdf4fb35724857343f5f5e339465e7924a407e19493ecbe91855a` |

Both checkouts were clean. Both releases built with `cargo build --manifest-path desktop/Cargo.toml --release --locked --offline`. The detached baseline uses #65’s verified binary; its source is unchanged in the documentation-only follow-up and merge. Intel Iris Xe, Mesa 26.3.1, Bevy Vulkan. Each condition starts with the synthetic Lantern Abbey fixture (`project.json` SHA-256 `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe`), map 1, elevation 0, default opening camera and overlays. No randomness or simulation. A fresh XDG_CONFIG_HOME for each run has a bdrpg/shortcuts.conf with exactly these bindings:

```text
Wall=Ctrl+Shift+Y
Quick Tool Palette=J
```

## Replay

1. Launch on a disposable Abbey directory with `--size 1366x768 --scale 1`. Repeat with `--scale 1.5`. Press P and confirm the former shortcut is inactive.
2. Right-click the centre of the Map View. Move to the blank area below Brushes for the first capture. Check Floor is selected both places. Press Esc. Reopen with J and dismiss by clicking an empty map cell outside the palette. The previous version has no palette; do not paint the map to dismiss its status message.
3. Repeat at each corner, 12 physical pixels from both edges. At 1.5× the bottom-right J trigger is (1009,722). Compare the second pair and confirm no tool crosses the viewport. Click away. The test compares all seven positions and the map pixels after dismissal at each scale.
4. Press J at the centre (668,417 at 1.5×). Hover at (758,348) for 1.1 s. Read the Wall hint. Choose Wall and compare Brushes, then the wall preview with that from Brushes and Ctrl+Shift+Y. Reopen to verify Wall’s highlight. Escape and save. Each of the four runs replaced the fixture file with identical contents.
5. In a separate candidate fixture, paint three tiles, pan, zoom and save. Panning and zooming must not edit the map. Undo must revert the stroke.

For a physical pointer check, repeat the right-click, Esc, pick and outside-click cases at all four corners with your usual mouse or touchpad. The captures used scripted input.
