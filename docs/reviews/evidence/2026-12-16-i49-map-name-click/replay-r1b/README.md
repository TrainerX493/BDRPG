# Map-name history regression (R1b)

Use disposable source copies and a private Cargo target. The egui_kittest inputs run the workspace and the real shortcut router with synthetic input, without a native window. They create only temporary projects.

The failing source is `7d967fd5cb91c26cb2722a5e04c6ef396ff192fc`, tree `9da674cb969e0e5136025d5bebf221c369aef1f6`. With egui 0.36.2, the map-keyed widget ID preserves row hit-testing, but its text Undo can restore a cancelled draft from an earlier rename of the same map number, even from another project. `r1b.diff` keeps that ID and resets only the text undoer when the field first requests focus for a new draft.

Run from the disposable checkout. Set `kit` to the absolute path of this kit. Use cached locked dependencies and Rust 1.100.1. Example for Linux with a user systemd session:

```sh
(cd "$kit" && sha256sum -c SHA256SUMS)
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
export CARGO_TARGET_DIR=/path/to/private/cargo-target
trial() {
    systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- \
        cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
        "$@" --test-threads=1 --nocapture
}
```

## RED and fix

On the failing source, apply the tests-only patch and run:

```sh
git apply "$kit/regression-only.diff"
trial workspace::tests::map_name_undo_stays_in_the_current_edit --exact
```

RED must be `"Cancelled name"` versus `"Walk"`, not a compilation or focus failure. Undo restored a cancelled draft in the same project. Use a clean copy of the failing source for the fixed source:

```sh
git apply "$kit/r1b.diff"
trial map_name_undo_stays map_tabs_ a_new_map_starts fields_pending_rename workspace::inventory::tests::find_
```

The persistent test covers same-project and cross-project ID reuse at UI scales 1.0 and 1.5. It batches two text fragments in the first focused pass, checks text Undo and Redo, then sends Ctrl+Z together with a row click. The click inspects without opening. Only after editing ends do Ctrl+Z/Ctrl+Shift+Z undo/redo the map's saved floor edit.

## Independent and companion checks

In the fixed source, insert the contents of `name-history.rs`, `row-controls.rs` and `extra-history.rs` before the `/// Opens the context menu of the map row` comment in `desktop/src/workspace.rs`. The last fragment uses the second's `r1_name` helper. Run `trial i49_r1_ i49_r1b_`. With only the first fragment, `trial i49_r1_name_history` is also a standalone RED on the failing source. The older base `4ea4d8f2c08f368e47fc8b0af15eec8364b091ab` passes that replay's cross-project control at both scales while exhibiting the inherited same-project behavior.

Other rerun controls came from the original click replay kit's `expanded-controls.diff` plus `docs/reviews/evidence/2026-12-14-i49-tabs/reinspection/r1c/whole49-naming.rs`. Those cover click partitioning, input ordering, cancellation, stale geometry, focus/Find and exact legacy/graded records.

## Mutations

On a fresh fixed copy, apply one mutation at a time. Run its exact test and check the assertion described in `observations.txt`, then reverse the mutation and verify the original passes again.

```sh
git apply "$kit/mutations/no-reset.diff"
trial workspace::tests::map_name_undo_stays_in_the_current_edit --exact
git apply -R "$kit/mutations/no-reset.diff"
```

No native run, physical input, full final gates or release/editor artifacts were produced for this correction pass.
