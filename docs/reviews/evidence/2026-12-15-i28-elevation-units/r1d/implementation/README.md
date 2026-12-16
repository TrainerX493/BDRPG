# Elevation units and R1d: clean landing checks

Reference: `b80ad6d1ebe1f6b412776f7f234a4d7dbf2b180e` (tree `dbe37e93766aa7ee0fe328a72b0bed9a56ff8ce7`). Candidate: `b822c695a7dd3b26f2ff38ac5d36fe94a5409bd8` (tree `b04e7d038491a85448206f28cc54df226fb4958a`). Both checkouts were detached and clean before and after. The reference was not rebuilt. Default-feature candidate releases rebuilt all local packages with pinned Rust 1.100.1, offline, using only matching copies of locked registry dependencies. No application window, physical input, or owner project was used.

| Check | Result |
| --- | --- |
| Stock `tools/verify.sh` | Passed: 240 workspace tests per profile, host and Wasm lint, proof-source checks, Workshop/UI tests, exact routes and reachability, scratch cleanup fixture |
| Desktop format and strict Clippy | Passed, all targets in debug and release |
| Full desktop tests and stock `tools/verify-desktop.sh` | 230 passed per profile; 12 isolated input cases and the fake portal suite passed, including the expected negative controls |
| Focused repeat | 129 desktop tests and 53 fixture/copy/spatial tests passed |
| All independent diagnostic replays | 11 functions passed: 38 R1, 28 R1b and 124 R1c rows matched in a disposable exact-source export, plus exact tick-sweep and wall-guide assertions |
| Negative controls | All 18 mutations compiled and were caught by their designated runtime tests |
| Paired fixture manifests | Both Culvert/Abbey generator pairs produced byte-identical `project.json` files |

E117-5: Two distinct Tabs across the spinner-opening update and the next physical update match the equivalent ordinary native focus controls, including a one-pass budget. Forward-forward goes to Smooth for new floors; activating it changes only the brush default, not Exterior walls or the project revision. Native RF remains timing-dependent: rapid reverse-then-forward goes to Exterior in both control and grouped entry, while an inter-key redraw allows focus to return to Height. This compares matching timings, not timing invariance.

E117-6: Escape ends the spinner's input interval without exposing its earlier digit to the rebound brush shortcut, whether focus was established or the real click released in that update. Genuine shortcuts outside the interval still work. Earlier signed input, ordered submission, accessibility, placement and unchanged Find controls passed. The original CLI arguments, raw capture/route elevation fields and stored project values keep their machine units.

- Culvert Crossing Tile Space #135: raw level 12, 3,000 mm, displayed as 1.2. Manifest SHA-256: `20bf4fe01fb92397918d6dbea0297416223ddf93610e5afa4c527547170784e4`.
- Lantern Abbey Tile Space #173: raw level 4, 1,000 mm, displayed as 0.4. Manifest SHA-256: `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe`.

## Release provenance

Each editor contains its own commit pin. The matching `BDRPG_COMMIT` and `BDRPG_DIRTY=false` appear in its actual `desktop/target/release/build/bdrpg-editor/*/run/stdout` and in the dep-info of the exact linked executable, `desktop/target/release/build/bdrpg-editor/*/out/bdrpg_editor.d`. The standalone generators do not carry editor environment stamps; their linked release dep-info points to the correct checkout. Generator hashes match across both pins.

| Worktree | Executable | SHA-256 |
| --- | --- | --- |
| Reference | `desktop/target/release/bdrpg-editor` | `36585d873fbc21e473ab8b3bd29f61e7ae175147fbff9213d1a50df6d96936d2` |
| Reference | `target/release/examples/bridge_project` | `ee1957896ff080c3ed78307b6b25cdcd5b14509ffade8fda14135e0155dc1b8e` |
| Reference | `target/release/examples/demo_project` | `f6f3751d0986c0d29fc94bac202da43eaf6c6e448d0cc43df9695d3e16a5d016` |
| Candidate | `desktop/target/release/bdrpg-editor` | `c20e0e0b73680944dcbdcb2710506f39205dd978325474e10c2e692eedc72f10` |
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
git archive "b822c695a7dd3b26f2ff38ac5d36fe94a5409bd8" Cargo.toml Cargo.lock rust-toolchain.toml src crates/editor-model desktop fixtures \
  | tar -x -C "$DISPOSABLE"
```

In the disposable source, append the unchanged R1 and R1b probes and the R1c nav, cancel, layout and dispatch probes to `desktop/src/workspace/tests/pending.rs`, in that order. Append the tick and guide probes to the files below. Verify each source hash before use.

| Reviewer source | SHA-256 |
| --- | --- |
| `reviewer117.rs` | `ea7250dc6566d6ce06bc480450899ca3848ebbfa39babe777fc47ebe1ae8845a` |
| `r1b117.rs` | `24eb18f57ec2b9d7e0277e234b1421b554c49825e325aaa733b385376c36d1b9` |
| `r1c117_nav.rs` | `8f1c23bc58b51336720147734a588ec41bca9af04d0bf0d75221c13efe638100` |
| `r1c117_cancel.rs` | `8aed73d861862b3cf3f9eedff04165381d8ca1fd9594c97bbe290832ba9fbd1f` |
| `r1c117_layout.rs` | `1695a0e38422fec04c8e09819959d8213bd75341d975c3704a028a5e9c3ab45e` |
| `r1c117.rs` | `e63446f39f5c3669e6e1bb213a3a836aec43b085382b0db15560e309a9379666` |
| `r1c117_tick.rs` → `desktop/src/workspace/elevation.rs` | `dd460c0d12aa2ea48730008c8f768a689d7c7d9c0931c3bd15b5e96516033794` |
| `r1c117_guides.rs` → `desktop/src/preview/scene.rs` | `093977a736d846743e56f2b3f4bab6e83124d6d96c25bb5eb2141f363178e039` |

With `R117_RAW_BASE` unset, run `cap cargo test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- reviewer117_ r1b117_ r1c117_ --test-threads=1 --nocapture` and check the private diagnostic output with both `check-elevation-replay.py` and `check-elevation-r1c-replay.py`; their output is the evidence, not the test exit status alone.

For mutations, return to the corrected disposable source without appended probes and run `cap python3 -IB negative-elevation-r1d.py "$DISPOSABLE" "$LOG_DIR"`. It preserves the 13 original mutation checks with updated anchors and adds five: missing first forward move, missing prior native registration, focused Escape leakage, fresh-release Escape leakage, and restoring the wrong focus policy. Do not launch the mutated editor outside its test harness.
