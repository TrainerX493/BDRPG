# #129: Lower camera in Preview

Open the **Preview** heading and check **Lower camera**. It is off by default and only lowers the rendered eye, without changing Tile Space, facing, movement, clearance, saves, tours or the free-look preferences. The choice lasts for the open project, including Stop and Play. Opening the menu uses the editor's existing rule that pauses transient free-look while a popup is open.

## Evidence and review

[Matched native comparison and compact header](https://github.com/TrainerX493/BDRPG/tree/258060cb4f3ea0180752c2d40520688d88de68e1/branch-feat-i129-lower-preview-camera) used Rust 1.100.1 matched default-feature debug builds, stock `460b80fa0a91a6c0489f0297bbe3aec154a8e230` and candidate `2f1482973ad5e9efba1822f6179b15e07e429d5f`, on the same four-tile flat fixture in private Wayland.

- In the 1280×720, 1× native viewport, stock, option off and restored off matched exactly across all 213×120 Preview pixels. The actual checkbox revealed the nearer floor panel without changing North, Tile Space #1 or revision 0. The fixture manifest stayed unchanged.
- At 1366×768 and 1.5×, the visibly measured ~170.7-point dock still fit the named Preview button and separate hide arrow. The compact popup wasn't opened. We did not test arbitrary descending geometry, physical input hardware or performance.
- The exact named tests `lower_camera_shows_the_next_flat_tile_at_two_preview_widths` and `preview_menu_toggles_only_the_view_and_resets_for_a_new_project` passed both in initial and independent runs: 2 passed, 0 failed, 327 filtered. The focused tests check the renderer and the view/actor/session invariants; they do not replace native evidence.

R1 reviewed the option and its initial evidence plan. The test fixture was corrected to open a disposable project through the public API. Fresh R1b verified the unchanged production bytes, ran the exact focused tests and inspected the matched native and compact frames. **PASS WITH FOLLOW-UPS:** I129-R1b-01 (Low) is the unverified opened popup at the minimum native dock width. It is a coverage gap, not a reproduced clipping defect.

This file is the only difference between the native-reviewed candidate and its documentation follow-up.
