# #162: first overhead obstruction reverses on a flat Walk

This [Rust game-kernel fixture] checks first obstruction identity in both
directions on one flat Walk, within [Master Directive §6][master].

## Authored fixture and expected first contact

Two ordinary four-way Tile Spaces, #11 at (0, 0) and #23 at (1, 0), are at
level zero. There are no walls, stairs, ramps or Portals. The 2,000 mm
cells give the flat route one straight segment from (1,000, 0, 1,000) to
(3,000, 0, 1,000) mm. A standing body is 500 mm wide and 1,800 mm tall.
The [existing layout model] can directly author the two small horizontal
rectangles via its typed layout edit. At eight subdivisions per cell,
one unit is 250 mm. This is kernel authoring, not a claim of a native
editor tool for creating these surfaces.

| Slab | Authored subgrid X | X in mm | Z in mm | Y in mm |
| --- | --- | --- | --- | --- |
| West, Surface #43 | 6–7 | 1,500–1,750 | 500–1,500 | 1,500 |
| East, Surface #7 | 9–10 | 2,250–2,500 | 500–1,500 | 1,500 |

Both slabs cross the path's Z band inside the body's height. At either
endpoint the body's nearest horizontal edge still clears the nearer slab
by 250 mm. Along the path the body's centre first reaches the overlap
interval 250 mm before the slab's near X edge: subtract from its minimum X
when moving east; add to its maximum X when moving west. These distances
are the infima of positive overlap, not overlap at mere contact:

| Direction | Distance to west slab | Distance to east slab | Expected first source |
| --- | ---: | ---: | --- |
| #11 → #23 | 250 mm (1/8) | 1,000 mm (1/2) | Surface #43 |
| #23 → #11 | 1,000 mm (1/2) | 250 mm (1/8) | Surface #7 |

## Verified kernel outcomes

Both runs observed the same two directed Walk links and straight routes
with and without the slabs. With the slabs, each stationary endpoint
independently admitted a Preview. The eastward move reported Surface #43,
the westward move reported Surface #7, and each refused move preserved
the player's origin. The no-slab positive control committed both walks
on one Preview. The distances in the table are calculated from the
authored dimensions. The test does not instrument or measure continuous
contact positions or compare the full sequence of collision candidates.

The exact test, `flat_walk_reports_the_first_overhead_slab_in_each_direction`,
passed in the author and fresh independent runs (**1 passed, 0 failed,
0 filtered** each, exit 0). The locked, offline test used base
`57676ee49b2cc1ff0f8b00b76ccd8c115caf9a66` and staged tree
`2ac40316dd63d7b113bc35a68a53c55b6e5c43d6`, with Rust and Cargo 1.100.1
on the author run. Test source SHA-256:
`6e861527a777f0202920e94ac18a6e5ac31741240e2e71b23dfc043fdc049ece`.
This documentation update leaves the tested bytes unchanged.

The separate disposable wrong-observation control used the real westbound
Surface #7 where the eastbound assertion expected Surface #43, after the
preceding real assertions passed. It exited 101 at the intended comparison.
This shows the assertion rejects the wrong source; no production lookup was
mutated. The no-slab and wrong-observation controls do not establish general
sweep correctness.

| Receipt | Log SHA-256 |
| --- | --- |
| Author | `c5c6f089b3ddff1442c4534734e7c6a582fc573fe992e85066ea92b6b5f578b4` |
| Independent | `3c240a0249437faeea9d52031d2741a5e7e0a08a76a80b7d553f61478e9b8df9` |
| Disposable wrong observation | `df30ed07447d9b046184447a988183fb00478e480cc387faa86f5504c4ed4d5f` |

The [existing traversal tests] already check a slab before a generated wall
and reversal on an elevation-changing step. This fixture covers one flat
segment, not ties, grades, fractional boundary cases, full-scan
correspondence, native editor behavior or a new Bend proof.

[Rust game-kernel fixture]: ../../tests/flat_two_slab_order.rs
[master]: ../MASTER-DEVELOPMENT-DIRECTIVE.md#6-navigation-and-movement
[existing layout model]: ../DATA-MODEL.md#cardinal-kernel-implementation
[existing traversal tests]: ../../tests/traversal.rs
