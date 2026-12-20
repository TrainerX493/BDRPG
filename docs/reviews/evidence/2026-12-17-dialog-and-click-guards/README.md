# Dialog and click guards (#151, #152, #153)

These fixes change what a click does, not what the editor draws, so the evidence is the new tests failing on the base and passing on the branch, plus mutation checks that show each test depends on its fix. Every test drives the real `workspace::show` and `dialogs::show` through `egui_kittest` at 1366×768 with a 1/60 s frame step.

- Base: `master` at `6686a51`. After: this branch. Rust 1.100.1, Linux x86_64, 4 cores.
- [before.log](before.log): the branch's new tests on the base. Running them there needs the shim in [before-side.patch](before-side.patch): the tests call `Editor::ask`, which the base doesn't have, so the patch adds one that only sets the prompt, as the base does. Seven of the eight new tests fail. `renaming_another_map_from_its_menu_keeps_the_typed_name` passes on the base and is kept as regression cover.
- [after.log](after.log): the same tests on the branch, all passing, and the older `a_brush_button_cannot_retarget_an_earlier_map_click`, which still passes.
- [mutants.log](mutants.log): [mutants.py](mutants.py) breaks one fix at a time and reruns the matching tests. Every mutant fails at least one test.
- After the [R1 review](https://github.com/TrainerX493/BDRPG/pull/158#issuecomment-7794023580), three tests were added: `a_click_elsewhere_in_a_slow_frame_never_acts_on_the_map_menu` (L1), `a_click_elsewhere_in_a_slow_frame_never_presses_a_shortcuts_button` (L2) and `keyboard_still_presses_a_guarded_dialog_button` (S3, regression cover for Enter and Space). They were not run on the base; mutants M8 to M12 show the first two depend on their guards. `after.log` includes them.

| Issue | Failing on base | Mutants that fail it |
|---|---|---|
| #151 press elsewhere, release on a dialog button | `delete_map_needs_the_press_and_the_release_on_delete` | M1 plain `clicked()`, M2 ignore where a held press began |
| #151 held press confirms the next prompt | `a_close_request_while_cancel_is_held_never_acts_on_the_next_prompt`, `a_press_outside_held_while_the_prompt_changes_never_closes_the_next_prompt` | M3 shared modal ID, M2+M3 |
| #152 + drops the typed name | `adding_a_map_while_naming_one_keeps_the_typed_name` | M4 |
| #153 slow-frame click on +, a brush, Edit → Cut or Delete | `a_click_elsewhere_in_a_slow_frame_never_adds_a_map`, `…never_picks_a_brush`, `…never_cuts_or_deletes_from_the_edit_menu` | M5, M6, M7 |
| R1 L1 the map menu's Add map, Rename and Delete… | `a_click_elsewhere_in_a_slow_frame_never_acts_on_the_map_menu` (added after R1) | M8, M9, M10 |
| R1 L2 the Shortcuts dialog's Cancel and binding buttons | `a_click_elsewhere_in_a_slow_frame_never_presses_a_shortcuts_button` (added after R1) | M11, M12 |

Run the full suites with `cargo test --locked` and `cargo test --locked --features remote` in `desktop/` (312 and 318 tests on the branch after the R1 follow-ups).

The original run above fed egui the event sequences a slow frame delivers; it did not use a real window.

## Exact integration correction

[Independent Max review](https://github.com/TrainerX493/BDRPG/pull/158#issuecomment-7815129701) and a second independent execution checked the corrected same-frame nonpointer test. The positive [execution transcript](mixed-apply-positive.log) uses the same test as the [removal-only control](mixed-apply-control.log), which fails the keyboard outcome after the input-frame assertion. The exact test blob is `fbfb4a0614fe42decfb3342f6914b4e14f1e8623`. See the independent report for the pinned runtime receipt provenance.

The [pinned Sway comparison](https://github.com/TrainerX493/BDRPG/tree/4e841d181fb20093d1f850f76c21199d4288fbc0/pr-158) shows ordinary pointer Apply from 3.000 m / Revision 0 to 3.751 m / Revision 1, unsaved, in both `df1ed962` and `73366a89`. This is native preservation evidence on a synthetic fixture, not a real slow-frame reproduction, a native accessibility-platform test, a direct dispatcher observation, a new elevation-entry policy, or a Bend proof.
