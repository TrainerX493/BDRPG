# Roadmap

## Milestones under the approved Master Directive

| Phase | Current state and next acceptance check |
|---|---|
| P0 · feasibility | Rust/Wasm builds and the Bevy/egui probe links. The native window opened on 2026-12-05; pointer input is unverified (#4). Bend 2.0.40 and its kernel check all five deletion laws on the reference model (2026-12-06). Rust and the model agree on all 54 shared deletion cases through a Bend subprocess (#3). Next: deep deletion laws over every graph (#26). |
| P1 · spatial kernel and persistence | Two cardinal fixtures, transactional editing, canonical boundaries, compiled revisions, checked records and native atomic replacement exist. Project v1 with cardinal map v2 persists dimensions, layout, stair runs and per-namespace allocation; structural IDs are not reused through deletion, undo branches or reload (A06). Physical traversal verdicts (A02) and straight stair flights (A03, partial) exist. The toolchain is pinned and `tools/verify.sh` runs the suite. Open P1 work (audit register): whether derived stair flights stay (#25), compile scaling within 50 ms for a filled 128² map (A13, #9), diagnostics and save recovery (A15), regression gaps (A16), CI (#18) and Rust/Bend deletion parity (#3). The first Bend verdict checked all five deletion laws. Next acceptance check: A16's named tests and the #9 compile budget. |
| P2 · editor shell | Connect Maps/Outliner, map documents, painting and undo to the native kernel. Preserve the workshop as a compatibility reference. |
| P3 · geometry and first person | Geometry inputs and topological walks exist. Gate physical movement on A02/A03 route, support and clearance checks plus separate runtime permissions. Verify preview isolation in a graphical session. |
| P4 · directional construction | Validate the candidate subgrid palette, exact endpoints, loop alignment and migrations. Add ramps, independent surfaces and stacked bridge fixtures. |
| P5–P9 · later milestones | P5 assets/modules, P6 events/forces, P7 cameras, P8 libraries/recovery/export and P9 advanced modules/packaging. |

Later legacy import adapters must preserve the original passage v1 and painted v2/v3 heading and position conventions. Continue to open those files in the workshop. See the [audit register](AUDIT-FOLLOW-UP.md) for acceptance criteria and [Master §18](MASTER-DEVELOPMENT-DIRECTIVE.md#18-implementation-roadmap) for milestone scope.
