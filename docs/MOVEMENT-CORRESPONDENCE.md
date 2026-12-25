# Movement correspondence

The native preview follows an explicitly selected directed link between node IDs. The passage workshop follows joined segment ends. The painted workshop resolves forward or back from a heading and tests wall intersections on its single-level sheet. A paint heading indexes 16 directions counterclockwise from east. The native heading type indexes 32 directions clockwise from north.

The reusable Rust `movement::continuation` function prefers a direct exit or selects a single exit within the permitted angular deviation, including across the index wrap. The painted workshop uses its Wasm adapter when forward or back lacks a direct floor. It first checks the wall ahead and supplies only geometrically available headings. The workshop permits up to four native ticks of deviation. Its automatic bend keeps the old facing and ambiguity conventions. The native preview continues to accept explicit link IDs, including links sharing a nominal heading.

## Shared regression traces

The [movement fixtures](../verification/movement-routes.json) label cells by their zero-based list index and store logical X, Z and elevation. Each move supplies a native target (`aim`) and a relative workshop input (`input`, +1 or −1). `arrive` identifies the expected node after the step for every runner without an override. It is the result most runners share; on routes the painted runner skips, it is the passage result. `nativeArrive`, `passageArrive` and a painted notice record the runners that differ. `paintedTurn` names the turn button the painted player presses before the move. `branchFrom` attaches a cell's passage piece to an earlier junction instead of the previous cell. A route never combines it with `wallAfter`, which names a wall between successive cells. [Known divergences](#known-divergences) classifies every difference.

| Trace | Native | Passage Wasm | Painted handlers |
|---|---|---|---|
| Three level cells | 0→1→2→1 | Same | Same |
| Wall between 1 and 2 | 0→1, blocked, back to 0 | Same | Same |
| North turn at cell 1 | Selected link reaches 2 | Joined segment turns toward 2 | Forward stops at 1. Turn left, then forward reaches 2. |
| Rise of one level at cell 2 | Does not move from 1. Back reaches 0. | Steps to 2 automatically. Back reaches 1. | Painted v3 cannot represent this height change. |
| Right turn at a square corner, then back | 0→1→2→1→0 | Same, without turn input | Same, with a right turn before the corner and a left turn before the last step back |
| 135° near-reversing join at cell 1 | Does not move from 1. Back reaches 0. | Joins and reaches 2. Back reaches 1. | Forward stops at 1. Back reaches 0. |
| Level 45° bend at cell 1 | Same as the 135° join | Same as the 135° join | Same as the 135° join (square tiles; centered tiles follow the bend) |
| 45° bend rising one level | Does not move from 1. Back reaches 0. | Steps to 2 automatically. Back reaches 1. | Not represented |
| 45° bend or straight rise of two levels | Does not move from 1. Back reaches 0. | Same, the height gap blocks | Not represented |
| T-junction, choosing the south branch | The selected link reaches 3 | The join is ambiguous. Stays at 1. | Turn right, then forward reaches 3 |
| Straight past a north side branch | Reaches 2 | The join is ambiguous. Stays at 1. | The direct exit reaches 2 |

Each passage adapter fixture uses one unit-length piece per cell, ending at that cell and joined at endpoints to the piece of the cell before it. This tests the sequence of visited labels. The dialects have different footprints, scale and turn geometry. The painted tests use the packaged file-selection, play, movement and turn handlers with an in-memory DOM. The Wasm tests instantiate the exact module from the offline HTML.

```sh
cargo test --locked --offline --test movement_routes
python3 editor/build.py
node --test tests/workshop.mjs tests/workshop-ui.mjs
```

The legacy passage model lives in `src/passage.rs`. The stateful Wasm adapter and its original exported symbols live in `src/workshop_abi.rs`. The Rust crate root re-exports the original six public functions. Existing passage files, Wasm callers and painted v2/v3 files retain their entry points.

## Known divergences

Each row is a difference between the implementations on the [shared routes](#shared-regression-traces). All are expected historical divergences or deliberate model differences, none is a suspected bug, and the fixtures record each one.

| Difference | Routes | Source |
|---|---|---|
| Painted forward stops at a square corner. The player must turn first; native follows the selected link and the passage follows its joined end. | North turn, right-turn corner, T-junction | Old code: `76022fc:editor/painter.js:412` ("A side exit at a square corner needs a deliberate turn"); [ARCHITECTURE](ARCHITECTURE.md) legacy-turn paragraph; [ADR 0015](adr/0015-browser-workshop-compatibility-fixture.md) |
| Native and the passage both step one level between side-by-side cells, but the passage checks only height. Native also sweeps the body, so a wall or low ceiling can block a native step the passage takes. No route exercises such an obstruction. | One-level step | Owner decision (2026-12-07): adjacent floors within the step allowance connect automatically. [Master](MASTER-DEVELOPMENT-DIRECTIVE.md) §4 set a 0.25 m allowance; GLOSSARY "Automatic Step". [DESIGN-DECISIONS](DESIGN-DECISIONS.md#workshop-compatibility) says the passage has its own height-only auto-step, and that native neighbors link through 0.7 Elevation with no other step limit. |
| Painted v3 has one floor elevation, so the height routes do not run there. | All routes with a level change | [ARCHITECTURE](ARCHITECTURE.md): the painted preview uses one floor elevation; ADR 0015 |
| The passage joins ends at 45° and 135°. Native does not move diagonally; its floors link only through their four sides. | Level 45° bend, 45° bend at the step limit, 135° join | ARCHITECTURE legacy-turn paragraph: passage files admit exact endpoint joins at sharp turns |
| Painted square tiles do not connect to the square diagonally beside them, so forward reports "Passage blocked." | Level 45° bend, 135° join | Old code: `76022fc:editor/painter.js:384-391`, where a diagonal step needs a centered diamond or the old 724-unit diagonal tile |
| At a junction where two open ends meet one end, the passage blocks in either direction. Native follows the selected link and painted takes the direct exit or a turned one. | T-junction, straight past a side branch | [Master](MASTER-DEVELOPMENT-DIRECTIVE.md) line 138: do not choose a branch automatically at an ambiguous intersection. Old code: `76022fc:src/lib.rs` `candidate` returns `Ambiguous`, pinned by `tall_gaps_walls_and_ambiguous_joins_block_movement`; the passage editor labels the end "Ambiguous" (`editor/app.js:76`); ARCHITECTURE: ambiguous endpoint matches produce diagnostics |
| The 135° cell also borders the cell two steps back. Native and painted connect those two cells; the passage does not. No route step uses this link. | 135° join | ARCHITECTURE legacy-turn paragraph: the importer must diagnose conflicting geometry |

## Next integration boundary

When importing a workshop layout, resolve its cell or passage-end identities to native surface and anchor IDs first. Compare available links and blocked-route reasons against these traces before switching playtest to the shared native runtime. A guided module may opt into the Rust heading selector after the runtime has established eligible links and dealt with a wall ahead. Preserve explicit link selection when multiple links share a heading. Test ambiguous junctions, near-reversing passage joins, elevation allowances and physical clearance before expanding the importer. A passage auto-step within the step allowance maps to a native Automatic Step (#29); larger rises need an authored transition.
