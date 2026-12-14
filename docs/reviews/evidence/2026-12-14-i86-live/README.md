# Walk Lantern Abbey from two locations · #86

[Native clip](https://github.com/TrainerX493/BDRPG/raw/f17fbfa5a2d17c9bf665a02426d43c60e728f85d/branch-p3-i86-play-from-tile/walk/walk.gif) · [paired screenshots and extra states](https://github.com/TrainerX493/BDRPG/tree/f17fbfa5a2d17c9bf665a02426d43c60e728f85d/branch-p3-i86-play-from-tile) · [issue](https://github.com/TrainerX493/BDRPG/issues/86)

The gold marker and camera move together. Backward at the south end is refused. Five forward steps pass through Door 1 and climb to the upper landing. Left turns west. Pause, a forward press and Resume give the original westward view. The two paused screenshots are byte-identical. Stop restores the opening screen byte-for-byte.

## Replay

Compare clean releases c0a871456d28dfef801cbc612305ef9dc8b0f910 (before, detached) and 45b161a1539a7671fca4b3af0e41ab8c9d2e4e66 (after). In each checkout’s root, use a fresh ignored directory:

```sh
mkdir -p .evidence &&
cargo run --release --locked --offline --example demo_project -- .evidence/abbey &&
cargo build --release --locked --offline --manifest-path desktop/Cargo.toml &&
desktop/target/release/bdrpg-editor .evidence/abbey --size 1366x768 --scale 1.5 --color-elevations on
```

Use defaults: map 1, revision and elevation 0, dark theme, opening camera, grid and generated walls on, diagnostic markers on, navigation overlay off. No random seed or simulation clock for live input. Use Play, Down, Up five times, Left, Pause, Up, Resume, Stop. [Live trace](live-walk.json) records actual keyboard requests, displayed destinations and settled screenshot hashes. The door and stair identities come from the matching route in the separate [scripted capture](../../../agents/z-stack.md#scripted-motion), not a second live rules engine.

The isolated headless Sway session had only the editor, a disposable profile and keyboard input. The normal monitor recorder could include host output, so grim sampled the private output only. The GIF keeps all 132 samples from the action windows at 12 fps, cropped to x406–1365 and y0–599. Time spent tabbing between controls is omitted. Input times are monotonic milliseconds from the settled launch, before a 32 ms key delay. This is not a frame-rate benchmark or pointer test.

## Change the starting point

- In Outliner select Tile Space 11, then Play here and Down. [Preview moves to 34](https://github.com/TrainerX493/BDRPG/raw/f17fbfa5a2d17c9bf665a02426d43c60e728f85d/branch-p3-i86-play-from-tile/walk/back.png). Inspector still shows 11. Start remains 288.
- In a second disposable copy, replace `"start": 288` with `"start": null`. [Play here still works](https://github.com/TrainerX493/BDRPG/raw/f17fbfa5a2d17c9bf665a02426d43c60e728f85d/branch-p3-i86-play-from-tile/walk/no-start.png), even with the Missing start warning. After Down and [Stop](https://github.com/TrainerX493/BDRPG/raw/f17fbfa5a2d17c9bf665a02426d43c60e728f85d/branch-p3-i86-play-from-tile/walk/after-stop.png), the only visual difference from selecting 11 is its keyboard-focus outline. No Start is written.
- In a third copy, change `"door_height_mm": 2200` to 1799. Play, then Up three times. [The third step is refused](https://github.com/TrainerX493/BDRPG/raw/f17fbfa5a2d17c9bf665a02426d43c60e728f85d/branch-p3-i86-play-from-tile/walk/low-door.png) at 242, facing north. The player is 1800 mm tall.

All three project files retained their original SHA-256 values. Release binaries on this host: `before baa12f48ac4bb5f96643066338013c8009f47ab19bbba0ca7547a551145e4750`, `after 61fb49799063fb20fc6ab0ae11357d76fc4e4f3956b8042702b33b8e2471ef68`. The unmodified fixture is `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe`. [Stills](stills.json) records the shared settings and PNG digests for eight comparisons. Add `--capture .evidence/shot.png` to the launch command, using a fresh name, size, theme and scale per row. PNG and JSON pairs repeated exactly within each build. The second Outliner pair uses the ordinary window instead of frozen capture mode.

## Checks

- `tools/verify.sh` passed (158 tests per profile, 39 workshop checks and route/cleanup fixtures). `tools/verify-desktop.sh` passed, including the isolated picker and input checks. The editor passed 96 tests in debug and release. Formatting and default Clippy passed.
- Each entry in [mutations.json](mutations.json) is one independent replacement in a disposable checkout. Run `cargo test --locked --offline --test traversal` for the kernel or `cargo test --locked --offline --manifest-path desktop/Cargo.toml` for the editor, filtering to the listed test names. Restore before the next entry. All 15 changes produced the listed assertion failures, covering 16 new or extended tests.
- Seed 493: run `python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-a` on both builds. On the candidate also repeat to a fresh `.evidence/take-b` with `--compare .evidence/take-a`. All 82 PNGs, trace SHA-256 `12664fcd7860a6f62f4e830864f1b787c0abfc03337cabcd53ee8f7ac274e94c` and MP4 SHA-256 `9cfef58a7241bd91a3125b6c0e27665e156204c42441493eca2d5fc256f3b156` matched on this machine. Scripted permission denial is not a live lock system.

## Start status · [R1-L1](https://github.com/TrainerX493/BDRPG/pull/89#issuecomment-7689870427)

[Corrected release](https://github.com/TrainerX493/BDRPG/commit/d5fc899187f3094d85ac3abb3224e12b2d7b2d67) · [updated evidence](https://github.com/TrainerX493/BDRPG/tree/bf06bf04d3eb8df620dfb2ec1e9b9caf2aeda63c/pr-89) · executable SHA-256 `bd231cd0bf962779bf8ef6fd1c8350bdf06e754331949c1d8596ff3addcb1403`

With Start unset, [Play here on #11](https://github.com/TrainerX493/BDRPG/raw/bf06bf04d3eb8df620dfb2ec1e9b9caf2aeda63c/pr-89/walk/no-start.png) now says **Start not set**, not “Not playable.” The same text stays in the status bar during a step back to #34. [Stop](https://github.com/TrainerX493/BDRPG/raw/bf06bf04d3eb8df620dfb2ec1e9b9caf2aeda63c/pr-89/walk/after-stop.png) returns to #11. The Start label in Preview reads “Start · Not set.” An obstructed Start likewise identifies Start, not the map, as blocked. Neither message decides if the inspected tile is usable.

The four status checks in `desktop/src/preview/panel/tests.rs`, `desktop/src/workspace.rs` and `desktop/src/workspace/diagnostics/tests.rs` failed on the earlier wording and passed on the correction. To reproduce the negative control in a disposable copy, keep the corrected tests and restore only the status function’s earlier messages from a8529fa2bc6c2946aeffd139eb8e27060e2a879a. The corrected release passed both stock verification scripts, debug and release Clippy, and all 96 desktop tests in each profile.

The clip and its timing trace above are the original recording, not a new recording of this fix. The same 12 settled states, the separate Play here and low-door walks, eight opening captures twice, and all 82 scripted frames, trace and movie matched byte-for-byte on the corrected build. While playing on the no-Start copy, all changed pixels were within the 233×20 text region at (440, 743). All three disposable project hashes remained unchanged.

### Reproduce the independent movement probe

Use the archived [probe](r1-probe/probe.rs) from the independent review. Copy it with its own manifest and lock to the intended relative depth in a fresh checkout:

```sh
mkdir -p .evidence/r1 &&
cp -R docs/reviews/evidence/2026-12-14-i86-live/r1-probe .evidence/r1/logic &&
cargo run --manifest-path .evidence/r1/logic/Cargo.toml --locked --offline
```

Running the unmodified probe against the correction reproduced 2,496 attempts: 120 moved, 120 denied after geometry, 2,256 stopped before permission. It checked 7,800 camera samples. This is a finite sample, not a proof.
