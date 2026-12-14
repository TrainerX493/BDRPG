# Run from the entrance to the landing

[Native Preview controls](https://github.com/TrainerX493/BDRPG/tree/4eda9ffd7351db23062ae37f131be447d48ba3f9/pr-106) · [Slowed replay](https://github.com/TrainerX493/BDRPG/blob/4eda9ffd7351db23062ae37f131be447d48ba3f9/pr-106/motion/run.gif) · [Build and fixture](steps.json) · [Movement trace](route.json) · [Negative controls](mutations.json)

Hold **Shift+Up** to run forward. Release it to finish the current step without starting another. A blocked step ends the run. Edit → Shortcuts shows the actual binding. The default leaves the ordinary arrows at one action per press. Run halves the animation duration for steps and stair climbs at each walking speed.

## Repeat in Lantern Abbey

Compare clean release builds `48111bc2253250ad10c72e1f6318e2edc524977f` and `f7ee5ece9308881df050aed9e6536fd154cffe0e`. The earlier build has the same desktop, kernel, crates, fixtures, manifests, lockfiles and toolchain as base `03db5dec8727e178f76d0f5bb9b21010c73587ca`. From the root of each checkout with a fresh fixture directory:

```sh
mkdir -p .evidence &&
cargo run --release --locked --offline --example demo_project -- .evidence/abbey &&
cargo build --release --locked --offline --manifest-path desktop/Cargo.toml &&
desktop/target/release/bdrpg-editor .evidence/abbey --size 1366x768 --scale 1.5 --color-elevations on
```

Use the dark theme, opening camera, map 1, revision 0, elevation 0, grid, diagnostic markers and exterior walls on, Links off. No random seed.

1. Leave movement speed at 1×. Choose **Play**. Compare the controls alongside Pause and Stop on both builds. Note your Run shortcut on the new build.
2. On both builds, press Up eight times, waiting for each step to settle. Starting at #288, walk north to #265, #242, #219, #196, #173, #150 and #127. The eighth attempt should show **North: exterior wall**.
3. Start again on the new build. Hold Shift+Up through the door and up the stairs. The path should visit the same seven destinations in order, refuse the next attempt and settle on #127. Release the shortcut.

## What the evidence shows

- The captures use a clean disposable project and default shortcuts. Both runs kept the project bytes intact. The settled ordinary steps match the old build except for the Run hint (937 changed pixels in x=1175…1351, y=83…102 in all nine pairs). The final full-window PNG from the hold matches the eighth manual attempt.
- We recorded the isolated native output with grim on headless Sway. In [route.json](route.json), 19 counts Tabs to Play, Return starts the walk and lowercase labels name stills. For the hold, press left Shift, then press and hold Up for 2.42 s. Release Up, then Shift. The 90 captured frames use those key events. Use actual Shift key events. The preliminary modifier-only virtual signal on the first review build produced one ordinary step, not the requested Run. The observed Tile Space and refusal come from exact status comparisons against the manual run. The listed times are the sample midpoints in milliseconds after requesting input, **not** animation durations.
- The GIF stacks two crops of the same frames: Preview and status (336×244 at x=1024, y=104) above the marker (336×248 at x=500, y=344). It takes the nearest recorded frame for each 1/30 s interval and plays at 12 fps with held ends. Sample indices start at zero. It illustrates movement, not frame-rate performance.
- The built-in `--capture` opening views matched twice at 1280×720 and 1366×768, scales 1 and 1.5, dark and light. Sidecars differed only by commit. Running `python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/tour` with a fresh output directory gave 82 unchanged scripted PNGs, the same trace and the same movie.
- `tools/verify.sh` passed (171 Rust tests per profile). `tools/verify-desktop.sh` passed including the isolated picker. Both desktop profiles passed 111 tests. In a scratch copy, each of 8 independent [substitutions](mutations.json) failed its named test under `cargo test --manifest-path desktop/Cargo.toml --locked --offline -- --test-threads=2 preview::panel::tests::native:: preview_speed old_preview_bindings`. All 8 matching tests passed before and after restoration.
