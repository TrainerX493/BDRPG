# #162 profiled side sweep: repeatable checks

Stock base: `45a9a33a15c428e281b34c2f10c79bdb41737b08`.
Stock source tree: `57ae01872c9d5f36cd0304f1d1c0d5b3ea8940e6`.
Only the three navigation files changed in the tested source tree.

Both reviewers used Rust/Cargo 1.100.1, the locked dependencies,
private fresh targets, one Cargo command at a time with four jobs,
and a 6 GiB/no-swap scope. From a checkout of the candidate:

```sh
CARGO_BUILD_JOBS=4 cargo test --locked --offline -p bdrpg --lib \
  navigation::profile_sweep_trace::compiled_profile_sweep_clears_the_exact_side_landing_transfer -- --exact --nocapture
CARGO_BUILD_JOBS=4 cargo test --locked --offline -p bdrpg --lib \
  navigation::profile_sweep_trace::side_landing_roof_blocks_the_high_sweep_without_blocking_standing -- --exact --nocapture
```

Each invocation selected one test (39 filtered) and passed in both the
author run and the independent repeat. The same exact selectors were
used for the respective controls below.

## Disposable behavior controls, not part of the candidate

1. In `src/navigation/profile.rs` only, change the sideways support
   contribution's `* width` to `* (width + 4)`. The first selector
   compiled and failed the point-list assertion. The high plane was
   162.6 mm instead of 162.5 mm; other path coordinates and the
   successful traversal check preceding it were unchanged.
   Control tree `b6a77bf200164d6878673b2d8df70e4d8372c1db`.
   Original console SHA-256:
   `d654a2ccf2a2c693b3e29a4969c1c6d45921bf25763ce4e1da13309c123c4149`.
2. Separately, change the ordinary profiled sweep's
   `clipped(a, b, range)` return to `clipped(a, b, range).and(None)`
   in the `sweep` closure. The real query still runs. The second selector
   compiled and failed the stored traversal assertion: actual
   `Some(Walk)`, expected `Some(Blocked(Surface(Custom(SurfaceId(1)))))`.
   Control tree `f26c6c815f2086bcff52d90952e269fea0fe5c04`.
   Original console SHA-256:
   `86fc87f080bf31b5a782809deb6505ea6cbd22ed63985a2eba230e312c81be30`.

These summaries cover the fixed Rust fixture. There was no native
editor, rendered-frame, Bend, or general support-equivalence check.
