# Door placement and opening scale

A clean detached base and clean candidate checkout. The builds have the same Cargo flags: `cargo build --offline --locked --manifest-path desktop/Cargo.toml --release`. These revisions predate the editor’s built-in capture mode. Each native window filled one private Sway output with no desktop, other windows or hardware input. Captured with grim after the frame settled. Bevy Vulkan, Intel Iris Xe (TGL GT2), Mesa 26.3.1-arch1.3, 1366×768, dark theme, authored plan and default grid, map 1, elevation 0, exterior walls on. No simulation or random seed.

| State | Commit | Release executable SHA-256 |
|---|---|---|
| Before | `7ca658a6f4357bf714564d67fe705d0d79dce750` | `057383557b3d33de627acb6fccef79d7d19bd360d30b3ab164103df56bdac773` |
| After | `4df1eae965ccde4b1c1653d97d221c8412479dcf` | `fa1933c04a7425b37956fe4327b39d1725cbe3a62e1843011b7e28a49cd05abd` |

## Reproduce

- **Opening:** Create the 128×128 synthetic dense example, project SHA-256 `f189476714f40e9d88676048c53965ead2bb0ce79e43bddc42fd5229f608b3d6`. Launch each with `fixture --size 1366x768 --scale 1.5`. Do not set a view. Move to (870,554). The new grid pitch is 22 pixels across a 706-pixel Map View, about 32 cells.
- **Door:** Use fresh copies of Lantern Abbey from the new example for both releases, project SHA-256 `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe`. Launch each with `fixture --size 1366x768 --scale 1 --view 11.5,6.5,32`. Select Rectangle at (675,34), then Door at (30,324). Press at (577,469), move to (769,469), capture **drag**, release, move to (871,551) and capture **release**. Save with Ctrl+S and read the first map's boundary records. Both started at 12; the old project ended at 27, the corrected one at 13. The new one adds exactly one Door.
- Inputs are Wayland virtual pointer and keyboard events. The pair does not establish physical-device latency, sparse-map framing or a universal performance bound. The earlier dense paint run that missed the 100 ms p95 target on each side remains documented in the source review.

Historical offline review labels to publication revisions (same source trees): `7bf7990` → `ff3d4f2`, `02e470f` → `e7d4c33`, `844d590` → `3dddb97`, `152d225` → `f54eedc`. These new captures use the final publication revision, not the early review candidates.

## Batched click and zoom

The six captures are byte-identical to the first PR evidence. The difference in this revision needs a frame-level test, not a static image. In an 840×600 egui canvas at 60 Hz, frame two sparse tiles at horizontal coordinates 0 and 414. Press and release at the center, then send one upward line wheel event in the same batch. Zoom changes from 1.9952 to 2.1265 in both releases. The first candidate wrote (207,0); the corrected one keeps revision 0, an unmodified project and no undo entry. A subsequent intentional click paints. A second test moves the pointer after a press and zooms within the same input batch. The old candidate painted (296,13); the corrected one does not. See the command and logged results in docs/reviews/evidence/2026-12-12-door-view/zoom. The native screenshot sequence above does not simulate event coalescing.
