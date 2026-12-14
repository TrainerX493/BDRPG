# Outliner · Find by ID

Base `cd838eba26de928bc85b6ccbf16b40b57aa03ab4` (master, clean) has no search field. The candidate adds **Find by ID** above the Outliner list. Both sides were built the same way, one at a time:

```sh
cargo build --manifest-path desktop/Cargo.toml --release --locked --features remote
```

| Build | SHA-256 of `bdrpg-editor` |
|---|---|
| Base | `add64f5849583eee2de9d16d1badf49e72e8558890ca3ea869360eab4d777571` |
| Candidate | `787ed1da2211c56851a689cb829b032d2c04d9247a1f7f668123f424eba8b937` |
| Reviewer's candidate | `882af5994fb049e8ef3667f97662ccbd7bada965014c482b3f3677570c605c2c` |

The first candidate was built from a dirty tree at the base, before the change was committed, so it embeds `cd838eb` as its commit. Its uncommitted changes were committed unchanged as `e55d362`. The independent reviewer then built `e6c6e99` from a clean tree (it embeds `e6c6e99`) and repeated the steps below. Seven of the ten published captures matched theirs byte for byte; the other three differ only in where the pointer hovered. Later commits change only tests and this record, so the product code is the same at the final head.

## Fixture

`cargo run --release --example walk -- create abbey` writes one `project.json` (SHA-256 `78446004ebda1c408e8fa9cdd99e134af75ebc0b8754dc64dd9af857c71de481`, regenerated and matched after the captures). Map 2, Archive, has Tile Spaces #1 to #5 at elevation 0, Door #1 on the east side of Tile Space #1, Portal #1 from #5 to #1 and the start on #1. The number 1 names a Tile Space, a boundary, a link and the Start row at once. Nothing was saved during the captures.

## Native check

Each build ran under Xvfb (`-screen 0 2100x1200x24`, no window manager) with `BDRPG_REMOTE=1`, launched as `abbey --size 1366x768 --scale S --map 2`, dark theme, opening camera. The window was marked focused over the Bevy Remote Protocol. Input came from `brp_extras/move_mouse`, `click_mouse`, `scroll_mouse` and `type_text`, which sends a key press and its text for each character. Screenshots came from `brp_extras/screenshot` at 1366×768 physical pixels. Renderer: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan, Mesa 25.2.8.

Positions are logical points and are the same at both scales.

1. Click **Outliner** at (101, 61), then the Tile Space #2 row: y 142 on the base and y 164 on the candidate at 1×, (50, 141) on the base and (50, 163) on the candidate at 1.5×. This is the base capture and the candidate's `selected` capture.
2. Candidate: click the field at (90, 100) and type `1`. The list shows "Elev. 0 · 1 of 5 Tile Spaces", Tile Space #1, "Boundaries (1 of 1)" and Door #1. The note reads "4 rows have ID 1. Tile Space #2 stays selected but is hidden." The Inspector and the gold outline stay on Tile Space #2, and the status bar still shows Revision 0 and Saved.
3. Scroll the list down 200 pixels at (100, 195). "Stairs and portals (1 of 1)", Portal #1 and Start · Tile Space #1 complete the four rows.
4. Click **×** at (190, 100), click the field and type `9`. The note reads "No object on this map has ID 9. Tile Space #2 stays selected but is hidden." and no rows show.
5. Click **×**. The full list returns with Tile Space #2 highlighted and in view.

The same steps ran at scale 1.5. The base side has one capture per scale, so each candidate state is paired with the same pre-feature image.

The reviewer's clean build added two states at both scales: `x7` shows "IDs are numbers. Type one, such as 12. Tile Space #2 stays selected but is hidden.", and `send_keys` F, W and P with the field focused type `fwp`. The brush, Inspect mode, palette, Inspector and revision stayed as they were.

## Regression controls

`cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings` with and without `--features remote`, and `cargo test --locked` (84 tests) pass in `desktop`.

Three tests are new and one existing test is extended. `find_by_id_matches_whole_ids_and_keeps_shared_numbers_apart` checks parsing (an optional `#`, spaces, leading zeros, signs, letters and a number too long for any ID) and the rows for IDs shared across kinds, including a link whose endpoints carry the searched number. `typing_an_id_filters_the_rows_and_never_moves_the_selection_or_runs_a_shortcut` runs at 1× and 1.5×. It types real key presses with their text, including F, W and P, which are canvas shortcuts. After every step it checks the selection, the Inspector text bounds, picking, the palette, the brush, the paint elevation and the revision. It also covers no results, clearing, clicking a filtered row, an edit that rebuilds the filtered rows and the reset after Map List. `clearing_the_search_brings_a_selection_far_down_the_list_back_into_view` selects Tile Space #400 of 512 at 1× and 1.5×, searches for 7, clears and checks that the selected row is back in view above Brushes. `map_tabs_restore_local_targets_…` now filters Garden, switches to Abbey and back with the map tabs, and checks that each map opens with an empty field and plain totals.

Each mutation below was applied alone and reverted. At least one new or extended test failed every time. The last two came from the independent review.

| Mutation | Failing tests |
|---|---|
| The filter keeps every row | both new tests |
| A filter change selects the first match | the typing test and four existing Outliner tests |
| The hidden-selection note is never added | the typing test |
| **×** leaves the text in place | the typing test |
| Shortcuts ignore a focused text field (`shortcuts.rs`) | the typing test |
| The Start row ignores the filter | both new tests |
| Only a filter, not clearing it, reveals the selection | the clearing test |
| A map-tab switch keeps the search text (`tabs.rs`) | the map-tab test |
