# Desktop elevation units: integrated verification

Reference: `b80ad6d1ebe1f6b412776f7f234a4d7dbf2b180e` (tree `dbe37e93766aa7ee0fe328a72b0bed9a56ff8ce7`)

Candidate: `555b4f08702daa04cc64f09493e2ca348c986448` (tree `0ec7730f249d8360bd031e6da25c6c49bf1607a7`)

Both worktrees were detached and clean. Only disposable synthetic projects were used. The native application was not launched. Release builds used default features, Rust 1.100.1, no custom Rust flags and unchanged lockfiles. Commands ran serially with offline resolution, two Cargo jobs and a 6 GiB memory limit without swap. The three local Rust packages were rebuilt at each pin; prebuilt inputs were limited to locked registry packages.

## Results

| Check | Observed result |
|---|---|
| `tools/verify.sh` | Passed: 240 workspace tests per profile, host and Wasm lint, proof-source hashes, 24 Workshop tests and 15 UI tests, exact walk and reachability outputs, and the cleanup fixture. |
| Desktop formatting and strict Clippy | Passed on all targets in debug and release. |
| Full desktop tests | 216 passed in debug; 216 passed in release. |
| `tools/verify-desktop.sh` | Passed: 12 isolated input cases, the fake portal cases, missing-bus handling and both expected negative controls. No real desktop or account was used. |
| Focused repeat | 114 desktop tests and 53 spatial, compatibility and saved-copy tests passed. |
| Five elevation mutations | Each deliberately wrong implementation compiled and failed its designated runtime assertions. |
| Paired fixture generators | The two release builds produced byte-identical project manifests for Culvert Crossing and Lantern Abbey. |

The Culvert deck (#135) retains raw level 12 and 3000 mm, displayed as 1.2. The Abbey chamber (#173) retains raw level 4 and 1000 mm, displayed as 0.4. Generated manifest digests:

- Culvert Crossing: `20bf4fe01fb92397918d6dbea0297416223ddf93610e5afa4c527547170784e4`
- Lantern Abbey: `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe`

The focused checks cover exact signed hundredths, first-press placement, 0.1 nudges, negative custom dimensions, both Outliner heading modes, preserved selection, saved-copy round trips, tight status warnings, capture compatibility and wall guide phase and fading. The existing route-tape digest and raw obstruction height assertions passed. These were implementation checks, not independent review.

The negative controls caught:
1. Displaying the old scale in the editor and the new capture field.
2. Dropping the hundredth on entry or save.
3. Reinterpreting the legacy `--elevation` flag and rescaling raw capture and obstruction data.
4. Drawing wall guides at the old pitch.
5. Omitting the oblique pixel footprint from wall guide filtering.

## Release binaries

Paths are relative to the reference or candidate worktree. The editor's exact `BDRPG_COMMIT` and `BDRPG_DIRTY=false` were verified in Cargo's build-script stdout and rustc dependency info. Each editor binary contains its own commit pin. Both generator binaries were rebuilt from each pin and are byte-identical because their code is unchanged.

| Worktree | Executable | SHA-256 |
|---|---|---|
| Reference | `desktop/target/release/bdrpg-editor` | `36585d873fbc21e473ab8b3bd29f61e7ae175147fbff9213d1a50df6d96936d2` |
| Reference | `target/release/examples/bridge_project` | `ee1957896ff080c3ed78307b6b25cdcd5b14509ffade8fda14135e0155dc1b8e` |
| Reference | `target/release/examples/demo_project` | `f6f3751d0986c0d29fc94bac202da43eaf6c6e448d0cc43df9695d3e16a5d016` |
| Candidate | `desktop/target/release/bdrpg-editor` | `63f3550ddd4301013d6122cf6ab70877612d4efffaae732f03aaf02a8fa36d98` |
| Candidate | `target/release/examples/bridge_project` | `ee1957896ff080c3ed78307b6b25cdcd5b14509ffade8fda14135e0155dc1b8e` |
| Candidate | `target/release/examples/demo_project` | `f6f3751d0986c0d29fc94bac202da43eaf6c6e448d0cc43df9695d3e16a5d016` |

The serial wrapper's final provenance lookup expected an older Cargo output filename and exited after every gate had passed. The exact compile-time stamps and hashes above were verified directly using the actual Cargo paths. No gate was skipped or altered.

## Reproduction

Use clean detached worktrees for the two pins. Set `CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true RUSTUP_TOOLCHAIN=1.100.1` and leave custom Rust flags and target-directory overrides unset. Run each invocation in a separate 6 GiB, no-swap scope. On Linux with a user systemd session, use `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 --` before each invocation. Run these commands from each worktree root:

```sh
cargo +1.100.1 build --manifest-path desktop/Cargo.toml --release --locked --offline --bin bdrpg-editor
cargo +1.100.1 build --release --locked --offline --example bridge_project --example demo_project
```

Candidate only:

```sh
bash tools/verify.sh
cargo +1.100.1 fmt --manifest-path desktop/Cargo.toml -- --check
cargo +1.100.1 clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
cargo +1.100.1 clippy --manifest-path desktop/Cargo.toml --all-targets --release --locked --offline -- -D warnings
cargo +1.100.1 test --manifest-path desktop/Cargo.toml --locked --offline
bash tools/verify-desktop.sh
cargo +1.100.1 test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- \
  paint_elevation toolbar_alignment workspace::tests::pending:: smooth_brush_ \
  view_band_picks_and_cycles map_tabs_restore_the_view long_map_names_leave_status \
  workspace::inventory::tests:: diagnoses::tests:: capture:: wall_guide signed_guide_phase \
  generated_wall_contact crest_trim no_daylight_at_the_wall_base one_planar_floor both_inside_walls \
  courses_follow_world the_dock_fades the_dock_also_fades the_capped_dock \
  preview::route::tests:: graded_copy_ marked_graded_copy_ unmarked_graded_source_keeps_save \
  --test-threads=1
cargo +1.100.1 test -p bdrpg --locked --offline --test bridge_route --test graded_project \
  --test graded_floors --test graded_contacts --test graded_planes --test graded_seams --test marked_copy
```

For each executable pair, use the generated project from the same fixture to compare project manifest bytes. The CLI, original capture-sidecar elevation and machine-facing trace height fields keep their original units. Only the candidate adds a separate `display_elevation` field. The native image and real input gates are separate; the desktop probe uses an isolated synthetic input and portal harness.

The portable negative-control script takes the candidate checkout and an existing empty scratch directory outside it. It requires the exact candidate and does not edit the checkout. Run it in its own scope:

```sh
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
  python3 -IB negative-controls.py "$CANDIDATE" "$SCRATCH"
```
