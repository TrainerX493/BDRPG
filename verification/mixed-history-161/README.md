# Mixed typed history on two maps (#161)

This Bend proof compares two abstract models: an editor model with Undo and Redo stacks, and an independent reference with a timeline and cursor for each map. For either of two fixed seeds, either starting map, and every admitted sequence of up to 24 synchronous typed calls, they agree at every step. The comparison includes the open map, the map actually used, the typed result and both maps' complete ordered histories, including Start, facing and symbolic revisions.

One seed gives each map a different Tile Space numbered `#18`. After an Open, the editor model uses its own active map, not the reference's intended-map annotation. Changing Wall Height, Start or Start Facing records a new frame and replaces only that map's Redo future. Equal edits and refusals preserve both histories. Undo and Redo restore the exact retained records without editing the other map.

The [approved declaration](source/declaration.bend), [written scope](approval/M4-STATEMENT.md) and [interpretation](approval/MEANING.md) define the boundary. The written scope keeps its original draft heading so its bytes still match the approval. Approval permitted work on this proof; it does not record a signature. The [proof entry](verdict_entry.bend) passed pinned Bend and an independent direct BendTT replay. The same kernel rejected an invalid replacement for the root proof body at that theorem. See the [verification record](../../docs/reviews/I161-mixed-two-map-proof.md).

## Verification

From the repository root:

```sh
python3 -IB tools/check-mixed-history-161-sources.py verification/mixed-history-161
```

Verify checks the inventory and pinned bytes without Bend or Lean. The [approval manifest](approval/PACKET.sha256) is the unchanged identity of the original D2 packet. This checkout includes its approved sources, interpretation and dependency pins, but not the complete historical packet or installed tools.

For an optional verdict outside Verify, check the published dependency pins against the actual Bend 2.0.40 and Lean 4.34.0 installations. In an isolated copy of this folder, run `BEND_NO_TELEMETRY=1 bend verdict_entry.bend --verdict` and require exit 0 and `ALL PROOFS CHECK`. Emission with `-o` is a separate command.

The proof does not establish Rust or editor behavior, native input routing or authorization, delayed requests, diagnostics, persistence, raw revision labels or history-cap eviction. [#193](https://github.com/TrainerX493/BDRPG/pull/193) compared 24 finite Rust histories with disjoint IDs, not the shared-#18 seed. The signed [Wall Height component](../ordinary-history-161/README.md) remains separate and unchanged. This proof does not close #161.
