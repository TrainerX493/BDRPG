# Shared Tile Space IDs in typed map history (#161)

This is one finite Rust readback at the in-memory `editor-model::Session`
boundary. [#193](I161-MIXED-HISTORY-REFERENCE.md) sampled disjoint IDs; this
case exercises the same numeric Tile Space ID in two different maps. The
[mixed two-map Bend proof](I161-mixed-two-map-proof.md) is separate. This test
does not establish general Rust correspondence or change any proof sources.

## Fixture and expected trace

Create two independent, flat maps with ordinary authored records and add
them to one project. A has #7 at (0, 0) and #18 at (2, 0); B has #16 at
(4, 0) and its own #18 at (6, 0). All floors are at level zero. A begins at
#7/East, B at #16/West, with no Undo or Redo in either map. Construct the
Session in memory with B initially open.

Here, **seed** is the original Start and direction, **start** is #18/North,
and **turn** is #18/South on A or #18/East on B. A state marked **+** has a
pending Redo; every **start** or **turn** state has Undo. Those expectations
are specified by the table, not inferred from the Session's results.

| Call (all must succeed) | Open | A | B |
| --- | --- | --- | --- |
| Initial observation | B | seed | seed |
| Open A | A | seed | seed |
| Set Start #18 | A | start | seed |
| Set Start Facing #18 South | A | turn | seed |
| Open B | B | turn | seed |
| Set Start #18 | B | turn | start |
| Set Start Facing #18 East | B | turn | turn |
| Undo | B | turn | start+ |
| Open A | A | turn | start+ |
| Undo | A | start+ | start+ |
| Undo | A | seed+ | start+ |
| Redo | A | start+ | start+ |
| Redo | A | turn | start+ |
| Open B | B | turn | start+ |
| Redo | B | turn | turn |

Check both maps' authored records, Start direction and public Undo/Redo
availability after every call. Only the expected Start ID may differ from
the original records; Start direction is read separately. The two distinct
cells for #18 are checked explicitly. Record a map's displayed revision
when its initial frame is first open and when each edit commits. A new edit
must have a fresh label within that map; a revisited frame must recover its
exact earlier label when active. Inactive revision labels are not read
directly. The last Redo checks B's actual retained turn, not just its flag,
after A has undone and redone both of its edits.

## Focused check

```sh
cargo test --locked --offline -p editor-model --lib \
  shared_tile_id_history::shared_tile_id_follows_open_map_through_undo_and_redo -- --exact
```

Only known maps and successful already-typed, current-map operations are
in this trace. It does not exercise GUI or native input, authorization,
persistence, diagnostics, allocation, history-cap eviction, or private
history representation.
