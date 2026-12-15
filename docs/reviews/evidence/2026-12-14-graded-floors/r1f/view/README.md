# Whole-level Map View and shared brush: focused replay

Linux, stock desktop features, synthetic temporary maps only. No window, native events, screenshots, performance or proof result. The UI tests use the editor's actual egui workspace and input router; the drawing tests inspect mesh colors. A successful harness interaction does not establish native delivery.

- Exact-only control: 25d7969a9f6edc0cfc75e5de2aaf2cff41c80c6d.
- View-only: b1a0a574d0ae329bc31646ffd7f679aeb8258e30, tree 7cc574a179765b8e2a763ddb93cdfffdd6c60a1b.
- Combined keyboard, storage, Session and view before the checkbox: 8a35ce3513fcd0cfe30301eb29108d4d9ecc18d3, tree e607f9729cc5bd14878c48373f61768fbfe4bad8.
- Checked UI: 6a2ca6d5f0aab434dcbcd0522349a142b6ac099a, tree 14f1886aee0a27abd723003795bf9d25c33261cf. Checks ran just before the local commit, on this source. Later integrations need their own checks.

From the checked UI root with the pinned, warmed Rust toolchain and offline dependencies, use one 6 GiB, no-swap scope per command, one command at a time:

```sh
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
cargo fmt --manifest-path desktop/Cargo.toml -- --check
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- smooth_brush canvas:: inspect:: workspace::tests::view_ workspace::tests::paint_elevation_ workspace::elevation:: map_tabs_restore_the_view workspace::inventory::tests::map_picks workspace::inventory::tests::smooth clicking_a_brush_selects_its_tool brush_shortcuts_need_a_fresh_map_press a_map_click_cannot_use_a_stale_brush_after_a_panel_press map_tabs_reveal long_map_names_leave_status
cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings
```

The final controls passed: format, 54 tests (123 filtered), strict desktop Clippy. The tests cover overlapping 0.4 and 1.4 at brush 0.5, same-band ties and wall projection, repeated clicks, separate exact Fill and Erase, framing, tabs, signed limits, the first typed press and grouped/split keys. The checkbox is initially off; Tab reaches Exterior walls first and Smooth for new floors second. One preference spans maps, tabs, tools and bands. New Floor and Fill IDs undo and redo in one edit. Reopen resets the brush, not the saved tile choice. Only the synthetic v3 extreme fixture and the added copy/reopen checks need the Linux creation path.

## Test-first controls

Use only a disposable checkout. For a negative view replay retain the view-only tests and use the pre-test production sections from the exact-only control in desktop/src/{canvas,inspect,workspace}.rs. Run the first command below, then use the full view-only source for the second. For a negative checkbox replay retain the checked UI tests and leave out just the new Floor/Fill checkbox in tool_options, as in the combined parent. Run the third command both ways.

```sh
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- view_band map_tabs_restore_the_view paint_elevation_blur_preserves_the_visible paint_elevation_blur_fills
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- canvas:: inspect:: workspace::tests::view_ workspace::tests::paint_elevation_blur map_tabs_restore_the_view workspace::inventory::tests::map_picks
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- smooth_brush --nocapture --test-threads=1
```

The original preimplementation tests produced eight expected view failures and one passing exact Fill control. An initial green attempt also opened an unnecessary context menu, so the test saw two Frame selection buttons. Using only the Inspector button corrected the query; 25 of 25 passed. Both brush tests failed with no checkbox before wiring it. A temporary measurement print in the first green brush run was removed before final verification. The sanitized excerpts retain these intermediate outcomes; they do not claim byte-identical harness logs.
