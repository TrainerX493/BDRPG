# Corrections to the first review

The first pass fixed the specific issues on the initial wedge shape. The continuous-floor work then changed that shape in response to visual feedback. Use the original contact results only on the indicated commits. The new-support checks have different analytical expectations, not weaker tolerances.

## Project, S1 and S2

Use a clean disposable checkout of `63d0497b07901f9e8eb9f60220adbe4f17bd09b0`. Diff SHA-256 from `git diff --no-color --no-renames --binary HEAD^ HEAD`: `1e067300e3db5db1235a390e95e55127b75a0b987ecb4896b357bd819673c954`.

    cargo test --locked --offline --lib destination_version_tests
    cargo test --locked --offline --test create_project

Two pure version tests and six creation checks passed. Headers containing a recognized v3 map, including mixed versions, return a create-only error with “choose a separate new folder”. Unsupported versions without that header retain their existing classification. The Linux path test rejects a name that fits until `project.json` is appended. No publication is attempted when that preflight fails. These checks do not exercise any older replacement, conversion or recovery operation.

## Direct elevation entry, UI-1

Use `03fa58cc1a5210f325dd490b951e3494416fd825`. Same diff command: `6c797d765a329d4ee556d2182b8564868e8f572d0bd4c1cf1675a3e01f41048c`.

    cargo test --manifest-path desktop/Cargo.toml --locked --offline -- paint_elevation step_fronts graded_door smooth_uphill the_inspector_frames map_picks_walk_the_stack view_toggles_elevation_colors map_tabs_restore_the_view_elevation zoom_in_the_same_frame
    cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings

The original no-Enter Floor, invalid Floor and Fill failures were reproduced. After resolving the draft before dispatching the map press, all 18 focused controls and strict desktop Clippy passed. The first press must still address the grid coordinate shown under the cursor before the elevation change. Check Escape, invalid starts, a split press/release and same-frame Enter independently. Read-only selection is a separate behavior; this fix prevents accidental edits, not every possible inspection gesture.

## Physical movement

[Original wedge corrections](kernel/README.md) cover K1 and K2 before the shape change. See [the camera and pose controls](camera.md) for the continuous floor and [the summary](../../../GradedFloors.md) for the integrated revision. Graded movement adds no new formal guarantee.
