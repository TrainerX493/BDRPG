# UI-F2 · Preserve the grid on the first press

These checks use the real desktop workspace and shortcut router in egui, not a native window. They use stock features and disposable synthetic maps only. No native, full-suite, independent-review or publication claim.

- Before: `eaf915fa10726845b3618fd4fa2c44d41ef95265` (tree `3ab067945d45f73870fbe3d44df8ae885071b6c2`).
- Correction: `9e7f3722451ccbfc3f72e5eb8f9d34ac12c020cb` (tree `4b882d4e738e1ba2cf66a022c0668148fc07af5c`). The checked source was committed without further edits. Only `desktop/src/workspace.rs` and `desktop/src/workspace/elevation.rs` changed.

## Failure and correction

Committing −11.7 changed Band 0 (about 40 points) to Band -12 (about 51). At a wrap threshold, a 21-point toolbar row appeared before the map interpreted the press. Its center moved 10.5 points. After a manual view change the camera kept the same center, but the pointer no longer described the same world point. Reversing the width change flipped the error. A long valid draft could also expand the field, then shrink it under a held stroke.

The toolbar now reserves space for signed heights and band numbers using each font's widest digit, sign, punctuation, label and field padding. Covering the full stored range also keeps the transition from read-only heights stable. An overlong draft scrolls inside the same field. No camera, input ordering, snapping, rounding, storage or command changes.

## Replay

Use the pinned offline Linux toolchain, default features and synthetic temporary directories. Run each command separately under a 6 GiB cap with no swap. From the corrected checkout:

```sh
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
cargo fmt --manifest-path desktop/Cargo.toml -- --check
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- toolbar_alignment --nocapture --test-threads=1
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- smooth_brush canvas:: inspect:: workspace::tests::view_ workspace::tests::paint_elevation_ workspace::elevation:: map_tabs_restore_the_view workspace::inventory::tests::map_picks workspace::inventory::tests::smooth clicking_a_brush_selects_its_tool brush_shortcuts_need_a_fresh_map_press a_map_click_cannot_use_a_stale_brush_after_a_panel_press map_tabs_reveal long_map_names_leave_status toolbar_alignment palette
cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings
```

For a negative control use a separate disposable checkout at the Before pin. Insert the corrected test block in `desktop/src/workspace.rs` from `fn click_through_elevation(` through the line immediately before the test attribute for `paint_elevation_blur_commits_to_the_same_press_without_enter`, immediately before that same attribute in the parent. Leave the parent's production code untouched. Run the command filtered by `toolbar_alignment`. The committed tests check the world point as well as the authored records, so the old source can fail on the position assertion before showing the wrong records. To inspect the records, log `h.state().session.map().dungeon().floors()` immediately after the final release update without changing the input sequence.

## Observations

The temporary measurement run logged each case before checking the aggregate failures. `grid.tsv` pairs those 32 before and after observations. All dimensions and points are logical. The first case used the standard 8-point-margin harness, center (0.5, 0.5), zoom 40, and a point four units inside the top of (0,0). The rest used the full app root, the same center and zoom 12. The divider cases dragged from x=208 to the listed x. Grouped means type, press and release in one update. Split uses separate updates. No Enter or retry. The press follows the displayed cell, not the old absolute pixel if a row is already wrapped.

All 32 cases missed the target before correction. Floor placed north or, on the reverse change, south. Fill removed the north neighbor (#1) instead of filling the empty center. After correction, the 32 first presses each added the intended center ID once; every prior ID survived. Undo restored all prior records. Additional controls at 1,068 points and 1,250 points exercise near-edge Erase, an exact North/East tie and a zero-padded draft after real middle-drag and zoom input. The old source left the intended Erase tile present and drew two cells for the padded draft. The initial 1,080-point Erase/Wall control was outside its wrap threshold and passed.

An intermediate diagnostic compared the post-edit viewport with a frame taken even before the pan. It failed at 1.5×: the right boundary had already rounded from 1011.6875 to 1011.65625 during the preceding resize/pan. The same boundary stayed 1011.65625 from post-zoom through release. The committed check compares the complete post-zoom viewport, center and zoom exactly and checks the pressed world point on press and release. No delay, rounding tolerance or change to prior tests.

The 96 additional focus measurements covered 1280, 1366 and 1920 physical widths at 1× and 1.5×, Floor, Fill, Door and Inspect, starting at −32768, −12, 0 or 32767. Each control kept its geometry through focus, typing and commit. Widths measured 59 points for the field and 74 for the band. The separate threshold sweep used the 8-point-margin harness, both scales, Floor and Fill, widths 1264 through 1283 in one-point increments and the 1280/1366 physical controls. It compared ten heights, including the storage limits, plus focused signed text visibility. Floor first fit one row at 1268/1269 logical points and Fill at 1280/1281 (1×/1.5×). At physical 1280 and 1366 the Floor and Fill row counts stayed unchanged: one at 1×; three and two respectively at 1.5×. The Door control at 1280/1.5× still used two rows, but its wrapped help row grew by about 6.34 points. Narrower thresholds can wrap earlier; they now stay stable while editing.

The committed checks passed: four new tests alone, 65 related tests including those four, desktop format check and strict all-target Clippy. The related controls include Initial auto-framing, explicit framing and tab restoration, first-click and palette ownership, keyboard ordering, zoom, exact heights, edge and Fill/Erase semantics and the shared Smooth setting. `observed.txt` contains selected sanitized lines and SHA-256 identifiers of the private original logs, including the intermediate failure. Instrumentation and intermediate test variants are not in the committed tree.
