# Which way was blocked?

[Three native comparisons](https://github.com/TrainerX493/BDRPG/tree/94d4769f1c237bcd6eecb4fb0ba3614065fcae68/branch-p3-i28-step-reasons) · [Input and build pins](steps.json) · [Settled frames](contrast.json) · [Negative controls](mutations.json)

The direction is the step attempted, not the direction the player faces. On a missing link the hint uses the existing wall-contact test. On a physical obstruction it uses the reported edge and matching boundary ID, not the route's nominal door. Missing evidence, ambiguous choices and permission refusals must not name a guessed wall.

## Repeat in Lantern Abbey

Compare clean release builds `dc76547702f2476ba3d05d72674c0efcc6f34eec` and `ea27e6b555dfc98eab8dcd3e6f6826f6351a6b61`. The before frames come from [the previous wall-contact run](../2026-12-14-i92-contact/walk.json). Its desktop, kernel, crates, fixtures, manifests, lockfile and toolchain match base `a665e946774684e1d5b511b4a2aa7f052e43d8d2`. From the root of each checkout with a fresh fixture directory:

```sh
mkdir -p .evidence &&
cargo run --release --locked --offline --example demo_project -- .evidence/abbey &&
cargo build --release --locked --offline --manifest-path desktop/Cargo.toml &&
desktop/target/release/bdrpg-editor .evidence/abbey --size 1366x768 --scale 1.5 --color-elevations on
```

Use the dark theme, opening camera, map 1, revision 0, elevation 0, grid, diagnostic markers and exterior walls on, Links off. No random seed. Tab 19 times to Play and press Enter, then let every action settle. In [steps.json](steps.json) the initial number counts Tabs. The lower-case labels name captures.

1. Back up with Down at #288. Facing stays north but the hint reads **South: exterior wall**.
2. Press Up three times to reach #219 through the door. Left, Up twice, Right and Up twice lead to #171. Try Up again: **North: blocked by Wall #7**. Down then reaches #194 and the warning clears.
3. In a separate copy, change only `door_height_mm` from 2200 to 1799 in `project.json`. Launch that copy. Press Up three times from Start: **North: blocked by Door #1** at #242.

## Observed on the same host

- We captured only the isolated editor output with grim on headless Sway. The three refusal frames differed only within x=1034…1271, y=322…341. The other five PNGs matched byte for byte. Both fixtures retained their original bytes. These settled stills do not measure motion or test pointer input.
- The built-in `--capture` opening views matched twice at both 1280×720 and 1366×768, scales 1 and 1.5, dark and light. All eight matched the earlier build. Sidecars differed across builds only by commit. Run `python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/tour` with a fresh output directory: the 82 scripted PNGs, trace and movie matched. Neither test drives a live refusal.
- `tools/verify.sh` passed all 14 steps (171 Rust tests per profile, 39 Workshop checks). `tools/verify-desktop.sh` passed including the isolated picker. Both desktop profiles passed 103 tests, including long-ID hover, permission ordering, ambiguous faces and clearing a stale reason. Each of seven [one-at-a-time substitutions](mutations.json) failed its named test using `cargo test --manifest-path desktop/Cargo.toml --locked --offline preview::` in a disposable copy. All 30 Preview tests passed before and after restoring the originals.
