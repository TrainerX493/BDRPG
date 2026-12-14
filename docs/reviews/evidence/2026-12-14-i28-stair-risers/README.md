# Preview stair faces

Compare the release editors at `07e6a46` and `5aaeec2`. The [pinned screenshots](https://github.com/TrainerX493/BDRPG/tree/bf9168ee254fb66d867ab8fdb89e75992124a17e/pr-110/) are from isolated native Sway sessions with Intel Vulkan, default features, a dark 1366×768 window at 1× and elevation colors on. Driver differences can change pixels. The trace records movement, not rendering speed.

## Replay

Use fresh directories for each checkout. Build the desktop release, then run from the repository root:

```sh
cargo run --release --locked --example bridge_project -- .evidence/bridge
cargo run --release --locked --example demo_project -- .evidence/abbey
editor=desktop/target/release/bdrpg-editor
"$editor" .evidence/bridge --size 1366x768 --scale 1 --color-elevations on --theme dark --tour fixtures/bridge-tour.json .evidence/take-bridge
"$editor" .evidence/abbey --size 1366x768 --scale 1 --color-elevations on --theme dark --tour fixtures/abbey-tour.json .evidence/take-abbey
```

For the [low-deck control](../2026-12-14-bridge-route/#too-low-clearance), make a separate project from the synthetic bridge with only #135 at level 7. Use the same options and a fresh output with this shorter script: `{"seed":1213,"steps":["right",32,33,34,35]}`.

All three `trace.jsonl` files matched their respective baselines byte for byte:

| Project | Frames per build | SHA-256 |
|---|---:|---|
| Culvert Crossing | 190 | `859ce10d076b3e169cdc9d522e3a6eb263c4d2161d3b56bc5959c683269ef0e7` |
| Lantern Abbey | 82 | `12664fcd7860a6f62f4e830864f1b787c0abfc03337cabcd53ee8f7ac274e94c` |
| Low deck | 46 | `1ebc734e7bdefa384ef18250da48ba0c30f4676d83ab27ad25bf49e27c22d4a8` |

All 318 paired images passed their sidecar CRC checks. Changed pixels stayed inside Preview.

- **Culvert Crossing:** at frame 90 the camera is at (17, 1.65, 7) m on #39 facing north. In the 393×221 crop starting at pixel (965, 52), the center column had 147 pixels with all three RGB channels below 60. After the fix it had none. The sides are still open.
- **Above and below:** the walk to #35 still passes under the deck. At frame 163, the actor has reached #135 but the eye is still in motion. The settled views at frame 171 match exactly (`2b94803a832b4dfd3facc0ebc017ecf8fb20a48629c7c5ea946c76d35cccd8d4`). The 1,750 mm deck still blocks #34 → #35 before permission.
- **Lantern Abbey:** frame 36 is the settled view north from #219 beyond Door #1. The visible steps meet. At #196 the steps are already below the camera, so matching views there are expected.

## Live checks

Click Play in Culvert Crossing, turn right, take eight forward steps and turn left. At #39 the risers meet at both scales. The 1.5× capture has no dark center rows where the original had 120. The existing flight to #119 still takes one command. This change adds no intermediate Tile Space.

Play was checked at 1280×720 and 1366×768 (1× and 1.5×). The 64 paired stops included climbing, backing down and climbing again in Culvert Crossing and Lantern Abbey. The observed IDs and headings matched. All eight repeated dark/light openings matched. On separate disposable canvas copies, painting added five and six Tile Spaces respectively. The panned and zoomed canvas pixels matched; only the saved path in the status bar differed. The saved project bytes matched at each scale.

## Checks

The regression `preview::scene::tests::stair_fronts_join_the_treads_without_closing_the_sides` failed with the old draw path and passed with the risers. `tools/verify.sh` passed 174 executable Rust tests and one doctest per profile, plus 39 Workshop checks. Desktop formatting, strict all-target Clippy, the default build, 115 desktop tests per profile and `tools/verify-desktop.sh` passed. No proof was changed or rerun.

The independent [ray comparison](probe.rs) used 192 poses and four headings. It excluded 304 edge/depth ties. All 112,320 exposed front pixels were filled, with no other changes among the 1,597,040 remaining pixels checked. On this machine, placing the additional faces in view cost time. At the foot of the stairs the median CPU render time for 768×432 rose from 2.94 ms to 9.88 ms. The view under the deck went from 9.26 ms to 9.16 ms. These measurements are for the isolated renderer, not editor FPS.

To replay from `5aaeec2`, place `probe.rs` as `main.rs` in a fresh `.evidence/r1-render-probe` under the repository root. There, use `git show 07e6a46:desktop/src/preview/scene.rs > base_scene.rs`. Copy `desktop/Cargo.toml` and `Cargo.lock`, change the desktop package name to `i110-r1-surface-probe`, adjust the two relative dependency paths for the extra directory level, and add a `[[bin]]` target of that name with `path = "main.rs"`. Run `cargo run --release` with the default features. Probe SHA-256: `7b4104943bfdc77dce1e612aedfb366013f2b399853e89a147604984deb6a1b4`.
