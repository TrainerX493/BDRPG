# Ramps around one corner, before and after

![Geometry before, on the left, and after, on the right. Above one turn, below two](geometry.png)

Geometry in the built editor: `b07e1284` on the left, `3692ee50` on the right. Floors 0.30 apart, one turn (5 floors) above and two (9 floors) below. On the left the way between the first two floors of one turn says "no clearance". On the right every ramp can be climbed, up and down.

Tallest body that fits everywhere, in mm, at default sizes. The player is 1,800 tall.

| Rise a tile | All steps | Ramps before: 1 / 2 / 4 turns | Ramps now, 1 to 4 turns |
|---|---|---|---|
| 0.24 | 1,800 | 1,425 / 1,350 / 750 | 1,875 |
| 0.30 | 2,250 | 1,781 / 1,687 / 937 | 2,343 |
| 0.40 | 3,000 | 2,375 / 2,250 / 1,250 | 3,125 |

`tests/graded_spirals.rs` walks the player up and down 1 to 4 turns at six rises and both ways around, and checks the limit of 2,343 at 0.30.
