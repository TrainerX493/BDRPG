# Roadmap

## Session status · 2026-12-03

| Phase | Observed state | Exit work |
|---|---|---|
| P0 | Existing Cargo package rebuilt for native and Wasm. Packaged Wasm and workshop event handlers tested. Bevy/egui probe builds and links offline. Rustfmt and strict Clippy pass. | Exercise the probe window and pointer input in a graphical session. Run the independent Bend verdict. |
| P1 | Sparse cardinal model, canonical boundary records, commands, history, validated record round trips, deterministic directed navigation and two runnable fixtures. Native atomic file replacement passes failure and concurrent-write tests. | Connect the file writer to versioned project/map JSON and map identity allocation. Test invalid files, interrupted saves, and reload of both fixtures. |
| P2–P4 | Pre-existing workshop provides browser painting, map-file import/export, an axonometric mesh view and top-down playtest. Desktop GUI and first-person preview are pending. | Bind desktop tools and rendering to one compiled revision. Exercise the milestone workflow from project creation through reopening. |
| P5 | The passage workshop has an angled fixture. The cardinal kernel separates elevations and supports explicit directed stair links. | Define a clearance rule for walls crossing other elevations. Exercise the documented low-bridge case and verify angled, ramp and stacked bridge fixtures in map, 3D and first-person views. |

## Implementation sequence for the desktop milestone

1. **P0, environment.** Rebuild the existing Rust/Wasm workshop and run its passage tests. Probe a separate native Bevy/egui app and the Bend 2 checker. Keep both outside the dependency graph of the working Cargo package until each builds locally.
2. **P1, first slice.** In the existing Rust library, author two cardinal fixtures through atomic commands. Compile a shared boundary into plan/geometry inputs and directed links. Play the compiled revision, erase a floor, undo, and test that unrelated IDs and links survive. Exercise both fixtures headlessly.
3. **P1, persistence.** Add versioned serde/JSON project and map records, checked import, atomic file replacement, and round-trip fixtures. Use explicit import adapters for the passage v1 and painted v2/v3 formats. Preserve their heading origins and authored positions.
4. **P2–P4.** Connect the tested kernel to the native Maps/Outliner shell, strokes, undo, project files and 3D views. Walk the same fixture from a chosen start with smooth first-person presentation. The browser workshop remains the reference for brush feel and passage joins.
5. **P5.** Exercise angled joins, explicit stairs and a bridge over an independent passage through the same desktop workflow. Record geometry and traversal evidence together.

## Cross-phase acceptance sequence

1. From the project directory, inspect existing files and reuse any existing Rust workspace. Check `rustc --version` and `cargo --version`. If starting empty, create an edition-appropriate Cargo workspace and one headless core crate. Record toolchain and candidate dependency versions before introducing Bevy or egui.
2. Build a small original fixture with a cardinal room, wall and door, a straight passage angled at 45°, and a stair joining two elevations. Put an upper surface above part of the room. Add a start anchor and sign. Include an invalid fixture with a dangling anchor or an unconnected elevation change.
3. Implement typed records, validation and deterministic graph compilation. Run `cargo test --workspace` after adding the fixture tests. In parallel with core design, run the independent [Rust/Bend spike](FORMAL-VERIFICATION.md).
4. Wire a minimal editor canvas, floor and wall brushes, angle and elevation controls, inspector and draw-through map overlay. Add save/load and diagnostics tied to the relevant element.
5. Add playtest from the start anchor and interaction with the sign. Walk through the door, press forward through the angled join and ascend the stair. Raise one end of the join slightly and walk the generated steps in both directions. Attempt to walk through the wall and move directly between stacked surfaces. Verify [test cases](TEST-PLAN.md) and document the actual run command when an editor target exists.

## Subsequent slices

- Expand authoring ergonomics, map switching, the outliner and camera obstruction behavior.
- Add designated surface-constrained movement and further straight or explicit transition types.
- Evaluate conditional boundaries, traversal abilities, dynamic links and perception as separately approved prototypes.
- Consider specialized guided curved movement after the base editor works. Keep general curved construction and combat outside scope.
