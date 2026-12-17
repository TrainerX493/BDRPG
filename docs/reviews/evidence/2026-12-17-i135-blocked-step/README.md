# Blocked-step unit checks

Independent run on Linux at `78cf7a6328b42de420a1de8bdece8de074d4fe20` (clean, default features, locked offline dependencies). Run from the repository root. These are in-memory unit tests only. There was no native recording or input trace.

```sh
cargo test --manifest-path desktop/Cargo.toml --locked --offline -j2 --bin bdrpg-editor -- --exact \
  preview::panel::tests::a_turn_clears_blocked_feedback_and_paused_input_does_not_cue \
  preview::panel::tests::forward_door_refusal_keeps_its_identity_and_pulses \
  preview::panel::tests::stale_preview_anchor_does_not_pulse \
  preview::panel::tests::successful_run_stops_and_pulses_once_at_a_missing_route \
  preview::panel::tests::wall_feedback_waits_for_arrival_and_cancels_on_pause_or_a_new_step \
  preview::panel::tests::wall_contact_nudges_only_the_camera_then_returns_exactly \
  preview::panel::tests::plane_camera_cannot_launch_or_follow_at_old_center_headroom \
  preview::panel::tests::blocked_steps_pulse_once_toward_the_attempt_in_each_cardinal_direction
```

Output excerpt (build paths omitted):

```text
running 8 tests
test preview::panel::tests::a_turn_clears_blocked_feedback_and_paused_input_does_not_cue ... ok
test preview::panel::tests::forward_door_refusal_keeps_its_identity_and_pulses ... ok
test preview::panel::tests::stale_preview_anchor_does_not_pulse ... ok
test preview::panel::tests::successful_run_stops_and_pulses_once_at_a_missing_route ... ok
test preview::panel::tests::wall_feedback_waits_for_arrival_and_cancels_on_pause_or_a_new_step ... ok
test preview::panel::tests::wall_contact_nudges_only_the_camera_then_returns_exactly ... ok
test preview::panel::tests::plane_camera_cannot_launch_or_follow_at_old_center_headroom ... ok
test preview::panel::tests::blocked_steps_pulse_once_toward_the_attempt_in_each_cardinal_direction ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 298 filtered out; finished in 0.07s
```

Full local log SHA-256: `6dedefc782a9b35c59855d7001a9d287ca8e29a9c17c9142e3b82cea2862ca9f`. [Review and scope](https://github.com/TrainerX493/BDRPG/pull/148#issuecomment-7797004856).
