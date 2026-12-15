# UI-3 implementation receipt: ordered elevation input

- Baseline: `5679293a65d02e9c6f0bb827dcc42a39bdfb783e`.
- Correction: `3910d4657b400133a83ff998464429fbb426aee2`.
- Source tree: `86a379560e4a0b21d33faed1b0da6a94f5933d77`.
- Desktop subtree: `ba650f99e998aca4a05840437f6613ac3344416a`.
- Binary Git diff SHA-256 (no color or renames, baseline to correction): `168c3167d30c7b5ffd15c7745eda82d0202f17319fe6c5579197f3c7ed7a7091`.

## Test-first replay

With the two new scoped order regressions added, but before changing the field, the following exited 101:

```sh
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- paint_elevation_ordered
```

1. Batched `3.1, Up, Select All, 6.0` resolved to 6.1 instead of 6.0 on the first Floor press.
2. Spaced `1.9, Up, Backspace, 4` produced 2.4. Its batched counterpart produced 1.5 instead of 2.4.

With the exact verified `ordered.rs` temporarily in the corrected workspace test module:

```sh
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
  review_r1c_ordered_replacement --test-threads 1 --nocapture
```

The independent 96-case probe matched 96/96, across 1×/1.5×, direct text/paste, Up/Down, before/after/both, split or batched, delayed or same-pass Floor, and real undo/redo. `ordered.txt` preserves every matched case row. The original R1c reviewer recorded 32 mismatches with the previous field. The exact reviewer fragment was removed from the implementation checkout after replay.

The corrected default build, without the temporary probe:

```sh
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
  paint_elevation zoom_in_the_same_frame plane_camera_leaves_ordinary
cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings
```

17 tests passed. Strict Clippy passed after placing a unit-test-only import with the tests. Runs were serialized in an offline user scope with `MemoryMax=6G`, `MemorySwapMax=0`, `CARGO_BUILD_JOBS=2`, `CARGO_NET_OFFLINE=true`, `CARGO_PROFILE_DEV_DEBUG=0`, pinned dependency caches and ordinary default features.

## Precision and scope

The first Floor or Fill uses the final valid number, in exact tenths. One bounded nudge stays one tenth, and malformed drafts never paint an older layer. A genuine partial edit can observe digits changed by an earlier nudge. E.g. a closed eight-floor ring at −0.6 receives its ninth floor after a batched valid replacement with −0.6. Cursor selection, repeat keys, ±12.0, drag, click-to-type, Escape, wheel zoom, ordinary geometric targeting and the canonical legacy tape remain covered.

Only the elevation field and its synthetic tests changed. DragValue still handles idle clicking and dragging. One focused egui TextEdit keeps its identity and undo history; the field resolves only the keyboard prefix through the last numeric adjustment, using egui cursor and character-buffer operations. A later suffix remains native TextEdit. Simply discarding earlier arrows at the last textual edit would fix complete replacement but lose the carry in the partial test. The prior DragValue callback exposes only the final draft, not intermediate text.

IME-bearing updates are passed to native TextEdit without ordered numeric prefix handling. There was no native application run, OS IME or Clipboard test, original map or receipt write, save/confirmation check, optional feature, or transport. The field changes neither authored elevation formats nor tape serialization. Native Floor/Fill and independent review remain separate.
