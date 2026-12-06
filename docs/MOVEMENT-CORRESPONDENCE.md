# Movement correspondence

The native preview follows an explicitly selected directed link between node IDs. The passage workshop follows joined segment ends. The painted workshop resolves forward or back from a heading and tests wall intersections on its single-level sheet. A paint heading indexes 16 directions counterclockwise from east. The native heading type indexes 32 directions clockwise from north.

The reusable Rust `movement::continuation` function prefers a direct exit or selects a single exit within the permitted angular deviation, including across the index wrap. The painted workshop uses its Wasm adapter when forward or back lacks a direct floor. It first checks the wall ahead and supplies only geometrically available headings. The workshop permits up to four native ticks of deviation. Its automatic bend keeps the old facing and ambiguity conventions. The native preview continues to accept explicit link IDs, including links sharing a nominal heading.

## Shared regression traces

The [movement fixtures](../verification/movement-routes.json) label cells by their zero-based list index and store logical X, Z and elevation. Each move supplies a native target (`aim`) and a relative workshop input (`input`, +1 or −1). `arrive` identifies the expected node after the step. A native override or a painted blocked notice records an intentional difference.

| Trace | Native | Passage Wasm | Painted handlers |
|---|---|---|---|
| Three level cells | 0→1→2→1 | Same | Same |
| Wall between 1 and 2 | 0→1, blocked, back to 0 | Same | Same |
| North turn at cell 1 | Selected link reaches 2 | Joined segment turns toward 2 | Forward stops at 1. Turn left, then forward reaches 2. |
| Rise of one level at cell 2 | The neighbor link is absent. Back from 1 reaches 0. | Steps to 2 automatically. Back reaches 1. | Painted v3 cannot represent this height change. |

Each passage adapter fixture uses one unit-length piece per cell and joins successive pieces at endpoints. This tests the sequence of visited labels. The dialects have different footprints, scale and turn geometry. The painted tests use the packaged file-selection, play, movement and turn handlers with an in-memory DOM. The Wasm tests instantiate the exact module from the offline HTML.

```sh
cargo test --locked --offline --test movement_routes
python3 editor/build.py
node --test tests/workshop.mjs tests/workshop-ui.mjs
```

The legacy passage model lives in `src/passage.rs`. The stateful Wasm adapter and its original exported symbols live in `src/workshop_abi.rs`. The Rust crate root re-exports the original six public functions. Existing passage files, Wasm callers and painted v2/v3 files retain their entry points.

## Next integration boundary

When importing a workshop layout, resolve its cell or passage-end identities to native surface and anchor IDs first. Compare available links and blocked-route reasons against these traces before switching playtest to the shared native runtime. A guided module may opt into the Rust heading selector after the runtime has established eligible links and dealt with a wall ahead. Preserve explicit link selection when multiple links share a heading. Test ambiguous junctions, near-reversing passage joins, elevation allowances and physical clearance before expanding the importer. A passage auto-step needs an authored supported native transition for physical playtest.
