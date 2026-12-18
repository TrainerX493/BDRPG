# Tile Space IDs stay reserved on their own map (#161)

The [single-map case (#172)](https://github.com/TrainerX493/BDRPG/pull/172)
checks retirement through Undo and a new branch. The
[shared-ID case (#198)](I161-SHARED-TILE-ID-HISTORY.md) edits existing
Tile Spaces on both maps. This test combines allocation and map switches:
each map gets new Tile Spaces, and a new branch on one map must leave the
other map's next ID and pending Redo alone.

## Fixture and expected trace

Create two empty in-memory maps, A and B, with A open. Each Floor command
starts and immediately commits one ordinary single-cell model stroke at
the center of the named flat cell (z = 0, level = 0). No map switch or
history call happens during a stroke. The test supplies no Tile Space ID
to the edit; the Floor tool must choose it.

| Frame | A's tiles | B's tiles |
| --- | --- | --- |
| 0 | None | None |
| 1 | #1 at x = 0 | #1 at x = 8 |
| 2 | #1 at x = 0, #2 at x = 2 | #1 at x = 8, #2 at x = 10 |
| 3 | #1 at x = 0, #3 at x = 4 | Not used |

The frame symbols are map-local. The table below gives each map's current
frame and next available ID as `frame/next`. A `+` means it can Redo.
Only nonzero frames have Undo. All typed calls in the trace must succeed.

| Call | Open | A | B |
| --- | --- | --- | --- |
| Initial observation | A | 0/1 | 0/1 |
| Floor x = 0 | A | 1/2 | 0/1 |
| Floor x = 2 | A | 2/3 | 0/1 |
| Open B | B | 2/3 | 0/1 |
| Floor x = 8 | B | 2/3 | 1/2 |
| Undo | B | 2/3 | 0/2+ |
| Open A | A | 2/3 | 0/2+ |
| Undo | A | 1/3+ | 0/2+ |
| Floor x = 4 | A | 3/4 | 0/2+ |
| Undo | A | 1/4+ | 0/2+ |
| Redo | A | 3/4 | 0/2+ |
| Open B | B | 3/4 | 0/2+ |
| Redo | B | 3/4 | 1/2 |
| Floor x = 10 | B | 3/4 | 2/3 |
| Open A | A | 3/4 | 2/3 |

Check both maps' exact floor IDs and cells, next IDs and Undo/Redo
availability after every call. Observe displayed revision labels only on
the active map: record them on first open or successful Floor commit,
then require the same label when returning to that frame. A's frame 1
has the same label when its next ID is 2, 3 or 4. B's real Redo must still
recover its #1 and its original revision after A branches. Its subsequent
Floor edit must get #2, even though A no longer has that ID available.

## Focused check

```sh
cargo test --locked --offline -p editor-model --lib \
  map_local_tile_allocation::floor_ids_stay_reserved_per_map_across_a_branch -- --exact
```

This is one finite observation of ordinary in-memory editor model behavior,
not a proof. It does not exercise native input, authorization, persistence,
history-cap eviction, ID exhaustion or other ID namespaces.
