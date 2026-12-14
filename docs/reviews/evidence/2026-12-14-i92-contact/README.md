# #92 · A brief camera nudge at a wall

[Before and after](https://github.com/TrainerX493/BDRPG/raw/550fe245cbaa8321571c786d695df3cd5d0a966f/branch-p3-i92-preview-wall-bump/motion/contact.gif) · [Full frames and comparison](https://github.com/TrainerX493/BDRPG/tree/550fe245cbaa8321571c786d695df3cd5d0a966f/branch-p3-i92-preview-wall-bump) · [Low door](https://github.com/TrainerX493/BDRPG/raw/550fe245cbaa8321571c786d695df3cd5d0a966f/branch-p3-i92-preview-wall-bump/motion/low-door.png)

A refused step at a wall changes only the eye position. The player, marker, facing, Tile Space and project stay put. The camera takes 60 ms to approach the wall and 120 ms to settle. Its reach is the least of 60 mm, 3% of a cell and one quarter of the player’s body width. A refusal during a legal step or turn waits for arrival. Pause, focus loss, Stop and a new legal action clear the effect.

## Repeat the walk

Compare clean release source `d5fc899187f3094d85ac3abb3224e12b2d7b2d67` (before) and `dc76547702f2476ba3d05d72674c0efcc6f34eec` (after). The earlier release has the same desktop, kernel, crates, fixtures, manifests, lockfile and toolchain as the integration base `ff718d0`. In each checkout, use a fresh working directory for the fixture:

```sh
mkdir -p .evidence &&
cargo run --release --locked --offline --example demo_project -- .evidence/abbey &&
cargo build --release --locked --offline --manifest-path desktop/Cargo.toml &&
desktop/target/release/bdrpg-editor .evidence/abbey --size 1366x768 --scale 1.5 --color-elevations on
```

Use the default dark theme, opening camera, map 1, revision 0 and elevation 0. Leave grid, diagnostic markers and exterior walls on and Links off. Press Tab 19 times, then Enter to play. Allow each step to settle before the next.

1. At #288 facing north, press Down. The doorway briefly shrinks as the camera eases back toward the exterior wall.
2. Press Up three times through Door 1 to #219. Turn Left, go forward twice, turn Right and go forward twice. At #171 facing north, press Up again. The courses on Wall 7 spread apart and settle. Down now moves to #194.
3. In a fresh copy of the original fixture, change only `door_height_mm` from 2200 to 1799 in `project.json`. Play from Start and press Up three times. The low door stops the player at #242 without a nudge.

## What the evidence covers

[Input trace](walk.json) records both releases, steps, settled captures and project hashes. [Walls](contrast.json) and [door](contrast-door.json) list 112 native samples in all. A number in the steps means Tab count; a key and count together mean one press and that many samples. Other names identify settled stills.

As on #86, the isolated Sway output contained only the editor. We sampled it with grim instead of recording any host monitor. FFmpeg pairs the two runs by sample index, crops each to 336×244 at (1026,106), adds labels and replays all 38 wall samples per build at 8 fps with short holds. It is not a timing or pointer-input benchmark.

- Against the matching pre-refusal or settled frame, only the new camera image changed: four samples at the exterior and six at Wall 7. Differences stayed inside x=1034…1353, y=110…289. Full frames 3 and 21 illustrate the motion. The 36 low-door samples across both builds had no such change.
- Eight settled comparisons matched across builds, including a legal step after contact. Both project files retained their original bytes.
- All eight opening views (1280×720 or 1366×768, scale 1 or 1.5, dark or light) matched the previous release. Each still repeated exactly. The scripted Abbey tour matched all 82 PNGs, its trace and video. The tour does not exercise live wall contact.
- The default desktop suite passed, including the isolated file picker, and 101 tests passed in both desktop profiles. The workspace passed all 14 verification stages (170 Rust tests per profile and 39 Workshop checks on the capture revision). [Eight targeted mutations](mutations.json) each failed the named test in an isolated copy. Restore each original before the next mutation and run `cargo test --manifest-path desktop/Cargo.toml --locked --offline preview::` for each change.

No movement rule, save format, scripted renderer or public kernel API changed.
