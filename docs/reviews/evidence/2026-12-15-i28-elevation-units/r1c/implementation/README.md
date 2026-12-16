# Elevation units and R1c: clean landing checks

Reference: `b80ad6d1ebe1f6b412776f7f234a4d7dbf2b180e` (tree `dbe37e93766aa7ee0fe328a72b0bed9a56ff8ce7`). Candidate: `150b43818c507888577b02bae76164220aa24236` (tree `1a1d6b3c59be6f44a9647176ec7d8f2a093670c7`). Both checkouts were detached and clean before and after. The reference was not rebuilt. Default-feature candidate releases rebuilt all local packages with pinned Rust 1.100.1, offline, using only matching copies of locked registry dependencies. No application window, physical input, or owner project was used.

| Check | Result |
| --- | --- |
| Stock `tools/verify.sh` | Passed: 240 workspace tests per profile, host and Wasm lint, proof-source checks, Workshop/UI tests, exact routes and reachability, scratch cleanup fixture |
| Desktop format and strict Clippy | Passed, all targets in debug and release |
| Full desktop tests and stock `tools/verify-desktop.sh` | 228 passed per profile; 12 isolated input cases and the fake portal suite passed, including the expected negative controls |
| Focused repeat | 127 desktop tests and 53 fixture/copy/spatial tests passed |
| Both independent diagnostic replays | All 38 R1 rows and 28 R1b rows matched in a disposable exact-source export |
| Negative controls | All 13 mutations compiled and were caught by their designated runtime tests |
| Paired fixture manifests | Both Culvert/Abbey generator pairs produced byte-identical `project.json` files |

A spinner click-release retains an owned minus even with prior Find or Exterior walls focus. A same-update digit plus Enter or Tab commits the height without firing the rebound Fill shortcut. Tab commits before traversal, then follows native focus on a quiet redraw; unrelated motion and key-up do not cancel it, and a new competing click cannot receive the old suffix. The focused tests also cover the earlier grouped paint and accessibility failures. The original CLI arguments, raw sidecar elevation, route heights, and stored project values keep their machine units.

- Culvert Crossing Tile Space #135: raw level 12, 3,000 mm, displayed as 1.2. Manifest SHA-256: `20bf4fe01fb92397918d6dbea0297416223ddf93610e5afa4c527547170784e4`.
- Lantern Abbey Tile Space #173: raw level 4, 1,000 mm, displayed as 0.4. Manifest SHA-256: `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe`.

## Release provenance

Each editor contains its own commit pin. The matching `BDRPG_COMMIT` and `BDRPG_DIRTY=false` appear in its actual `desktop/target/release/build/bdrpg-editor/*/run/stdout` and in the dep-info of the exact linked executable, `desktop/target/release/build/bdrpg-editor/*/out/bdrpg_editor.d`. The standalone generators do not carry editor environment stamps; their linked release dep-info points to the correct checkout. Generator hashes match across both pins.

| Worktree | Executable | SHA-256 |
| --- | --- | --- |
| Reference | `desktop/target/release/bdrpg-editor` | `36585d873fbc21e473ab8b3bd29f61e7ae175147fbff9213d1a50df6d96936d2` |
| Reference | `target/release/examples/bridge_project` | `ee1957896ff080c3ed78307b6b25cdcd5b14509ffade8fda14135e0155dc1b8e` |
| Reference | `target/release/examples/demo_project` | `f6f3751d0986c0d29fc94bac202da43eaf6c6e448d0cc43df9695d3e16a5d016` |
| Candidate | `desktop/target/release/bdrpg-editor` | `5c144e1ba45fd823c9f93dcb8974132f40d2b3dd7e28df846e2116e9e2fa2163` |
| Candidate | `target/release/examples/bridge_project` | `ee1957896ff080c3ed78307b6b25cdcd5b14509ffade8fda14135e0155dc1b8e` |
| Candidate | `target/release/examples/demo_project` | `f6f3751d0986c0d29fc94bac202da43eaf6c6e448d0cc43df9695d3e16a5d016` |

## Reproduce

From the exact clean candidate, use local Rust 1.100.1 and stock features. Leave custom Rust flags and target-directory overrides unset for checkout commands. Run serially with two Cargo jobs, offline, in a 6 GiB scope without swap.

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
  preview::route::tests:: graded_copy_ marked_graded_copy_ unmarked_graded_source_keeps_save \
  opening_tab_suffix denied_elevation_accessibility fields_pending_rename_and_modals --test-threads=1
cap cargo test -p bdrpg --locked --offline --test bridge_route --test graded_project \
  --test graded_floors --test graded_contacts --test graded_planes --test graded_seams --test marked_copy
```

Use verified reference executables without rebuilding them. Generate each fixture pair in new disposable directories, then compare the corresponding `project.json` bytes.

For both reviewer replays and the mutations, use a separate disposable directory outside any Git checkout. Export all unchanged `fixtures/`, including `fixtures/door_and_shortcut.rs`:

```sh
git archive "150b43818c507888577b02bae76164220aa24236" Cargo.toml Cargo.lock rust-toolchain.toml src crates/editor-model desktop fixtures \
  | tar -x -C "$DISPOSABLE"
```

For replay, append the unchanged R1 and R1b probe sources, in that order, to the disposable `desktop/src/workspace/tests/pending.rs`. The two source digests are `ea7250dc6566d6ce06bc480450899ca3848ebbfa39babe777fc47ebe1ae8845a` and `24eb18f57ec2b9d7e0277e234b1421b554c49825e325aaa733b385376c36d1b9`. Run, from that source with `R117_RAW_BASE` unset, `cap cargo test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- reviewer117_ r1b117_ --test-threads=1 --nocapture`. Check its diagnostic output with `python3 -IB check-elevation-replay.py DIAGNOSTIC_LOG`, not exit status alone.

For mutations, return to an unmodified disposable export without the appended probes. Run `cap python3 -IB negative-elevation-r1c.py "$DISPOSABLE" "$LOG_DIR"`. The script covers all five conversion controls, five R1 input controls, and three R1c controls; it restores the source between cases and requires actual designated test failures. Do not launch a mutated executable outside the harness.
