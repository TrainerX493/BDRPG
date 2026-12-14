# Walk the same route at three speeds

[Native menu comparison](https://github.com/TrainerX493/BDRPG/tree/8f9dee90f0369c72ea928c0d7dde4c6c06bd7b49/branch-p3-i28-preview-speed) · [Slowed replay](https://github.com/TrainerX493/BDRPG/blob/8f9dee90f0369c72ea928c0d7dde4c6c06bd7b49/branch-p3-i28-preview-speed/motion/walk-speeds.gif) · [Build and frame pins](steps.json) · [Sample times](timing.json) · [Negative controls](mutations.json)

**View → Preview movement speed** changes how long a step or stair climb takes. It starts at 1×. Try 0.5× to examine the doorway or 1.5× to cross the room faster. A new setting applies to the next step, not the current one.

## Repeat in Lantern Abbey

Compare clean release builds `ea27e6b555dfc98eab8dcd3e6f6826f6351a6b61` and `48111bc2253250ad10c72e1f6318e2edc524977f`. The earlier build has the same desktop, kernel, crates, fixtures, manifests, lockfiles and toolchain as base `5de69f25f1add24fb6815b32fb94e421b81c3f5a`. From the root of each checkout with a fresh fixture directory:

```sh
mkdir -p .evidence &&
cargo run --release --locked --offline --example demo_project -- .evidence/abbey &&
cargo build --release --locked --offline --manifest-path desktop/Cargo.toml &&
desktop/target/release/bdrpg-editor .evidence/abbey --size 1366x768 --scale 1.5 --color-elevations on
```

Use the dark theme, opening camera, map 1, revision 0, elevation 0, grid, diagnostic markers and exterior walls on, Links off. No random seed.

1. Compare **View** before and after. On the new build, open **Preview movement speed** and check that 1× is selected.
2. For each rate, start a fresh session. Set the rate before pressing **Play**, leaving 1× untouched on the default run. Press Up three separate times, waiting for each step to settle. Repeat the default walk on the old build.
3. All four runs should face north at **#288 → #265 → #242 → #219**. Watch how long it takes the door to grow in view. The route and final view must not change.

## What the evidence shows

- The four settled full-window PNGs match across the four runs. The project bytes never changed. The live route uses ordinary steps, not a stair climb. The desktop tests also check stairs (440 ms divided by speed), flat steps (240 ms divided by speed), changing speed mid-step, fixed 160 ms turns and a 180 ms wall nudge.
- We used grim on an isolated headless Sway output. In [steps.json](steps.json), integers count Tabs, lowercase strings name snapshots and a key paired with 23 requests 23 samples. The View comparison opens the menu with three Tabs and Enter, then eight Tabs and Enter on the new build. These are capture notes, not required shortcuts.
- The GIF stacks 336×212 crops (x=1026, y=106) of the Preview image and its status. Each row uses the recorded sample nearest each 1/30 s interval after the key request, then plays at 12 fps with held ends. [timing.json](timing.json) lists sample midpoints in milliseconds, selected zero-based frame indices within each run and states (s = start, m = moving, e = end) from exact RGB comparisons of the inner view. Capture and input latency vary. This illustrates the change, not a frame-rate benchmark.
- The built-in `--capture` opening views matched twice at 1280×720 and 1366×768, scales 1 and 1.5, dark and light. All eight matched the earlier build. Sidecars differed only by commit. Running `python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/tour` with a fresh output directory gave 82 unchanged scripted PNGs, the same trace and the same movie.
- `tools/verify.sh` passed (171 Rust tests per profile). `tools/verify-desktop.sh` passed including the isolated picker. The desktop suite passed in both profiles (105 each). In a scratch copy, each of six independent [substitutions](mutations.json) failed its named test under `cargo test --manifest-path desktop/Cargo.toml --locked --offline preview::`. All 32 Preview tests passed before and after restoration.
