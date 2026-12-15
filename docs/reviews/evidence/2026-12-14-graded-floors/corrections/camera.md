# Continuous support and camera

The center of each Tile Space still carries the authored height. The trace reports the supported committed pose, not the interpolated eye. See `desktop/src/preview/route.rs` and `desktop/src/preview/panel/tests.rs` at `5df7710135eef70e6b914b57a9338c74b1e88925`, directly above `d597d387a9a68be8dcf57e33a3f47bd49a32d461`. Patch SHA-256 from `git diff --no-color --no-renames --binary HEAD^ HEAD`: `62fcd3de2704dae34492c91b1d5d65eece05127ddd821df271cb7df6e6b6b117`.

Five focused physical cases failed as expected before the change, on `4e086fcdaf5db8daab5d50e5c378ea239950c43e`: supported headroom, the live launch height, the trace height, side approach and a mixed step into the slope. An initial text check also caught the old stairs reason. These are before/after regressions; no extra mutation result is claimed. The 13 focused controls and strict desktop Clippy passed after the change:

    cargo test --manifest-path desktop/Cargo.toml --locked --offline -- plane_camera a_low_eye_rises turn_and_step_from_an_inspected_tile a_door_needs_clearance only_a_directed_physical_flight the_dock_updates_one_texture
    cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings

Use the default dimensions. Place tiles 1, 2 and 3 at x = 0, z = 0, −1 and −2 and elevations 0, 0.6 and 1.2. Mark tiles 1 and 2 Smooth and start on 1. The synthetic tape `{"seed":493,"steps":[2,"left","right",3,2,1]}` produces 55 samples. At sample indices 0, 9, 18, 27, 36, 45 and 54, check:

| Value | Start | First | Turn | Turn | Top | Reverse | End |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Tile Space | 1 | 2 | 2 | 2 | 3 | 2 | 1 |
| z (m) | 1 | −1 | −1 | −1 | −3 | −1 | 1 |
| Supported base (m) | 0.01875 | 0.16875 | 0.16875 | 0.16875 | 0.300 | 0.16875 | 0.01875 |

The continuous support along the centerline in meters is `clamp(0.075 × (1.25 − z), 0, 0.300)`. The camera eye is 1.65 m above its own support. A turn on tile 2 must not move its center. Pause, a mixed entry and a 0.01875 m side rise are separate live controls. An unrelated 64-row whole-height tape with a door, step, explicit stair and portal had the same BLAKE3 on both commits: `8b5496b09c90c2335dd3ded26dd4116b9e1c2a89871a719f747fd7adc157ce85`. Text checks cover the stairs reason at 1× and 1.5×. These synthetic checks are not a substitute for the actual renderer captures.
