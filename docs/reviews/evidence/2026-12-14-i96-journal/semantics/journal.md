# Which map does one Floor proposal change? · #96

**Unsigned mathematical proposal.** Compare a planner with a separate journal at every prefix, including the empty prefix. An edit followed by Undo can restore the same floors while consuming an ID, retaining a Redo and leaving the project dirty.

```text
∀ s : Seed, bs : List (List Intent).
    Plan(s, bs) = Journal(s, concat(bs)) : Report

Seed     = (activeIndex, List (map, hi, List Tile))
Tile     = (id, x, z, level)
Intent   = Show(x₀,z₀,level,q,W,H,offset,count) | Tab(e,k) | Brush(w)
         | Propose(actor,e,u,v) | Settle(actor,p) | Revoke(actor,p) | Undo | Redo
Report   = BadSeed | (State, List (i, Intent, List Command, Outcome, State))
State    = (activeMap, w, Option Shown, Option P, lastRevision, List MapState)
MapState = (map, hi, now, past, future, dirty)
Shown    = (e, map, revision, w, Show arguments)
P        = (actor, p, Shown, u, v, orderedCells)
```

**Domain.** Indices and slots start at zero. Each fact has a one-based ordinal `i` in the flattened stream. References `e,p` can be wrong. Use naturals except signed coordinates and levels. Width `w ∈ {1,2}`; the display has integer pitch `1 ≤ q ≤ 160`. Map and floor IDs lie in `1..M`, `M = 2⁶⁴−1`; `hi ∈ 0..M` (0 means none). Each side independently rejects an empty registry, missing active index, duplicate map IDs, or any map with duplicate floor IDs, repeated cells or a floor ID above its mark. Tile coordinates must fit i32 and levels i16. Map-local IDs may repeat across maps. Marks may exceed every live ID.

The seed's map order fixes the tab order. All maps begin clean at revision 0 with empty histories. The first state has the seed's active map, brush 1, no display or pending work and counter 0. Later starting conditions come from **every finite prefix**, not arbitrary invented histories. Each snapshot is (revision, tiles by ID). Compare maps in tab order, both history lists nearest first, and command lists in emission order. Keep the effective mark once per map, not inside historical snapshots. A cell is (x,z,level).

## Proposed protocol

Every fact produces one receipt with the state **after** it. Changes below are exhaustive. A refusal, written `Refused(reason)`, emits no command and preserves state unless specified. `Same` also emits none unless specified. No end-of-stream flush.

- **Show** publishes a fresh epoch `e=i` on the active map with its current revision and brush. Outcome `Shown`, no command. A new display cannot retarget pending work.
- **Tab** and **Propose** first require the current epoch, otherwise `Refused(Stale)`. Tab addresses map `offset+k` if `k<count` and the map exists; else `Refused(Outside)`. Choosing the active map or the current Brush yields `Same`. A real change first emits `Cancel(P)` if pending, then `Switch(oldMap,newMap)` or `Resize(oldWidth,newWidth)`. Apply the change, clear pending and display, report `Changed`.
- **Propose** next refuses in order: `Busy` if pending; `Outside` unless `u<W,v<H`; `ReadOnly` if `q<2` or level outside −12…12. Add `(⌊u/q⌋,⌊v/q⌋)` to the shown origin. Refuse `Outside` if this anchor exceeds i32 in either direction. On the shown level take its square of offsets `0..w−1` on both axes, z outermost, x innermost. Skip only off-i32 cells, not cells beyond the display. Store P with `p=i`, emit `Stage(P)`, report `Staged`. Occupied cells remain in the target.
- **Settle** and **Revoke** require pending work and an exact match of both actor and proposal ordinal. Refuse `Missing` if none is pending, otherwise `Foreign` for either mismatch. Matching Revoke, or **either history request** while pending, emits only `Cancel(P)`, clears P and reports `Cancelled`. Never navigate on that request.
- **Matching Settle** consumes P and emits `Attempt(P)`. Skip cells already occupied at that level. If none remain, report `Same`. Assign the j-th remaining cell ID `hi+j` (j starts at 1). If any ID exceeds M, report `Refused(Exhausted(first such cell))`; publish nothing. Otherwise increment the **session-wide** counter once to r and emit one `Paint(map,r,List Tile)` in assignment order. Add exactly those tiles, advance that map's mark, push its previous snapshot onto past (keep nearest 50), clear only its future and install revision r. Clear the display and report `Changed`.
- **Undo/Redo without P** on an empty source branch refuses `Empty`. Otherwise take the nearest past/future snapshot respectively, put the outgoing snapshot nearest on the opposite branch and emit `Travel(map,direction,oldRevision,newRevision)`. Restore the chosen snapshot; retain the map's mark and global counter. Clear the display and report `Changed`. A map is dirty iff its (tiles,hi) differs from the seed; the project is dirty iff any map is.

## Independence and limits

The planner can cache a display and a proposal, stage IDs and maintain two stacks per map across bursts. The journal instead finds the last valid publication and unmatched proposal in each prefix, looks up a visible tab by enumerating the strip, locates the unique half-open lattice square containing the slot, and ranks free cells by (z,x). Use a revision line and cursor per map: on change take the prefix through the cursor, append, retain its last 51 snapshots. Count changed settlements across all maps for r. Add **all** accepted allocations on each map to its seed mark, even on abandoned branches. Share data types, not validation, routing, history, allocation or observation helpers.

Splits are comparable only for identical ordered facts, including publications and references, with identical initial and external context. Bursts have no time effects. Both plans must match the independent prefix journal; fold associativity alone would also hold for a planner that ignored every proposal.

**Static anchors at [a8f4403](https://github.com/TrainerX493/BDRPG/commit/a8f44034cb746d6c3d3a84291e4db7014769013c).** [Brush offsets](https://github.com/TrainerX493/BDRPG/blob/a8f44034cb746d6c3d3a84291e4db7014769013c/crates/editor-model/src/stroke.rs#L39-L47), [iteration](https://github.com/TrainerX493/BDRPG/blob/a8f44034cb746d6c3d3a84291e4db7014769013c/crates/editor-model/src/stroke.rs#L367-L378), [allocation](https://github.com/TrainerX493/BDRPG/blob/a8f44034cb746d6c3d3a84291e4db7014769013c/crates/editor-model/src/stroke.rs#L398-L423) and [settlement](https://github.com/TrainerX493/BDRPG/blob/a8f44034cb746d6c3d3a84291e4db7014769013c/crates/editor-model/src/lib.rs#L411-L423) motivate the stamp. [Session](https://github.com/TrainerX493/BDRPG/blob/a8f44034cb746d6c3d3a84291e4db7014769013c/crates/editor-model/src/lib.rs#L442-L491) increments a u64 for successful nonempty edits. [UndoLog](https://github.com/TrainerX493/BDRPG/blob/a8f44034cb746d6c3d3a84291e4db7014769013c/src/dungeon.rs#L428-L480) checks actual change and limits reachable past to 50; Session can retain older revision labels. Every nonempty batch here strictly adds floors. [Dirty tracking](https://github.com/TrainerX493/BDRPG/blob/a8f44034cb746d6c3d3a84291e4db7014769013c/crates/editor-model/src/lib.rs#L559-L566) compares the saved dungeon, including allocation state.

This is an additive, fixed-registry model. The token, exact lattice, display invalidation and precedence rules are proposed policy. No Rust equivalence follows. Logical revisions are unbounded; correspondence would need machine limits, exact extraction of issued commands and state, and independent evidence for [display transforms](https://github.com/TrainerX493/BDRPG/blob/a8f44034cb746d6c3d3a84291e4db7014769013c/desktop/src/canvas.rs#L27-L54) and [normalization](https://github.com/TrainerX493/BDRPG/blob/a8f44034cb746d6c3d3a84291e4db7014769013c/desktop/src/input.rs#L23-L127). No device timing, focus, shortcut, menu, directed diagnostic, per-tab view restoration, persistent error display, project management or external effects are modeled. No editor traces or proof checks ran for this design.
