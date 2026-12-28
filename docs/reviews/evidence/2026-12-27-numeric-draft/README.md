# Elevation and wall height input

The clean candidate `2e36d43e805dcfecc5860c29550437991df9f0c6` and GitHub merge trial `c1ec9c1694312413f1a044cac052a08fe5cc4a1f` share tree `7857b0d221c1ebd4069e09733172755eba19c54e`. The base was `b8399256c9d0b4574a2957fcdd0e5f58b307c5eb`.

## Native input

Build each revision with Rust 1.100.1 and `tools/build-desktop.sh`. On the candidate, run `tools/verify-desktop.sh` before the native checks. Follow the [resource limits](../../../development/WORKFLOW.md). Copy [the Cardinal and Archive fixture](../2026-12-27-auto-wall-stroke/fixture.json) to a fresh directory as `project.json`. From the repository root, supply absolute paths for the fixture directory, a new output directory and this folder's `steps.py`.

```sh
tools/native-check.py desktop/target/release/bdrpg-editor "$fixture" "$output" --steps "$steps"
```

Run again on the candidate with a new output directory and no `--steps` for the standard painting, panning and zoom check. Each result records the binary hash and display settings. Both custom runs used the opening camera, default overlays, dark theme, no seed or simulation, private Sway and Vulkan. The script pauses the private editor while it queues the click and keys.

Both revisions paint floor 41 at (6, 0) at 0.6. In the [comparison](https://github.com/TrainerX493/BDRPG/tree/cedadcaea927d38a46be760c418556fd3f34e2a9/pr-381), the wall draft reads 1.6 on both sides. Only the candidate moves focus on Tab so Space checks Exact height. The Inspector still shows 3 m. Apply saves 4,000 mm, Undo keeps the floor and restores 3,000 mm, and Redo restores the applied state. Saved bytes match across revisions.

| Saved state | SHA-256 |
|---|---|
| Apply and Redo | `3158ebf86074f95be80b5f5cddba464aac6c055120a7c989a0885d7b613c2a61` |
| Undo | `e42716a9b48a030a02245cbb13ca0d4d1f22147a15ca9c3c8b911aea38400375` |

## Input-method events and failure controls

The [seven independent probes](probes.patch) inject events in memory. They do not exercise an OS input method. Apply the patch with `git apply` on a disposable candidate checkout and run `cargo test --locked --offline reviewer_ -- --test-threads=1 --nocapture` in `desktop`. The [results](probes.txt) include 24 arrow sequences with and without a frame between focus and input.

[Each of 56 cases](controls.tsv) passed on the candidate and failed under the indicated change. For 54 cases, the runner enabled one change at a time in a disposable test build. To reproduce one failure, use its key in [changes.json](changes.json). Each entry gives the file relative to `desktop/src`, the original text and its replacement. For the two cases marked `d0fe4103`, substitute only that revision's `desktop/src/numeric_draft.rs`. Keep the candidate tests and run `cargo test --locked --offline "$test" -- --exact` in `desktop`. The two stale-focus controls trigger AccessKit's missing-focus assertion. The table records one failing control per test.
