# Elevation units and R1: clean landing checks

Detached reference: `b80ad6d1ebe1f6b412776f7f234a4d7dbf2b180e` (tree `dbe37e93766aa7ee0fe328a72b0bed9a56ff8ce7`). Detached candidate: `1fc4fc0c81da3c5b5c359b495a9655043a1a9e1b` (tree `7002cbcf8ff674f6611591eb482b19e48b849d5a`). Both trees were clean before and after. The reference was not rebuilt. Candidate release builds rebuilt all local Rust packages and used only copied locked registry artifacts, default features, and the pinned offline toolchain. No application window, physical input, account data, or new native capture was used.

## Results

| Check | Result |
| --- | --- |
| Stock `tools/verify.sh` | Passed: 240 workspace tests per profile, proof-source checks, host and Wasm lint, Workshop and UI tests, exact route and reachability output, scratch cleanup fixture |
| Desktop format and strict Clippy | Passed, all targets in debug and release |
| Full desktop tests and `tools/verify-desktop.sh` | 224 passed in debug and 224 in release; 12 isolated input cases and the fake portal suite passed, including the expected negative controls |
| Focused repeat | 121 desktop and 53 fixture/copy/spatial tests passed |
| Independent diagnostic replay | Exact unchanged four-function replay, 38 matching diagnostic rows in a disposable source |
| Negative controls | Five conversion mutations and five R1 input mutations compiled and were caught by their designated runtime assertions |
| Culvert Crossing and Lantern Abbey | Both release generator pairs produced byte-identical manifests |

The exact signed-input replay placed −0.1 at −10 ticks even when the sign arrived on the spinner's click-release update. Pointer-first and keyboard-first `0.31` + Up + Tab placed 0.41 (41 ticks), including Floor and Fill assertions. Invalid same-update drafts refused to paint and reported a hint; disabled accessibility requests did not change the value. Regression controls covered local Undo, first input vs a rebound shortcut, resize hit ownership, interrupted focus, and unchanged Find priority.

Culvert Crossing Tile Space #135 remains raw level 12 and 3,000 mm, displayed as 1.2 (manifest SHA-256 `20bf4fe01fb92397918d6dbea0297416223ddf93610e5afa4c527547170784e4`). Lantern Abbey Tile Space #173 remains raw level 4 and 1,000 mm, displayed as 0.4 (manifest SHA-256 `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe`). Existing script arguments, original sidecar elevation and raw route/obstruction fields retain their machine units.

## Release provenance

Each editor contains its own commit pin. The same `BDRPG_COMMIT` and `BDRPG_DIRTY=false` were verified in the release build script's actual `desktop/target/release/build/bdrpg-editor/*/run/stdout` and the dep-info of the exact linked executable, `desktop/target/release/build/bdrpg-editor/*/out/bdrpg_editor.d`. The standalone fixture generators do not carry editor environment stamps; their linked release dep-info points to the correct detached checkout and both pairs' executable hashes match.

| Worktree | Executable | SHA-256 |
| --- | --- | --- |
| Reference | `desktop/target/release/bdrpg-editor` | `36585d873fbc21e473ab8b3bd29f61e7ae175147fbff9213d1a50df6d96936d2` |
| Reference | `target/release/examples/bridge_project` | `ee1957896ff080c3ed78307b6b25cdcd5b14509ffade8fda14135e0155dc1b8e` |
| Reference | `target/release/examples/demo_project` | `f6f3751d0986c0d29fc94bac202da43eaf6c6e448d0cc43df9695d3e16a5d016` |
| Candidate | `desktop/target/release/bdrpg-editor` | `6044d9f2d050f991deacbba4e591b988e339432a96ac68ae40d7f7b487a86eeb` |
| Candidate | `target/release/examples/bridge_project` | `ee1957896ff080c3ed78307b6b25cdcd5b14509ffade8fda14135e0155dc1b8e` |
| Candidate | `target/release/examples/demo_project` | `f6f3751d0986c0d29fc94bac202da43eaf6c6e448d0cc43df9695d3e16a5d016` |

## Reproduction

Use clean detached checkouts, stock features, and local Rust 1.100.1. Leave target overrides and custom Rust flags unset for these checkout commands. Run one at a time, offline, with two Cargo jobs and no swap:

```sh
export RUSTUP_TOOLCHAIN=1.100.1 CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=2
cap() { systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
cap bash tools/verify.sh
cap cargo fmt --manifest-path desktop/Cargo.toml --all -- --check
cap cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
cap cargo clippy --manifest-path desktop/Cargo.toml --all-targets --release --locked --offline -- -D warnings
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline
cap cargo build --manifest-path desktop/Cargo.toml --release --locked --offline --bin bdrpg-editor
cap cargo build --release --locked --offline --example bridge_project --example demo_project
cap bash tools/verify-desktop.sh
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- \
  paint_elevation toolbar_alignment workspace::tests::pending:: smooth_brush_ \
  view_band_picks_and_cycles map_tabs_restore_the_view long_map_names_leave_status \
  workspace::inventory::tests:: diagnoses::tests:: capture:: wall_guide signed_guide_phase \
  generated_wall_contact crest_trim no_daylight_at_the_wall_base one_planar_floor both_inside_walls \
  courses_follow_world the_dock_fades the_dock_also_fades the_capped_dock \
  preview::route::tests:: graded_copy_ marked_graded_copy_ unmarked_graded_source_keeps_save --test-threads=1
cap cargo test -p bdrpg --locked --offline --test bridge_route --test graded_project \
  --test graded_floors --test graded_contacts --test graded_planes --test graded_seams --test marked_copy
```

Use new disposable roots for the two generator pairs and compare the respective `project.json` bytes. The pre-existing reference executables need not be rebuilt if their provenance and hashes match.

Run `cap python3 -IB negative-integration-controls.py "$CANDIDATE" "$EMPTY_SCRATCH"` for the five conversion controls. The script requires the corrected exact pin and exports `fixtures/` too. For the R1 controls and the independent replay, use a clean disposable source outside any Git checkout. Include unchanged `fixtures/`, especially `fixtures/door_and_shortcut.rs`, in the export:

```sh
git archive "$CORRECTED_COMMIT" Cargo.toml Cargo.lock rust-toolchain.toml src crates/editor-model desktop fixtures \
  | tar -x -C "$DISPOSABLE"
```

Append the unchanged reviewer probe (SHA-256 `ea7250dc6566d6ce06bc480450899ca3848ebbfa39babe777fc47ebe1ae8845a`) to the disposable `desktop/src/workspace/tests/pending.rs`. From that source, with `R117_RAW_BASE` unset, run `cap cargo test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- reviewer117_ --test-threads=1 --nocapture`. Compare the rows as well as the exit status. A new click in a later update after an already rejected Tab sees the base value, not the invalid draft.

For each R1 case below, start from an unmutated disposable export without the probe, run `python3 -IB negative-elevation-r1.py CASE "$DISPOSABLE" --apply`, and replace `reviewer117_` with its test filter. Each must compile, execute, and fail the specified assertion, not fail to build.

| Case | Failing test filter |
| --- | --- |
| `pointer-before-tab` | `native_map_press_uses_the_owned_tab_prefix_or_refuses_the_edit` |
| `invalid-tab-fallback` | `native_map_press_uses_the_owned_tab_prefix_or_refuses_the_edit` |
| `first-release-text` | `first_elevation_click_keeps_the_sign_through_key_release_and_paint` |
| `disabled-accesskit` | `denied_elevation_accessibility_actions_never_change_or_advertise_a_height` |
| `rebound-digit` | `the_spinner_release_owns_a_rebound_digit_only_after_its_own_click` |
