# PR #263 final native validation

These unmodified frames show the ordinary desktop editor on disposable Lantern Abbey copies. No owner's map, desktop, or physical input was used. The input tests used only a private headless Sway display; the final light-theme image is an input-free stock still.

## Exact provenance

- PR head: `bfb621d238bc93193d93feede543ec61376e9cb4`
- Master base: `9b6299ba6583253362ed1a49e1e7f24a2e851df0`
- GitHub merge trial: `7fa68c970f32743d5dec88803e37128b162d71db`
- Trial tree: `8c574a49cb6123089d8afa5bda97d9c93abb1957`
- Stock editor executable (locked offline native dev build, default non-remote features, Rust/Cargo 1.100.1), SHA-256: `d23ddc269e2e504d2b2ebe8c0d277c48bf6c6d96a71d3d5f1aa6cf6475298cac`
- Synthetic, repository-demo-generated Lantern Abbey fixture, SHA-256 before and after each check: `04c7da1d5e1d49851e3a2c9ce7933406ac0b6966a0de1bb89bfa7f5fa5704147`
- Private headless Sway with a GLES2 compositor; stock editor on Intel Iris Xe / Vulkan, Mesa 26.3.1-arch1.3. Native input frames: 1366×768 physical pixels, 1×, dark theme. Light still: 1280×720 physical pixels, 1.5×.

## What the images establish

| Evidence | Observation |
| --- | --- |
| [Before](lantern-abbey-before.png) | Lantern Abbey at Revision 0 / Saved, with 158 Tile Spaces. The independent paint and pan windows produced byte-identical before frames, so one exact image represents both. |
| [Floor paint](floor-painted.png) | One normal left click filled an empty floor cell. The Inspector changed from 158 to 159 Tile Spaces and the footer from Revision 0 / Saved to Revision 1 / Unsaved. The edit remained in memory and the fixture file was unchanged. |
| [Middle-drag pan](map-panned.png) | One normal middle drag moved the map geometry 105 pixels right and 40 pixels down. Three separate map regions matched pixel for pixel after translation without zoom. Revision 0 / Saved remained unchanged, and no project data was written. |
| [Light toolbar](light-toolbar.png) | The input-free narrow layout wraps to three rows. Zoom +/−, Elevation and its arrows, Auto Wall, Steps, and Draw Size 1 are visible and readable without clipping. Steps was not toggled in this still. |

The [original pinned toolbar evidence](https://github.com/TrainerX493/BDRPG/tree/feacf77e587727741e02c714f4cb763806a78498/branch-toolbar-labels-sizes) covers zoom buttons and toggling labels. An earlier combined attempt stopped on a footer pixel-comparison assertion and is not counted as pan evidence. These images do not report the release verification suite.

[SHA-256 checksums](SHA256SUMS) cover all four images. The light image's BLAKE3 digest was independently matched to the stock still sidecar: `95823646f1f5b65ee45e24ef0b1bd267814ebdbbc0839bb573aac81e8f44d859`.
