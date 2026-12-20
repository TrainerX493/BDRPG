# Outliner · Find by ID

> **Historical capture record through `71ec97a`.** “Commits after `389233b`” below refers only to the evidence update at `71ec97a`. Later corrections changed Find and `shortcuts.rs`. See [current review and evidence](../../PR91-outliner-id-search.md).

Base `ff718d0670096ab79b3f50162b7ea05018f4628f` (master, clean, which includes the live Preview from #89) has no search field. The candidate `389233ba758fdbdeb954b1a5609de240e72bf7fa` adds **Find by ID** above the Outliner list. Each side was built from its own clean worktree, one at a time, and each binary embeds its own commit:

```sh
cargo build --manifest-path desktop/Cargo.toml --release --locked --features remote
```

| Build | SHA-256 of `bdrpg-editor` |
|---|---|
| Base `ff718d0` | `31a3da5e91ea30add58ecb844cb1e5e301f40a5307dc79a417e5b6ffa87342cd` |
| Candidate `389233b` | `ba1f93e5d786459f1f52b2ed1bc1a166be577ef15db9036d323c66e7980f2fba` |

The first round of captures came from the branch before it was merged with master (base `cd838eb`, candidate `e55d362`). The independent reviewer rebuilt that candidate from a clean tree and matched seven of ten captures byte for byte; the other three differed only in where the pointer hovered. The second review found that a test broke once master's live Preview arrived, so master was merged in, the test was fixed and every capture below was taken again from the two builds in the table. The product code is the same as in `e55d362`; the Preview panel on the right now comes from master. Commits after `389233b` change only this record.

## Fixture

`cargo run --release --example walk -- create abbey` writes one `project.json` (SHA-256 `78446004ebda1c408e8fa9cdd99e134af75ebc0b8754dc64dd9af857c71de481`, regenerated and matched after the captures). Map 2, Archive, has Tile Spaces #1 to #5 at elevation 0, Door #1 on the east side of Tile Space #1, Portal #1 from #5 to #1 and the start on #1. The number 1 names a Tile Space, a boundary, a link and the Start row at once. Nothing was saved during the captures.

## Native check

Each build ran under Xvfb (`-screen 0 2100x1200x24`, no window manager) with `BDRPG_REMOTE=1`, launched as `abbey --size 1366x768 --scale S --map 2`, dark theme, opening camera. The window was marked focused over the Bevy Remote Protocol. Input came from `brp_extras/move_mouse`, `click_mouse`, `scroll_mouse` and `type_text`, which sends a key press and its text for each character. Screenshots came from `brp_extras/screenshot` at 1366×768 physical pixels. Renderer: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan, Mesa 25.2.8.

Positions are logical points and are the same at both scales.

1. Click **Outliner** at (101, 61), then the Tile Space #2 row: (50, 142) on the base and (50, 164) on the candidate at 1×, (50, 141) on the base and (50, 163) on the candidate at 1.5×. This is the base capture and the candidate's `selected` capture.
2. Candidate: click the field at (90, 100) and type `1`. The list shows "Elev. 0 · 1 of 5 Tile Spaces", Tile Space #1, "Boundaries (1 of 1)" and Door #1. The note reads "4 rows have ID 1. Tile Space #2 stays selected but is hidden." The Inspector and the gold outline stay on Tile Space #2, and the status bar still shows Revision 0 and Saved.
3. Scroll the list down 200 pixels at (100, 195). "Stairs and portals (1 of 1)", Portal #1 and Start · Tile Space #1 complete the four rows.
4. Click **×** at (190, 100), click the field and type `9`. The note reads "No object on this map has ID 9. Tile Space #2 stays selected but is hidden." and no rows show.
5. Click **×**. The full list returns with Tile Space #2 highlighted and in view.

The same steps ran at scale 1.5. The base side has one capture per scale, so each candidate state is paired with the same pre-feature image.

Two more states ran on the candidate at both scales, each from a fresh launch with Tile Space #2 selected: `x7` shows "IDs are numbers. Type one, such as 12. Tile Space #2 stays selected but is hidden.", and typing `fwp` (F, W and P are canvas shortcuts) leaves the letters in the field. The brush, Inspect mode, palette, Inspector and revision stayed as they were.

## Regression controls

`cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings` with and without `--features remote`, and `cargo test --locked` (99 tests, 105 with `--features remote`) pass in `desktop` at the candidate.

Three tests are new and one existing test is extended. `find_by_id_matches_whole_ids_and_keeps_shared_numbers_apart` checks parsing (an optional `#`, spaces, leading zeros, signs, letters and a number too long for any ID) and the rows for IDs shared across kinds, including a link whose endpoints carry the searched number. `typing_an_id_filters_the_rows_and_never_moves_the_selection_or_runs_a_shortcut` runs at 1× and 1.5×. It types real key presses with their text, including F, W and P, which are canvas shortcuts. After every step it checks the selection, the Inspector text bounds, picking, the palette, the brush, the paint elevation and the revision. It also covers no results, clearing, clicking a filtered row, an edit that rebuilds the filtered rows and the reset after Map List. `clearing_the_search_brings_a_selection_far_down_the_list_back_into_view` selects Tile Space #400 of 512 at 1× and 1.5×, searches for 7, clears and checks that the selected row is back in view above Brushes. `map_tabs_restore_local_targets_…` now filters Garden, switches to Abbey and back with the map tabs, and checks that each map opens with an empty field and plain totals. Checks for Outliner rows look only at buttons, because the live Preview shows "Start · Tile Space #N" as plain text too.

Each mutation below was applied alone and reverted. At least one new or extended test failed every time. The last two came from the first independent review. The Start-row mutation was run again after the row checks were narrowed to Outliner buttons, and the typing test still fails on it.

| Mutation | Failing tests |
|---|---|
| The filter keeps every row | the ID test and the typing test |
| A filter change selects the first match | the typing test and four existing Outliner tests |
| The hidden-selection note is never added | the typing test |
| **×** leaves the text in place | the typing test |
| Shortcuts ignore a focused text field (`shortcuts.rs`) | the typing test |
| The Start row ignores the filter | the ID test and the typing test |
| Only a filter, not clearing it, reveals the selection | the clearing test |
| A map-tab switch keeps the search text (`tabs.rs`) | the map-tab test |
