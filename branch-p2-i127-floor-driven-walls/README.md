# Example perimeters in the editor

These unchanged screenshots compare the shipped synthetic demos in the native Map View: clean stock `625431f6d3c2cf9fe12d75c84bcf3dd4839348b6` and clean #127 candidate `294b835c35834e318f717c5682bdb6b0e8e22a5f`. Each pair uses its own matched ground-floor view (Map 1, elevation 0), 1366 × 768 at UI scale 1.0, and the dark theme. They are not a capture of the later integration checkpoint.

| Map | Before | After | Authored boundaries in the Inspector |
| --- | --- | --- | --- |
| Culvert Crossing | [Automatic walls on](culvert-before.png) | [Painted perimeter, automatic walls off](culvert-after.png) | 2 → 48 |
| Lantern Abbey | [Automatic walls on](abbey-before.png) | [Painted perimeter, automatic walls off](abbey-after.png) | 12 → 196 |

The captured ground-floor outlines stay in place. The counts are for the whole map, not just that visible floor. Culvert's two captures passed the binary and fixture checks. Abbey's capture log has a malformed checksum entry; separate readback matched the original images, capture metadata, binaries and demo files. Use Abbey for the appearance comparison only.

These are stills of the ground floor. They do not show the upper layers, wall authoring by mouse, Preview movement, routing, or collision.
