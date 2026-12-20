# Elevation units and R1e: clean landing checks

Reference: `b80ad6d1ebe1f6b412776f7f234a4d7dbf2b180e` (tree `dbe37e93766aa7ee0fe328a72b0bed9a56ff8ce7`). Candidate: `f8d30eb66b1ddd857a077a91a732fde8766625ea` (tree `420cceeaedf1360ef589af786768df91e7835fa0`). Both checkouts were detached and clean before and after. The reference was not rebuilt. The candidate rebuilt all local packages with stock features and pinned Rust 1.100.1, offline, using only matching copies of locked registry dependencies. No editor window, physical input, or owner project was used.

| Check | Result |
| --- | --- |
| Stock `tools/verify.sh` | Passed: 240 workspace tests per profile, host and Wasm lint, proof-source checks, Workshop/UI tests, exact routes and reachability, scratch cleanup fixture |
| Desktop format and strict Clippy | Passed, all targets in debug and release |
| Full desktop tests and stock `tools/verify-desktop.sh` | 232 passed per profile. The 12 isolated input cases and fake portal suite passed, including their expected negative controls. |
| Focused repeat | 131 desktop tests and 53 fixture/copy/spatial tests passed |
| Independent diagnostic replays | 13 functions passed: 316 checked rows (190 prior, 30 cancellation-owner, 96 timing in 48 compact/delayed pairs), plus exact tick-sweep and wall-guide assertions |
| Negative controls | All 22 mutations compiled and were caught by their designated runtime assertions |
| Paired fixture manifests | Both Culvert/Abbey generator pairs produced byte-identical `project.json` files |

**E117-7.** A same-spinner or canvas press does not expose text from the active elevation draft to shortcuts when Escape cancels it. This covers stock B and a digit rebound to Fill. The following Floor click keeps the existing three floors and a new Floor at the unchanged exact height makes one undoable edit. A real diversion to another control and a shortcut before genuine spinner activation remain independent.

**E117-8.** A real W after Escape selects Wall in the same spinner-release update or the next one. Cancelled text changes neither height nor revision; key-up alone does not activate a shortcut. The existing route handles the remaining events in order. No replay queue or global focus policy was added.

Earlier signed input, ordered submission, accessibility, placement, native focus transitions in matching timing controls, and the unchanged Find controls passed. Existing CLI arguments, raw capture/route fields, stored project data, and physical movement keep their original units and meaning.

- Culvert Crossing Tile Space #135: raw 12, 3,000 mm, displayed as 1.2. Manifest SHA-256: `20bf4fe01fb92397918d6dbea0297416223ddf93610e5afa4c527547170784e4`.
- Lantern Abbey Tile Space #173: raw 4, 1,000 mm, displayed as 0.4. Manifest SHA-256: `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe`.

## Release provenance

Each editor contains its own commit pin. The matching `BDRPG_COMMIT` and `BDRPG_DIRTY=false` were verified in the actual `desktop/target/release/build/bdrpg-editor/*/run/stdout` and in the exact linked release dep-info `desktop/target/release/build/bdrpg-editor/*/out/bdrpg_editor.d`. The standalone generators have no editor environment stamps; their linked build dep-info points to the correct checkout. Their executable hashes match across the pins.

| Worktree | Executable | SHA-256 |
| --- | --- | --- |
| Reference | `desktop/target/release/bdrpg-editor` | `36585d873fbc21e473ab8b3bd29f61e7ae175147fbff9213d1a50df6d96936d2` |
| Reference | `target/release/examples/bridge_project` | `ee1957896ff080c3ed78307b6b25cdcd5b14509ffade8fda14135e0155dc1b8e` |
| Reference | `target/release/examples/demo_project` | `f6f3751d0986c0d29fc94bac202da43eaf6c6e448d0cc43df9695d3e16a5d016` |
| Candidate | `desktop/target/release/bdrpg-editor` | `fdbd776a1f16c710977e04c0a1a511598618c6b7e906f42eb934cef81485a653` |
| Candidate | `target/release/examples/bridge_project` | `ee1957896ff080c3ed78307b6b25cdcd5b14509ffade8fda14135e0155dc1b8e` |
| Candidate | `target/release/examples/demo_project` | `f6f3751d0986c0d29fc94bac202da43eaf6c6e448d0cc43df9695d3e16a5d016` |

## Reproduce

From the exact clean candidate, use local Rust 1.100.1 and stock features. Run serially with two Cargo jobs, offline, in a 6 GiB scope without swap. Leave custom compiler flags, optional remote input, and target-directory overrides unset for checkout commands.

```sh
export RUSTUP_TOOLCHAIN=1.100.1 CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=2
cap() { systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
cap cargo build --manifest-path desktop/Cargo.toml --release --locked --offline --bin bdrpg-editor
cap cargo build --release --locked --offline --example bridge_project --example demo_project
cap bash tools/verify.sh
cap cargo fmt --manifest-path desktop/Cargo.toml --all -- --check
cap cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
cap cargo clippy --manifest-path desktop/Cargo.toml --all-targets --release --locked --offline -- -D warnings
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline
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

After the suites, reselect stock release artifacts with the first two build commands. Use the verified reference generators without rebuilding them. Generate each fixture pair in new disposable directories and compare the corresponding `project.json` files byte for byte.

Use a separate disposable directory outside any Git checkout for reviewer replay and mutations. Include all unchanged `fixtures/`, including `fixtures/door_and_shortcut.rs`.

```sh
git archive f8d30eb66b1ddd857a077a91a732fde8766625ea \
  Cargo.toml Cargo.lock rust-toolchain.toml src crates/editor-model desktop fixtures | tar -x -C "$DISPOSABLE"
```

Verify the supplied independent inputs against these SHA-256 hashes before appending them in order. Append to `desktop/src/workspace/tests/pending.rs` except where noted.

| Independent source | SHA-256 |
| --- | --- |
| `reviewer117.rs` | `ea7250dc6566d6ce06bc480450899ca3848ebbfa39babe777fc47ebe1ae8845a` |
| `r1b117.rs` | `24eb18f57ec2b9d7e0277e234b1421b554c49825e325aaa733b385376c36d1b9` |
| `r1c117_nav.rs` | `8f1c23bc58b51336720147734a588ec41bca9af04d0bf0d75221c13efe638100` |
| `r1c117_cancel.rs` | `8aed73d861862b3cf3f9eedff04165381d8ca1fd9594c97bbe290832ba9fbd1f` |
| `r1c117_layout.rs` | `1695a0e38422fec04c8e09819959d8213bd75341d975c3704a028a5e9c3ab45e` |
| `r1c117.rs` | `e63446f39f5c3669e6e1bb213a3a836aec43b085382b0db15560e309a9379666` |
| `r1c117_tick.rs` → `desktop/src/workspace/elevation.rs` | `dd460c0d12aa2ea48730008c8f768a689d7c7d9c0931c3bd15b5e96516033794` |
| `r1c117_guides.rs` → `desktop/src/preview/scene.rs` | `093977a736d846743e56f2b3f4bab6e83124d6d96c25bb5eb2141f363178e039` |
| `r1d117_cancel_owner.rs` | `c346734dcb12a8565f69cc825990275d21e0bfcc55e37f9fc285912d2688e609` |
| `r1d117_timing.rs` | `09975be8c580ca258051b2ca68fcb8d4c07eb61c9d4d093ffb7326427fb7cb6a` |

```sh
unset R117_RAW_BASE
(cd "$DISPOSABLE" && cap cargo test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- \
  reviewer117_ r1b117_ r1c117_ r1d117_ --test-threads=1 --nocapture) >"$REPLAY_LOG" 2>&1
python3 -IB "$EVIDENCE/check-elevation-replay.py" "$REPLAY_LOG"
python3 -IB "$EVIDENCE/check-elevation-r1c-replay.py" "$REPLAY_LOG"
python3 -IB "$EVIDENCE/check-elevation-r1d-replay.py" "$REPLAY_LOG"
```

Check the replay rows, not merely the diagnostic exit code. Restore the exact disposable source without the appended probes before running mutations, and use a separate log directory. Do not launch the mutated application.

```sh
cap python3 -IB "$EVIDENCE/negative-elevation-r1e.py" "$DISPOSABLE" "$MUTATION_LOGS"
```
