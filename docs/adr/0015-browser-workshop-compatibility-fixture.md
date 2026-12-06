# The Browser Workshop is preserved as a compatibility fixture

The single-file **Browser Workshop** is kept working unchanged, with its own readers and Wasm entry points: legacy passage v1 files, painted v2/v3 files, the G toggle between two four-direction brushes, and its playtest rules. It is not extended toward the native model. Its historical headings, positions and movement conventions are regression evidence for future importers, so changing them would destroy the fixture.

## Considered Options

- **Retire the Browser Workshop.** Rejected while existing files and the movement-correspondence traces depend on it.
- **Migrate the Browser Workshop onto native rules.** Rejected because its conventions differ deliberately (see [0002](0002-integer-subgrid-alignment.md)). A future import adapter will translate its files instead.
