# Preview movement in Lantern Abbey

[PR #353](https://github.com/TrainerX493/BDRPG/pull/353) compares clean release builds of `533f1ee1` and `0d462920`. The [pinned recordings, input times, binary hashes and stills](https://github.com/TrainerX493/BDRPG/tree/543712846cb358b6c1bdf2160c566c05f85d68ee/branch-p3-preview-movement-130-119) use the same synthetic project, without a random seed. Start is #288 facing north, revision 0. Both runs use the opening view, default overlays, dark theme, High camera and 1× speed on private Sway with GLES2 and Vulkan on Intel Iris Xe, Mesa 26.3.1.

Run from the repository root in each checkout with fresh paths.

```sh
cargo run --locked --offline --example demo_project -- Abbey
(cd desktop && cargo build --locked --offline --release)
proof=docs/reviews/evidence/2026-12-24-pr353-preview
tools/native-check.py desktop/target/release/bdrpg-editor Abbey captures --steps "$proof/keys.py"
tools/native-check.py desktop/target/release/bdrpg-editor Abbey motion --steps "$proof/walk.py"
```

Use the scripts from the reviewed branch on both builds. The old and new traces record 1280×720 at scale 1. The traces ending in 15 use `--size 1366x768 --scale 1.5`. E takes one step east and Shift+Q restores the initial frame. On the new build at scale 1, repeat with `remap.py` to bind right strafe to J and Shift+J. E then leaves the player at #288 and Shift+J reaches #289.

[The route](route.csv) groups identical Tile Space and facing labels in consecutive RGB frames from `walk.py` at 1280×720. Read the 208×18 rectangle at (926, 268) before encoding. Frame numbers start at zero and times use the input trace’s monotonic milliseconds. The GIFs show 12 frames per second from a nominal 24 samples per second. Sampling intervals vary, so use the tests for step durations.

W steps north and Shift+S comes back. D turns east. Holding Shift+Q passes through the doorway at #219 and up the ramp to #127. Shift+E returns through the same seven links and stops at Wall #193, still facing east. A turns north. The same keys left the earlier build at Start throughout.

In a disposable copy of `0d462920`, reversing the left strafe and giving Run Back the walking pace made three release tests fail. The door test reported west instead of east, the movement keys test saw a 0.24 s nudge instead of 0.12 s, and the Back hold test counted too few nudges. All three passed without the mutations.
