# Door placement and opening scale

Two clean detached checkouts. The builds have the same Cargo flags: `cargo build --offline --locked --manifest-path desktop/Cargo.toml --release`. These revisions predate the editor’s built-in capture mode. Each native window filled one private Sway output with no desktop, other windows or hardware input. Captured with grim after the frame settled. Bevy Vulkan, Intel Iris Xe (TGL GT2), Mesa 26.3.1-arch1.3, 1366×768, dark theme, authored plan and default grid, map 1, elevation 0, exterior walls on. No simulation or random seed.

| State | Commit | Release executable SHA-256 |
|---|---|---|
| Before | `7ca658a6f4357bf714564d67fe705d0d79dce750` | `057383557b3d33de627acb6fccef79d7d19bd360d30b3ab164103df56bdac773` |
| After | `f54eedc556f7d84c7fe8248620c20d021b7ed5ba` | `a9c8d991717401ecbc461b56cec87c1f72ee61c84dd063aaf1e8b6e55f4d0f0a` |

## Reproduce

- **Opening:** Create the 128×128 synthetic dense example, project SHA-256 `f189476714f40e9d88676048c53965ead2bb0ce79e43bddc42fd5229f608b3d6`. Launch each with `fixture --size 1366x768 --scale 1.5`. Do not set a view. Move to (870,554). The new grid pitch is 22 pixels across a 706-pixel Map View, about 32 cells.
- **Door:** Use fresh copies of Lantern Abbey from the new example for both releases, project SHA-256 `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe`. Launch each with `fixture --size 1366x768 --scale 1 --view 11.5,6.5,32`. Select Rectangle at (675,34), then Door at (30,324). Press at (577,469), move to (769,469), capture **drag**, release, move to (871,551) and capture **release**. Save with Ctrl+S and read the first map's boundary records. Both started at 12; the old project ended at 27, the corrected one at 13. The new one adds exactly one Door.
- Inputs are Wayland virtual pointer and keyboard events. The pair does not establish physical-device latency, sparse-map framing or a universal performance bound. The earlier dense paint run that missed the 100 ms p95 target on each side remains documented in the source review.

Historical offline review labels to publication revisions (same source trees): `7bf7990` → `ff3d4f2`, `02e470f` → `e7d4c33`, `844d590` → `3dddb97`, `152d225` → `f54eedc`. These new captures use the final publication revision, not the early review candidates.
