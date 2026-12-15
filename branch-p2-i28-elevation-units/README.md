# Native elevation display

[Compare the original native captures](report.html) · [Replay data and file receipts](replay.json) · [Replay commands and exact trace reconstruction](commands.md) · [File checksums](checksums.json)

Before: `b80ad6d1ebe1f6b412776f7f234a4d7dbf2b180e`. After: `1fc4fc0c81da3c5b5c359b495a9655043a1a9e1b`. Both were clean stock release builds. The report embeds the six matched PNG pairs.
The originals are unannotated full window PNGs with unchanged dimensions. The slider and optional red diff
are derived HTML views, not source images. There are no remote fonts or assets.

| Look at | Readout |
| --- | --- |
| Culvert Crossing toolbar | **12 → 1.2** for the deck, still **3 m** above #35. [Below #35](witness/culvert-under-35.png) and [above #135](witness/culvert-over-135.png) are settled views. |
| Lantern Abbey toolbar | **4 → 0.4** for the same **1 m** rise. [From #219](witness/abbey-before-rise-219.png) and [on #173](witness/abbey-on-landing-173.png) show the same stair route. |
| Two short grades | The floor at the wall reaches 0, 125 and 250 mm. This is **0 / 0.05 / 0.10**, one guide interval, not ten. The nearer lip is not a ruler. Both the horizontal treads and the continuous two-color plane remain. |
| Two calibration rulers | Use the clear wall wing to count **ten intervals** between the zero and one accents (**eleven strokes** including both). The negative −0.1 stroke sits below zero. A tenth is **250 mm** default, **300 mm** custom. Total rise for the ruler is **2.5 m** or **3 m**. These are separate synthetic calibration scenes, not changes to either map. |

Guide-row positions, wall contacts, selected crop bounds and the matching original SHA-256s are in
`replay.json`. The bounds are references into full images, not exported phone crops. Each named fixture
preserves its independently checked movement samples, link verdicts, positions and camera poses. The
lowered-deck control leaves the actor at #34 before permission, with raw obstruction level 7. Each
raw trace is stored once, as UTF-8 line strings in JSON, because both releases produced the same bytes.
Join the strings without changing their LF endings to reproduce the original bytes and raw SHA-256; the
[trace check](commands.md#reconstruct-and-compare-the-original-traces) verifies all nine. All captured frame/sidecar
hashes are included; only representative frames are in this folder.

## Replay

Use each exact commit from its own clean detached source checkout. With the repository's pinned toolchain
and dependencies already cached, build its stock release with
`cargo build --manifest-path desktop/Cargo.toml --release --locked --offline`. Build one release at a time
under the project's memory budget. Use a fresh directory per release, copy `inputs/` and `tours/` as-is into
each, and set `EDITOR` to that release binary. Then run the capture block in `commands.md` from each fresh replay
directory; their relative paths keep the window labels the same. Windows run under an isolated
1920×1080 headless native compositor, with fresh defaults and input frozen. Sidecars record exact
window size, UI scale, theme, map zoom, GPU/driver, overlays and pose. `--view` frames the Map View only;
the 3D camera follows the synthetic Start or recorded route. Same runtime/driver is needed for pixel
hash comparison. The raw traces must agree across the pins and match the original trace bytes reconstructed from the supplied JSON.

The raw CLI elevation and old sidecar `elevation` are unchanged. The after sidecars add `display_elevation`.
The stable fixture hashes show that a capture made no edit. The route traces record deterministic playback,
not idle load, input handling or live timing. Stock captures freeze input, do not select a Tile Inspector
object, and do not show collision or clearance overlays. This evidence supports, but does not replace,
independent review.
