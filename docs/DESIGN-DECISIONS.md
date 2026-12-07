# Design decisions

## Governing sources

The [Master Development Directive](MASTER-DEVELOPMENT-DIRECTIVE.md) at master `f5d8d0d1` governs new work. It supersedes the Initial Directive’s exact-angle construction and the workshop’s eight-direction trial. The [independent review prompt](INDEPENDENT-REVIEWER-PROMPT.md) governs implementation acceptance. See the [audit register](AUDIT-FOLLOW-UP.md) for gaps against the running kernel. Settled decisions and their rationale and superseded alternatives are recorded as [architecture decision records](adr/); this register keeps the current evidence and status for each subject. Terms follow the root [glossary](../GLOSSARY.md).

| Subject | Decision for native development |
|---|---|
| Construction and movement | Use a cardinal construction grid and directed navigation graph. Generate cardinal links under the map's connection rules. Keep explicit links for vertical and noncardinal transitions. Support designated surface-constrained regions as a later extension. |
| Coordinates | Right-handed, Y up, north −Z and east +X. Use meters in physical space and signed integers for logical positions and elevation. |
| Directional segments | Store permitted integer displacement vectors and length multiples on a configurable alignment subgrid (default ¼ cell = 0.5 m). The candidate octant is (4,0), (5,1), (5,2), (3,2), (4,4). Reflect and rotate to yield 32 nominal directions. Validate the palette before finalizing it. Show actual slope separately from a compass label. The existing Heading helper can serve nominal orientations. |
| Alignment | Snap exact endpoints, report residual offsets, suggest valid alignment pieces or connecting routes, and optionally require full-cell alignment. Specify shorter pieces and manual lengths explicitly before enabling them. Preserve authored corridors. |
| Dimensions | Configurable defaults are a 2 m square cell and ordinary corridor width, 3 m wall centered on its canonical boundary, 0.20 m thickness, 0.25 m elevation increment and automatic step allowance, and 1.65 m eye height. `metrics::Dimensions` implements these defaults in integer millimeters (0.20 m walls) and bounds every length to 100 m. |
| Independent surfaces and anchors | Cardinal cells remain a supported authoring primitive. Version richer subgrid positions, independently owned surfaces and anchors. Preserve identities when migrating old maps. |
| Traversal | Validate the existence and direction of a link, the physical route including support and swept clearance, and runtime permission separately. A native stair record is an abstract directed elevation change until `SetStairRun` derives a straight physical flight; support under multi-cell flights is not yet checked (A03). |
| Structure and presentation | Use canonical shared boundaries, straight or fixed-angle structures, and a cardinal cartographic grid. Reserve specialized curved traversal for dedicated modules. Retain Map List / Outliner, independent camera, obstruction fading and sphere casting, displayable text and combat-free scope. |
| Technology | Keep the Rust kernel independent of Bevy and egui. The isolated Bevy 0.20.0 / bevy_egui 0.43.1 probe builds. Window and pointer acceptance still require a graphical session. |
| Formal verification | Use the dependently typed Bend 2. Bend 2.0.40 and its kernel check all five deletion laws on a standalone reference model. Rust differential testing, subprocess execution and native integration still require feasibility evidence. |
| Review | A separate reviewer inspects each coherent change and its corrections under [AGENTS.md](../AGENTS.md). |

## Workshop compatibility

Preserve existing v1 passage orientations, v2/v3 painted maps, the G toggle between two four-direction brushes, and current playtest semantics. The passage experiment implements its own height-only auto-step. For native designs the 0.25 m allowance is one input to physical validation. Future physical stairs need explicit route, support and clearance checks. See the [data model](DATA-MODEL.md) and [verification evidence](FORMAL-VERIFICATION.md).
