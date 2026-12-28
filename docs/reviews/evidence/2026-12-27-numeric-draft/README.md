# Elevation and wall height input

The clean candidate `efa631911ccd42bb367962908283fdbc49dd5c54` and GitHub merge trial `b9da7ec0a398e6f5fdc2df49512857e7552ef45c` share tree `777d6673f9367216dd0d4ef078f676adc7472b13`. The base was `b8399256c9d0b4574a2957fcdd0e5f58b307c5eb`.

## Native input

Build each revision with Rust 1.100.1 and `tools/build-desktop.sh`. On the candidate, run `tools/verify-desktop.sh` before the native checks. Follow the [resource limits](../../../development/WORKFLOW.md). Copy [the Cardinal and Archive fixture](../2026-12-27-auto-wall-stroke/fixture.json) to a fresh directory as `project.json`. From the repository root, supply absolute paths for the fixture directory, a new output directory and this folder's `steps.py`.

```sh
tools/native-check.py desktop/target/release/bdrpg-editor "$fixture" "$output" --steps "$steps"
```

Run again on the candidate with a new output directory and no `--steps` for the standard painting, panning and zoom check. Each result records the binary hash and display settings. Both custom runs used the opening camera, default overlays, dark theme, no seed or simulation, private Sway and Vulkan. The script pauses the private editor while it queues the click and keys.

Both revisions paint floor 41 at (6, 0) at 0.6. In the [comparison](https://github.com/TrainerX493/BDRPG/tree/5bcef65d228d3f485ed5f505b458ff5648caec4b/pr-381), the wall draft reads 1.6 on both sides. Only the candidate moves focus on Tab so Space checks Exact height. The Inspector still shows 3 m. Apply saves 4,000 mm, Undo keeps the floor and restores 3,000 mm, and Redo restores the applied state. Saved bytes match across revisions.

| Saved state | SHA-256 |
|---|---|
| Apply and Redo | `3158ebf86074f95be80b5f5cddba464aac6c055120a7c989a0885d7b613c2a61` |
| Undo | `e42716a9b48a030a02245cbb13ca0d4d1f22147a15ca9c3c8b911aea38400375` |

## Tab and menu recovery

The native trace sends Up before Tab. The two `arrow_after_tab` tests cover the opposite order, including Shift+Tab. They send a commit, Tab, Up and Space in the first update after clicking and repeat after focus settles. The immediate cases previously lost Exact height or Auto Wall going forward and Cancel or Zoom out going back. The tests check the focused control, the first floor paint and explicit wall Apply.

The `rejected_input_cannot_toggle_grid_on_release` test injects a mismatched release while Grid is pressed. Grid previously toggled. It now stays unchanged until the pointer moves back to View, the menu reopens and a fresh click toggles Grid.

## Input-method events and failure controls

The independent reviewer applied [the previous probes](probes.patch) and [the additional probes](r1q.patch), in that order, with `git apply` in a disposable copy of the corrected candidate. From `desktop`, run `cargo test --locked --offline -- reviewer_r1 arrow_after_tab rejected_input_cannot --test-threads=1 --nocapture` under the same limits. The [R1q results](r1q.txt) cover 16 Tab sequences with Right or Down, rejected navigation and the free-look preference file. The [earlier results](probes.txt) detail the 24 arrow sequences from R1o. The probes inject events in memory and do not exercise a live OS input method.

[Each of 59 cases](controls.tsv) passed on the candidate and failed under the indicated change. For 54 cases, the runner enabled one change at a time in a disposable test build. To reproduce one failure, use its key in [changes.json](changes.json). Each entry gives the file relative to `desktop/src`, the original text and its replacement. For the two cases marked `d0fe4103`, substitute only that revision's `desktop/src/numeric_draft.rs`. For the three cases marked `e7637236`, substitute that revision’s `numeric_draft.rs` and `main.rs` under `desktop/src`. Keep the candidate tests and run `cargo test --locked --offline "$test" -- --exact` in `desktop`. The two stale-focus controls trigger AccessKit's missing-focus assertion. The table records one failing control per test.
