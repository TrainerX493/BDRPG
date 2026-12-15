# Palette gate correction

The original integrated stock run at 0f17ff5171bf6a3debc68aa097b34768b4cfdc42 (tree 52cea537c90b95c5143fffaed17d81351c905d50) failed one of 177 desktop tests. Its desktop-debug.log SHA-256 is 0d90e89f812ff69b1a028420f0271637a4f02928969ff26e444a5e83f3eb2911. This is a separate focused follow-up, not a replacement stock run.

The failure reproduced unchanged in a clean detached checkout. After an Escape dismissal, the test clicked (429, 38) expecting revision 1 and got 0. In a temporary diagnostic version of only this test, I enabled egui AccessKit for the frame containing Escape and release, read the bounds for Band 0 and Exterior walls, and took the center of the rendered Exterior walls text from that same frame. In this 1366×768 default-scale raw workspace (Wall active), the old point was inside Band 0, outside the checkbox. The measured text center was inside the checkbox.

In a fresh default egui context with the same tool and no palette, the four diagnostic samples below are: two settling frames, the old click, then the measured click. Only the measured click toggled Exterior walls. In the palette sequence, all three dismissal gestures kept revision 0 and walls off. The following deliberate click at the same target made revision 1 and switched walls on.

eaf915fa10726845b3618fd4fa2c44d41ef95265 (tree 3ab067945d45f73870fbe3d44df8ae885071b6c2) changes only this test. It reads the visible label from the existing frame, keeps all gesture and revision assertions and adds checks of exterior-wall state. No extra settling frame, native application, production change or assertion of full stock results. The temporary instrumentation is not in the correction.

From each exact root on the pinned Linux toolchain, one command at a time under a 6 GiB memory cap, no swap and default features:

```sh
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
# Parent, then optionally repeat after correction:
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- shortcuts::tests::palette_dismissals_cannot_pick_another_tool_or_edit_the_map --exact --nocapture
# Corrected source:
cargo fmt --manifest-path desktop/Cargo.toml -- --check
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- palette brush_shortcuts_need_a_fresh_map_press a_map_click_cannot_use_a_stale_brush_after_a_panel_press smooth_brush paint_elevation_tab_activates_exterior_walls_only_after_navigation
cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings
```

On the corrected source before commit, formatting, all 12 selected tests and strict desktop Clippy passed. The following excerpts are from the focused parent reproduction, temporary measurement and corrected run; hashes identify unsanitized originals.

## palette-baseline.log

Source SHA-256: a32b89c61a43e66f22526ae8ea5889b8c966eb84ed01c07ea65da9e7c9d261ff

```text
    Finished `test` profile [unoptimized] target(s) in 5.94s
running 1 test
assertion `left == right` failed
  left: 0
 right: 1
test shortcuts::tests::palette_dismissals_cannot_pick_another_tool_or_edit_the_map ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.10s
```

## palette-diagnostic.log

Source SHA-256: 053ddb03537f81a1abbae927b5ae338253c0ca0a1ad4025124a2ccdc000b6336

```text
    Finished `test` profile [unoptimized] target(s) in 3.06s
running 1 test
MEASURE Band 0 [[390.4 26.5] - [430.5 41.5]], Exterior walls [[444.5 25.0] - [540.7 43.0]], label center [502.0 33.5], old [429.0 38.0]
MEASURE no palette: revision=0 exterior=false
MEASURE no palette: revision=0 exterior=false
MEASURE no palette: revision=0 exterior=false
MEASURE no palette: revision=1 exterior=true
MEASURE dismissal p=[670.5 314.0] trail=[670.5 344.5] revision=0 exterior=false
MEASURE dismissal p=[670.5 314.0] trail=[502.0 33.5] revision=0 exterior=false
MEASURE dismissal p=[502.0 33.5] trail=[502.0 33.5] revision=0 exterior=false
MEASURE deliberate click revision=1 exterior=true
test shortcuts::tests::palette_dismissals_cannot_pick_another_tool_or_edit_the_map ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.17s
```

## palette-final.log

Source SHA-256: 0da0fabb2a6a00b5cf2216c0a0c9fcd537e9e1c6ca74eda6802dc3259abd67e9

```text
    Finished `test` profile [unoptimized] target(s) in 2.88s
running 12 tests
test palette::palette_fits_at_each_corner_and_selects_the_same_brush ... ok
test shortcuts::tests::brush_shortcuts_need_a_fresh_map_press ... ok
test shortcuts::tests::a_shortcut_dismissing_the_palette_cannot_paint_through_it ... ok
test shortcuts::tests::a_map_click_cannot_use_a_stale_brush_after_a_panel_press ... ok
test shortcuts::tests::palette_dismissals_cannot_pick_another_tool_or_edit_the_map ... ok
test shortcuts::tests::a_menu_cannot_act_behind_the_palette ... ok
test palette::first_right_click_stays_open_at_both_ui_scales ... ok
test shortcuts::tests::a_palette_drag_or_hold_cannot_steal_a_later_click ... ok
test workspace::inventory::tests::dense_map_reveals_the_last_row_and_choosing_the_same_palette_tool_resumes_painting ... ok
test workspace::tests::smooth_brush_is_shared_by_floor_fill_bands_and_tabs_without_editing ... ok
test workspace::tests::smooth_brush_tab_and_first_typed_press_create_one_undoable_floor_or_fill ... ok
test workspace::tests::paint_elevation_tab_activates_exterior_walls_only_after_navigation ... ok
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 165 filtered out; finished in 1.81s
    Finished `dev` profile [unoptimized] target(s) in 1.54s
```
