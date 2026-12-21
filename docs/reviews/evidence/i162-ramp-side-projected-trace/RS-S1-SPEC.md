# RS-S1: fixed projected ramp side landing

This is a closed statement about one authored scene and one directed
Neighbor request in the pure Bend model.

The scene has 2,000 mm cells, a 250 mm elevation unit, a modeled body
width of 500 mm, and these four authored rows in order:

| Tile Space ID | Grid x, z | Authored level | Smooth |
| --- | --- | --- | --- |
| 11 | 0, 0 | 0 | yes |
| 27 | 1, 0 | 6 | yes |
| 43 | 2, 0 | 10 | no |
| 61 | 1, 1 | 6 | no |

The 250 mm authored step field is part of the fixed scene input. The
model's run does not read that field; this statement establishes no
step-height or clearance behavior.

On that unchanged scene, use the actual Neighbor request from full
64-bit Tile Space ID 27 to full 64-bit Tile Space ID 61. Project the
result of the actual run. The projected result equals Forward with
exactly these records, in order:

1. Span with the left endpoint closed and the right endpoint open.
2. Transfer.
3. Span with the left endpoint open and the right endpoint closed.
4. Arrival at the independently encoded full 64-bit Tile Space ID 61.

The list ends immediately after Arrival. The projection preserves the
result case, each event's kind and position in the list, both flags on
each span, and the actual full arrival ID. It does not take a successful
run or an admitted request as a premise.

The statement asserts no numeric output coordinates. The projection
drops the event points, including transfer anchors and the arrival point.
The statement does not establish support or standing, clearance, solids
or body-height collision, other requests or routes, general ramp behavior,
or correspondence to Rust, Preview or the desktop editor.
