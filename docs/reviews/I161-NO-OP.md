# I161 first slice — No-op transaction history

[Law 1B/1C issue #161](https://github.com/TrainerX493/BDRPG/issues/161) · [Defensive Rust PR #170](https://github.com/TrainerX493/BDRPG/pull/170)

| Review | Reviewed source tree | Verdict |
| --- | --- | --- |
| R1 | `fb393175`, product commit `5f29094f` | [Independent Max pass](https://github.com/TrainerX493/BDRPG/pull/170#issuecomment-7811688734): one exact in-memory regression passed; no blocking findings. |

The kernel already compares the validated full dungeon, including allocation cursors, before adding history. The editor now respects that outcome. A nonempty equal batch does not touch the map, revision, dirty state, prior diagnostic or Redo. Legitimate edits still get their revision, and rejected edits retain their previous behavior.

The focused command used Rust 1.100.1 and ran only one case:

```sh
cargo test --locked --offline -p editor-model --lib tests::validated_no_op_keeps_revision_observations_and_redo -- --exact
```

On the exact product tree it passed. With only the Session early return on `Unchanged` removed in an isolated control, the same test failed at `Ok(true)` versus `Ok(false)`; no code from that control was published. Both runs used an empty in-memory map and a normal settings edit/Undo/Redo. The existing public setters’ no-op filtering is separate from the deliberately direct internal equal batch used here.

This is a conservative Rust transaction fix and a named regression recheck, not a reproduced native user bug, native dialog correspondence, a completed Law 1B/1C, or an approved/signed Bend statement. The ordinary stock CI scope remains unchanged; no held #156 or #160 case was rerun.
