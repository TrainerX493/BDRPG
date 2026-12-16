# #123 verification

Candidate: `673c6859577b22b40ddd1b13b75f1c0517a9d186` (tree `4afe82fd7c6dd875a68450a7bb8f366f7af6997a`).

## Archived opening only

`baseline-opening.png` is the real stock opening at `6ac8fcc116764d7f8cd464a2aa355b240533b50d`, before this change. It shows the synthetic Terrace Court fixture at 1280×720, editor scale 1, dark theme, start view `0.5,0.5,22`, with grid, generated walls and elevation colors. It contains no action replay. SHA-256: `4a95e8200dd03794c94c00f05dc5b7a3db40aa06aa487ebf2f7b5df2e371c73d`.

## Independent local checks

A fresh independent reviewer ran eight exact tests against the candidate. Each passed as the only selected test (266 filtered out). These are egui workspace/canvas checks, not physical input or the full suite.

| Test | What passed |
| --- | --- |
| `two_axis_scroll_pans_without_zoom_on_touchpad_and_mouse` | Fractional two-axis and line movement pan without changing scale; Shift-wheel pans sideways. |
| `ctrl_scroll_anchors_at_cursor_without_panning` | Ctrl-scroll retains the cursor landmark; delivered plain and Ctrl deltas do not mix in either order. |
| `zoom_buttons_are_accessible_centered_and_do_not_edit_at_both_scales` | Distinct accessible names, centered zoom, drawable controls, no edit; 1280×720 and 1366×768 at 1× and 1.5×. |
| `map_tabs_and_popup_keep_their_input_separate_from_map_navigation` | The tab strip still scrolls and switches tabs; dismissing the palette does not zoom. |
| `held_inspect_press_owns_view_until_release` | Scrolling during an Inspect hold does not replace the pressed Tile Space. |
| `inspect_release_is_not_retargeted_by_same_pass_scroll` | A coalesced release and scroll still pick the intended Tile Space. |
| `click_and_scroll_in_one_pass_are_safe_even_at_overview_zoom` | Click plus scroll still preserves the target below painting zoom; idle wheel pan still works. |
| `zoom_in_the_same_frame_cannot_enable_or_retarget_a_press` | The existing Floor/Door press guard still passes with the Ctrl-scroll binding. |

Before implementation, the first four exact regressions failed as expected: plain scroll zoomed; the mixed modifier case had the wrong zoom factor; both button-dependent tests reached the missing Zoom in control. Tab/popup checks preceding that missing control passed on stock. Before the Inspect correction, its three regressions selected the adjacent Tile Space #2 instead of #1; all three pass with the correction.

## Native stock run

The stock candidate at `673c6859577b22b40ddd1b13b75f1c0517a9d186` ran in one isolated 1280×720 editor window at 1× with the same synthetic Terrace Court fixture and initial camera settings. The baseline PNG is opening-only; there is no baseline input replay. The compositor used headless Sway (GLES2) and the editor used the Intel Iris Xe Vulkan adapter, Mesa 26.3.1. The five candidate PNGs are the unmodified frames captured from that process. Two consecutive nonblank opening samples matched before any input.

| Frame | What to look at: lone green Tile Space #113 near the lower left of the Map View |
| --- | --- |
| `01-candidate-opening.png` | The Map View toolbar has + and −; #113 is centered at (497.5, 513.5) with a 20×20 pixel footprint. |
| `02-candidate-pan.png` | One synthetic two-axis Wayland finger-source scroll moves the landmark 50 px right and 26 px up without changing its footprint. |
| `03-candidate-ctrl-wheel.png` | Ctrl and two synthetic discrete wheel notches grow #113 from 20×20 to 30×30 pixels while its center stays at (547.5, 487.5). |
| `04-candidate-plus.png` | Clicking + zooms about the Map View center (629.5, 381.5); #113 becomes 35×36 pixels and moves to (531.0, 508.5). |
| `05-candidate-minus.png` | Clicking − restores the Ctrl-wheel frame byte for byte. |

The status strip stayed at Revision 0 / Saved and unchanged across all shots. The fixture file SHA-256 and metadata were unchanged. The compositor, editor and replay helper were stopped and reaped. `synthetic-trace.json` records only the action steps and measurements; its coordinates are relative to the isolated editor.

This is live native rendering with synthetic input, not a physical touchpad or monitor-scaling check. There was no native paint click, middle-drag replay or test of a residual scroll delta crossing panes. The first qualifying view was captured after bounded startup polling on the same process, without switching renderers.
