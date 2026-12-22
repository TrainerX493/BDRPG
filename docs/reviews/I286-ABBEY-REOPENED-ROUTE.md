# #286: Lantern Abbey ordinary route after Save/reopen

Refs [#286](https://github.com/TrainerX493/BDRPG/issues/286). The [#290 sample replacement and native review](https://github.com/TrainerX493/BDRPG/pull/290#issuecomment-7936671985) already checked both travel directions and separate bound Save/reopen. The earlier native session was read-only; the Rust test walked before saving and checked the reloaded authored records, but did not walk the reopened map.

This test-only addition reuses the existing expected route and assertions before saving and again after the bound Save and a fresh `Project::open_with_copy`. It compiles the reopened map and starts a fresh Preview. The same 15 fixed Tile Space states (14 moves) must occur in order: `288 → 265 → 242 → 219 → 196 → 173 → 150 → 127 → 150 → 173 → 196 → 219 → 242 → 265 → 288`. The route goes through Door #1 in both directions; all other travel is ordinary Walk. Each stored traversal must allow Walk, each move must commit the expected destination, and the original Save/reopen byte and record equality and occupied-folder refusal assertions remain.

## Exact source and review

- Base: `8870d2c7933d7187ced5eba05ba4f9655ab3b229`; test-only candidate tree: `4b60eec99a0c56c6cf5c3d567058a2070d0d9470`; canonical patch SHA-256: `1d40778abf76fe7b9b2c7086a7565e4b51f0491c64327e04fa36a83790805df0`.
- Only `tests/abbey_route.rs` changed in that tested tree; SHA-256: `dbff9539525614113f0a90b2b8716846daf31b741c8177301045eea0649ee1c3`. Independent source review and a separate guarded execution checked that exact source. This review note adds documentation only.

## Executed checks

Both executions used separate fresh targets, Rust and Cargo 1.100.1, four offline jobs, `-D warnings`, a 6 GiB cap and no swap. The exact focused selection was:

```sh
cargo test --locked --offline --test abbey_route freshly_generated_abbey_keeps_its_walls_and_walks_the_ramp_both_ways -- --exact
```

The independent run also specified `--test-threads=1` and ran `cargo fmt --all -- --check` before the test.

| Execution | Observed result |
| --- | --- |
| Author | Test terminal output: 1 passed, 0 failed, 1 filtered; compile 6.86 s, test 0.03 s. Peak 627,511,296 bytes, no OOM. The wrapper lost the child exit fields through variable expansion and exited 2 after the passing test output; no author format or child exit-code PASS is claimed. |
| Independent | PASS: format, Cargo test and guarded wrapper all exited 0; 1 passed, 0 failed, 1 filtered. Compile 6.42 s, test 0.04 s. Peak 616,726,528 bytes, no OOM. |

Receipt SHA-256 values (raw logs contain local paths and are not published):

- Author test: `899e14601c6e57400879c8ae8089ed0d4e6ba33e521fcc35de56273c7b015a52`; author wrapper: `aca13d267f015289ec2539b07dfb10963497d3929a8d2d9e1fccc9b49f639fa4`.
- Independent test: `c40873eb31c245593fc8b3f2c6bb383c5cc8786e3424b845506b9b6ff2683f4d`; independent scope: `76fca299acf116003ec81319fd23f8bbe4159854e8734ee8b514cd490469744d`.

The test and this note only change root `tests/` and `docs/reviews/`, outside the current Desktop or mutation workflow path filters. The normal push and PR triggers are Verify only; no hosted run is claimed here.

This is a finite typed Rust route and persistence check. No new native editor check ran. Authored fixture content, production code, signed models and historical archives are unchanged. #286 remains open for the other replacement and retirement prerequisites.
