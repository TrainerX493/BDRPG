# Preview Reload with paint precision and Compare

- Source: clean `5313240d0e582446e7c036aa1f732152aad70ea4`, tree `e342f43f119c74ead4364f54273354dbe85fe972`. Ordered parents: `4f34cc2a39a223cde33febfe6f8054187da54fd6` and `dafb3b9d767a017133909cd64fe515b1ad2846b3`. Stock locked Rust 1.100.1 debug build, no incremental or debuginfo; binary SHA-256 `daa230ba29457c98c366a301fd9c5f266295ef712ce168c8b04c5e308dbf1337`. No remote feature.
- Synthetic fixture only: active map 1, Reload Trial, initially four level-zero Tile Spaces and Start #10 North; comparison against map 2, Reference Trial. No seed or randomness. The fixture was not saved. Original and final project SHA-256 `c464592eff9442431284adcd197d153579cce23c939755b21cc06e324fe32576`.
- Private 1366×768 physical-pixel Sway output, dark theme, grid and generated walls on, elevation 0, Exact height off. Compositor GLES2 on Intel Iris Xe (TGL GT2), Mesa 26.3.1-arch1.3; stock editor default Intel Vulkan. The only controls were compositor-delivered virtual pointer and keyboard. Captures are whole native frames. Compositor scale 1.0 through frame 05, then changed in the same session to 1.5 (not an application scale override).
- The pair 03/04 is immediately before and after the successful Reload, on the same exact combined build and stationary preview. The historical pre-feature master comparison is separate; this is not a new same-host pre-feature capture.

| Frame | Observation |
|---|---|
| `00-open.png` | Revision 0, Saved, Exact height unchecked, visible Inspector wall height, and about 27 cells across Map View. |
| `01-moved-and-turned.png` | Play began on #10; one Up moved to #11, one Right turned East. |
| `02-edited-before-reload.png` | Paused, then painted a previously empty cell (4 to 5 Tile Spaces). Map Revision 1, Unsaved; #11 East still paused on r0 and Reload is offered. |
| `03-compared-before-reload.png` | Selected Reference Trial from the View menu. Blue overlay and gold marker are visible, #11 East r0 is still paused; current map remains Revision 1. |
| `04-reload-succeeded.png` | Clicked Reload. Still #11 East and paused (Resume), now r1. Same marker and Compare, with the added floor visible in 3D. |
| `05-zoom.png` | Map View + increased grid pitch from about 29.5 to 35.4 px without a revision change; the dock pose remained unchanged. |
| `06-compared-cramped.png` | At compositor 1.5, Compare controls wrap across three readable rows and the Exact height option remains visible. Lowest Inspector contents are below the visible boundary after scaling; the wall height is readable in the normal-scale frames. |
| `08-occupied-tile-erased.png` | Erase removed #11 from the open map (Revision 2, four Tile Spaces). Compare marks old #11 blue, and Preview remains on r1 with a pending Reload. |
| `09-reload-refused.png` | Clicked Reload: Kept r1, #11 East, Resume, same view and Compare. The warning is after the unchanged playable-start verdict: Tile Space #11 Removed. |
| `10-recovery-hover.png` | Hovering the warning exposes the complete recovery advice: Undo or Redo back to the map you're walking, Teleport to another Tile Space or Stop. |

`trace.json` distinguishes clicks, movement, keys, the separate compositor-scale preparation, and captured frames. There was no Save, native Teleport, pan, physical hardware input, held input or standalone full native suite. The six independently executed, exact-filtered in-memory tests are recorded in `FOCUSED-TESTS.md`. Hosted CI remains separate.
