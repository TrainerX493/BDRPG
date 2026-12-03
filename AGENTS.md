# Working on BDRPG

- Read the [specification](docs/SPECIFICATION.md) and [decision register](docs/DESIGN-DECISIONS.md) before changing behavior. Only entries marked accepted set requirements.
- Preserve restricted graph traversal, the current eight-direction trial and its two four-way brush orientations and discrete elevations. Keep the meaning of “32-point” open. Scope construction to straight and angled pieces and keep the project combat-free.
- For geometry, navigation, or persistence, read the [data model](docs/DATA-MODEL.md) and [architecture](docs/ARCHITECTURE.md). Check the same authored change in navigation, map and playtest.
- For authoring and camera work, read the [UI plan](docs/UI.md). Build an original interface using the documented workflow.
- Start with the [roadmap](docs/ROADMAP.md) and finish each slice against the [test plan](docs/TEST-PLAN.md). For Bend, apply the [feasibility gate](docs/FORMAL-VERIFICATION.md) before adding any dependency to the editor.
- Record behavior changes in the applicable document. Report observed tests and proofs with their scope and evidence. Keep deferred mechanics in [research](docs/RESEARCH.md) until approved.
