# UI-G1: typed height before the first press

Local correction 93214a759533bf41c9a6a41634b189c5d354b4a8
Tree 94fadb1f4444e45d3e0fad0a976aa14d4ef9d8ac
Parent 9e7f3722451ccbfc3f72e5eb8f9d34ac12c020cb

Focused default-feature tests in a detached checkout with synthetic maps, offline.
Not a full stock gate, native capture, performance measurement or independent review.
No storage, engine or history changes.

## What failed

The focused valid field held the next exact height, but the map used the committed
brush until the press. From 0 to -11.7 (1x, no color, no Enter), an occupied tile
was indistinguishable from the background. At 0.5 and 1.4 in a shared band,
the caption still said Empty at 0.5. Both tests failed on the parent. The model
test initially failed to compile because neither explicit-height helper existed.

## What changed

The existing elevation field yields one pass-local preview. It is valid only in
its originating map and focus context. The displayed band, chosen layers, walls,
links and seed/brush hover use that height; the initial camera uses the committed
band until commit. Invalid input cannot apply the previous brush. The same
ordered input path still resolves the first press before editing. Two additive
editor-model methods are read-only:

- Session::preview_stroke_at(&self, at: Point, level: Elevation) -> Option<Stroke>
- Session::would_change_at(&self, at: Point, level: Elevation) -> bool

Old methods delegate with the committed elevation. Actual strokes continue to
use the session's committed height and the same editable-range check.

## Verification

Both formatting checks, 11 focused editor-model tests, 78 desktop tests and both
strict all-target Clippy checks passed. See observed.txt for per-stage sanitized
excerpts and hashes of original logs. Replay from the corrected repository root,
one command at a time (2 build jobs, 6 GiB cap, no swap):

```sh
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
cargo fmt -p editor-model -- --check
cargo fmt --manifest-path desktop/Cargo.toml -- --check
cargo test -p editor-model --test session --locked --offline -- preview_at_an_exact_height doors_stay floor_and_erase_rectangles fill_ --test-threads=1
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- workspace::tests::pending:: toolbar_alignment smooth_brush canvas:: inspect:: workspace::tests::view_ workspace::tests::paint_elevation_ workspace::elevation:: map_tabs_restore_the_view workspace::inventory::tests::map_picks workspace::inventory::tests::smooth clicking_a_brush_selects_its_tool brush_shortcuts_need_a_fresh_map_press a_map_click_cannot_use_a_stale_brush_after_a_panel_press map_tabs_reveal long_map_names_leave_status palette workspace::diagnostics::
cargo clippy -p editor-model --locked --offline --all-targets -- -D warnings
cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings
```

For a focused preimage control use the new pending.rs file and its single
workspace tests module declaration on a disposable copy of the parent, without
the production changes. Select fill_previews_the_same_occupied_or_empty_seed_as_enter
and same_band_hover_uses_the_exact_draft_without_an_edit. For the API absence
control apply only the new editor-model session test to that parent and select
preview_at_an_exact_height. The final tests include additional positive checks.

At 1x and 1.5x, compare Fill over 3x3 occupied and center-hole patches at -11.7
with and without Enter, both color modes. The focused preview keeps the original
dungeon and revision; the occupied center reads Tile Space #5 at -11.7 · Fill erases,
the missing center reads Empty at -11.7. The press removes nine or creates #9;
one Undo restores the original floors and Redo restores the entire edited map.
Also check 0.5 to 1.4, first stacked picks and tab restoration, side preview,
Links, Escape, invalid input, and Initial framing after a narrow resize. Existing
controls cover pan, zoom, dividers, active drags, batched versus split presses,
caret and ordered keyboard input.

## Diagnostic corrections retained

- green-api: full dungeon equality correctly held across preview, but incorrectly
  expected an allocation cursor to rewind after a real wall commit plus Undo.
  Boundary high water was Some(1), originally None. Dungeon::restore unions the
  cursors. The final test preserves full identity across preview and checks exact
  restored geometry and the retained cursor after Undo. No history code changed.
- green-expanded: the camera center alone was not invariant after a fractional
  resize. At 1.5x the next pass rounded the right edge 615.03125 to 615.0 and
  compensated the X center from 0.5 to 0.49873957. Zoom and world under the old
  press remained exactly 12.396484 and (0.5, 0.5). The final assertion checks
  those exact invariants plus the created cell and ID. No delay or tolerance.
