# BDRPG #111: guarded Save and shared Smooth placement preference

Core base `8c4f238d4772e628c1495a8cc125512e5308f97c`, tree `5a27dc746c7011dde803a58172832f355de35ff7`.
Guarded Save `1c91132aae9c80443380efba5c5b693bacb9421d`, tree `4dd0f3b7cd56f1f419eb6014557c5e90f7ce1faf`, tracked binary diff SHA-256 `1df3f716f6fffa3076d82e3766d23f0a76fc2c5e3d965f72d2dcb34a12c1714a`.
Shared placement preference `7638ded5b889491f9ee076f2bdab82f914c3d650`, tree `8483cebd8a990745f66335834093eb8890b03ef6`, tracked binary diff SHA-256 `6e5f88be9f5f84c4e46ae6972c00dbeb2e06c58c469e0ff87b314584e196a849`.

## Observed outcomes

- Save RED: the Session publication did not bind the new copy. The three new guarded editor cases opened a fresh form instead of processing normal Save. The unmarked mixed source already refused in-place saving. The first desktop compile caught one synthetic menu label borrow; the final RED below uses the corrected harness.
- Save GREEN: the targeted Session test and five editor tests pass. File → Save and Ctrl+S update the same recognized copy; all later writes reopen with the same authored data even after grades disappear. The source v2 bytes remain unchanged. A synthetic directory lock gives a real busy refusal and allows a deliberate subsequent Save after release. A competing recognized writer leaves the stale window's edits, history and revision intact, with no replacement or recovery offer. Explicit reopen alone accepts the new disk baseline.
- Preference RED: the boolean API existed with no stamping attached. Three controls fail because no new preferences are added; the existing atomic rejection control passes. GREEN adds single-revision marking for new floor IDs only while leaving the off default, placement and erase behavior intact. Scoped test set: four preference controls, 12 related model controls and strict model Clippy.

Normal Save uses only the guarded copy API. The explicit unused-folder form still owns first publication and Save As. A published-but-not-confirmed sync updates the saved snapshot and keeps a distinct warning; the UI path was inspected, not forced through a filesystem failure. No native app, real user projects, optional features, or arbitrary lock-ignoring race guarantee. The view and checkbox wiring belong to a separate change. These are worker receipts, not independent sign-off.

## Reproduce

Use an isolated clean detached checkout and a separate receipt directory called `$P`. Configure the project's pinned offline toolchain before running these. Default features only. Run each block at the stated commit, one heavy job at a time.

```sh
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
cap() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }

# Save RED at the core base, in a portable scratch checkout.
git apply --unidiff-zero "$P/save-red.patch"
cap cargo test -p editor-model --locked --offline --test session \
    graded_copy_switches_only_after_publication_and_keeps_the_map_and_history -- --exact --nocapture
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
    marked_graded_copy_ unmarked_graded_source --test-threads 1 --nocapture

# Save GREEN at the clean guarded Save pin, not in the RED checkout.
cap cargo test -p editor-model --locked --offline --test session \
    graded_copy_switches_only_after_publication_and_keeps_the_map_and_history -- --exact --nocapture
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
    graded_copy_ unmarked_graded_source --test-threads 1 --nocapture
cap cargo clippy -p editor-model --locked --offline --all-targets -- -D warnings
cap cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings

# Preference RED in a separate scratch checkout at the guarded Save pin.
git apply --unidiff-zero "$P/preference-red.patch"
cap cargo test -p editor-model --locked --offline --test session \
    smooth_paint_default_ -- --test-threads 1 --nocapture

# Preference GREEN at the clean shared preference pin.
cap cargo test -p editor-model --locked --offline --test session \
    smooth_paint_default_ -- --test-threads 1 --nocapture
cap cargo test -p editor-model --locked --offline --test session -- \
    smooth_paint_default_ graded_copy_switches_only fractional_strokes_and_fill square_brushes \
    empty_fill_ floor_fill_modes_ a_stroke_on_a_map_without_free --test-threads 1 --nocapture
cap cargo clippy -p editor-model --locked --offline --all-targets -- -D warnings

git diff --check
```

The RED command failures are intentional. Both overlays are relative, zero-context patches for disposable checkouts. The Save overlay reconstructs the tested harness with final rustfmt whitespace. `save-results.txt` and `preference-results.txt` are extracts of the requested results only, not raw logs.
