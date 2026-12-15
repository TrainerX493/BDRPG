# R1c: focused editor corrections

The [independent UI replay](../r1b/ui/README.txt) describes the two original failures at `b8a474cdf9f19573587e54a246f96527f400d4f3`. Keep its traces and failing screenshots as controls.

- `65960f29576e33bd91ebbab11b7a0079adb5b9de` changes only the legacy regression test in `desktop/src/preview/route.rs`. A recursive sort of cloned JSON objects yields the existing BLAKE3 digest `8b5496b09c90c2335dd3ded26dd4116b9e1c2a89871a719f747fd7adc157ce85` for all 64 samples. A one-millimeter pose edit, a changed frame order and a changed coordinate order each break the digest. Production serialization stays unchanged. The received hosted failure is recorded separately; local default runs do not certify another build configuration.
- `927cc44757781f7cf2e097ed4167b0af388e0fc3` (tree `0366857943bd6891e0eeec1017ed38aa30367990`) changes only `desktop/src/workspace.rs`. Before the fix the focused checks reported 0.1 after typing 5.6 then Up, and 0.7 after an invalid 1.29 and a net Up from 0.6. On the corrected tree, 13 tests passed, including typed adjustments in both directions, repeated keys and bounds, invalid text, same-pass Fill, direct presses, field focus, wheel and Escape, as well as the tape control. Strict desktop Clippy passed.

Repeat from the latter revision in a clean checkout with the repository's pinned desktop dependencies and default features. Run serially under the project's two-job, 6 GiB, offline limits:

```sh
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- paint_elevation plane_camera_leaves_ordinary zoom_in_the_same_frame
cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings
```

These are focused harness results. The integrated release, actual authored heights in the running editor and fresh independent inspections are separate checks.

## Integrated native recheck

Both UI scales in the integrated release showed authored Tile Space #1 at 5.7, #2 at −1.4, two separate trials at 12 and −12, and #9 at −0.6 after Fill. Adjusting text did not add a map revision. Undo and redo changed the two painted floors from two to one to two. Invalid 1.29 stayed visible with its warning and the following rejected press and release left the empty map unchanged.

Two earlier captures were incomplete. On the first the text cursor obscured a digit for automated reading; on the second the narrow field lost a decimal point in OCR. Neither is the completed test. The final run checked the actual tile and Inspector in addition to the field. See [the complete paired captures and steps](https://github.com/TrainerX493/BDRPG/tree/9cd3ec06b4815c4616c8fa468f91f7f4886279ab/pr-111/typed-nudge).
