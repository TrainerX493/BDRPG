# Look past the doorway without turning

[Live Preview](https://github.com/TrainerX493/BDRPG/tree/84dfae606169539e23d30367c1bfe32f8e6b74e4/branch-p3-i28-preview-look) · [Drag replay](https://github.com/TrainerX493/BDRPG/blob/84dfae606169539e23d30367c1bfe32f8e6b74e4/branch-p3-i28-preview-look/motion/look.gif) · [Build and fixture](steps.json) · [Pointer trace](look.json) · [Negative controls](mutations.json)

Hold the primary button on the live Preview image and drag left or right. Half the image width turns the view 60°; dragging farther holds it there. Release to face forward again. The player still faces the same way. Looking up and down, manual recentering and steering toward the view aren't part of this change.

## Repeat in Lantern Abbey

Compare clean release builds `f7ee5ece9308881df050aed9e6536fd154cffe0e` and `57738f24cd918890a2762a5def38c0e698625d74`. The earlier build has the same desktop, kernel, crates, fixtures, manifests, lockfiles and toolchain as base `9e4b5277335bf21c681a58d2f825b7a583a29de9`. From the root of each checkout with a fresh fixture directory:

```sh
mkdir -p .evidence &&
cargo run --release --locked --offline --example demo_project -- .evidence/abbey &&
cargo build --release --locked --offline --manifest-path desktop/Cargo.toml &&
desktop/target/release/bdrpg-editor .evidence/abbey --size 1366x768 --scale 1.5 --color-elevations on
```

Use the dark theme, opening camera, map 1, revision 0, elevation 0, grid, diagnostic markers and exterior walls on, Links off. No random seed.

1. Choose **Play** and press Up twice, letting each step finish. From #288 go north through #265 to the doorway at #242. Hover over the middle of the image, click once and move away without holding. On hover the new build explains how to look. The camera should not turn.
2. Press at the middle of the image. Hold and sweep left, then right, through the centre. At the recorded size the drag went from x=1194 to 1050 and back to 1338 at y=200. The new build should show the wall on each side without moving the player. The old build should keep looking straight ahead. Watch the gold marker and the heading below the image.
3. Move directly down to the status label at the same x and release there. The stairs should return to the centre. Press Up once: you should reach #219 facing north.
4. Repeat with a plain click, a drag starting below the image and a vertical-only drag. None should turn the view. Try Esc, moving out of the window, Pause and switching windows while looking. Each should cancel the look; moving the pointer again without a new press should not restart it.

## What the evidence shows

- The tests used native Preview windows under an isolated headless Sway compositor with a virtual pointer and keyboard. We recorded only that disposable output with grim. Built-in opening captures freeze interaction, and a recording of the host desktop would have included unrelated windows. These are compositor events, not a physical mouse test. The input trace uses window pixels. After parking over the Preview title, 19 Tabs and Return activate Play on both builds.
- Each version received the same 37 held positions and yielded 46 recorded frames. We confirmed the sequence from the test window's pointer events; cursor warps alone had skipped the intermediate positions in a preliminary run. The earlier build kept the same view throughout. The new one showed 25 distinct views across the sweep. At both extremes 56,470 pixels differed, all inside Preview. Status, marker and all other pixels outside the 320×180 camera crop stayed put during the drag. The tooltip appears to the left on hover; its shadow touches the image. A plain click, the return to the centre and release below the image all reproduced the original full window. Both builds reached the same #219 PNG and kept the same project bytes.
- The replay stacks Preview and status (336×244 at x=1024, y=104) above the gold marker (336×248 at x=500, y=344), with a caption for each action. It plays the indexed frames at 12 fps with holds. The step after release shows the settled destination, not a transition or a timing measurement. The native sweep went 144 pixels either way (about 54°). The separate desktop tests check the ±60° clamp, unchanged eye and actor, interruption and focus handling.
- The built-in `--capture` opening views matched twice at 1280×720 and 1366×768, scales 1 and 1.5, dark and light. Sidecars differed only by commit. Running `python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/tour` with a fresh output directory gave 82 unchanged scripted PNGs, the same trace and the same movie.
- `tools/verify.sh` passed (171 Rust tests per profile). `tools/verify-desktop.sh` passed including the isolated picker. Both desktop profiles passed 113 tests. In a scratch copy, 7 of 8 independent [substitutions](mutations.json) failed their named tests under `cargo test --manifest-path desktop/Cargo.toml --locked --offline -- --test-threads=2 preview::panel::tests::native::`. Both new tests detected faults. R08 removed just the local Escape check and survived: the existing shortcut router also marks that UI pass unavailable, independently canceling the look. All 7 matching tests passed before and after restoration.
