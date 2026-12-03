# Design decisions

| Decision | Status | Implication |
|---|---|---|
| Option B, grid-assisted navigation graph | Accepted | Restrict dungeon movement to valid links, with designated surface-constrained movement as a separate mode |
| Four-way paint brush | Accepted | Start with four cardinal directions. G switches to the four diagonals and back. |
| Eight-direction prototype, discrete elevation | Accepted | Author in 45° increments for this trial. Preserve saved geometry from the earlier 22.5° prototype. |
| “32-point” direction | Open | A conventional 32-point compass uses 11.25° steps, while 22.5° and examples such as NNE indicate 16 headings. Confirm whether the editor eventually exposes all 32. |
| Modulo-32 encoding with even values for default snapping | Proposed | Prototype may use this representation without committing to a persisted full compass |
| Automatic passage joins | Accepted | Meeting open ends connect at equal elevation. A small height difference creates traversable steps. |
| Maximum automatic step height | Open | Choose the largest elevation difference that qualifies for automatic steps. |
| Forward follows the passage | Accepted | Forward follows an open angled continuation. A wall preserves position and facing. Side exits at square corners require a deliberate turn. |
| Authored anchors for special links | Proposed | Use explicit endpoints for larger stairs and portals |
| Straight and angled construction only | Accepted | No general curved construction. Specialized spiral paths are deferred. |
| Cardinal map background with angled architecture | Accepted | Generate the architecture overlay from the same spatial records |
| Fading and sphere casting, displayable text, separate Map List and Outliner | Accepted | Implement in stages under the editor and camera requirements |
| No combat | Accepted | Use routes, environmental interaction and exploration for prototypes |
| Rust with Bevy and egui | Proposed | Confirm versions and costs through a local prototype |
| Bend interoperability and verification approach | Open | Run the feasibility gate before integration and keep Rust-only development available |
| Dynamic spatial mechanics and procedural maps | Deferred research | Capture candidate behavior without expanding first-prototype scope |

The source assistant recapped earlier recommendations as retained where the user did not revise them. Treat newly inferred details and recommendations whose wording is unavailable as proposals.

## Implementation and feasibility findings · 2026-12-02

- The accepted 45° trial and the two G brush sets govern current authoring. The 22.5° examples and reference diagrams describe an earlier or future configuration. A 32-index helper supports conversion without committing new editor files to a final snap.
- Continue the existing single core package. Keep the desktop probe and verifier outside its dependency graph during P0. The isolated probe pins Bevy 0.20.0 and bevy_egui 0.43.1 and uses the plugin's egui re-export. The plugin declares an egui 0.36 dependency. Bevy math 0.20.0 uses glam ^0.33.2. Local dependency resolution stopped at registry DNS. Window and pointer integration are unverified. [bevy_egui dependencies and example](https://docs.rs/crate/bevy_egui/0.43.1) · [bevy_math dependencies](https://docs.rs/crate/bevy_math/0.20.0)
- The next project-file slice targets serde 1 and serde_json 1.0.154. Asset interchange remains deferred, with glTF 1.4.1 as a candidate. Freeze transitive versions in Cargo.lock when dependency resolution is available. The root lock currently covers the offline headless package. [serde_json](https://docs.rs/crate/serde_json/1.0.154) · [gltf](https://docs.rs/crate/gltf/1.4.1)
- The cardinal slice treats doors as passable openings and explicit shortcuts as directed links. Auto-step matching remains specific to compatible passage ends. The one-index step limit stays provisional. See the [data model](DATA-MODEL.md).
- Bend 2 reached the availability gate. No checker was found and no verdict was produced. Each integration alternative stays open pending a repeatable checker and parity run. [Feasibility record](FORMAL-VERIFICATION.md)
