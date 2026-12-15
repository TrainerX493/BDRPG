# Graded floor elevation ordering: synthetic replay

Correction: 3910d4657b400133a83ff998464429fbb426aee2
Previous candidate: 5679293a65d02e9c6f0bb827dcc42a39bdfb783e
Corrected tree: 86a379560e4a0b21d33faed1b0da6a94f5933d77

`ordered.rs` is the independent R1c test, copied byte-for-byte. `ordered.txt` contains only its 96 public-safe case rows, not process output or local paths. All 96 matched.

On an isolated checkout at the correction, verify these files with `sha256sum -c SHA256SUMS`. Temporarily insert the exact `ordered.rs` fragment inside the existing `workspace.rs` test module (immediately before `paint_elevation_ordered_replacement_uses_the_following_text_for_floor_and_fill`). Leave the original receipt unchanged. Use the normal offline default build settings:

```sh
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- \
  cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
  review_r1c_ordered_replacement --test-threads 1 --nocapture
```

Remove only that temporary insertion from this disposable checkout. The committed controls then run with:

```sh
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
  paint_elevation zoom_in_the_same_frame plane_camera_leaves_ordinary
cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings
```

The old behavior made `3.1 → Up → Select All → 6.0 → Floor` author 6.1 when batched. The correction gives 6.0 in one update or several. An Up after the replacement must still give 6.1. The negative ring control `3.1 → Up → Select All → −0.6 → Fill` fills the ninth tile at −0.6. The partial carry control `1.9 → Up → Backspace → 4 → Floor` gives 2.4, not 1.5. Checks use actual authored floors, revision and undo/redo, not just the spinner. This receipt is default-feature headless evidence only; dedicated native and OS IME testing are separate.
