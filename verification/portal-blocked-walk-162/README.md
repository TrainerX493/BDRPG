# Portal then wall-blocked ordinary Walk (#162)

Unsigned fixed pure-model regression evidence. The author and a fresh
independent replay checked both exact R5 roots with Bend 2.0.41 and direct
BendTT (Lean 4.34.0), independently emitted byte-identical books, and
rejected the same separate false retained-state expectation. A distinct,
independently executed pure-model behavior control also rejected its
incorrect blocked-state commit against the unchanged literal
expectation. These are not new locked laws or Rust/editor results.

The checked import base was
[f705c39](https://github.com/TrainerX493/BDRPG/commit/f705c39b05bdc633cc0ed8fa23905d06a0729457).
Delivery is based on
[cd11db6](https://github.com/TrainerX493/BDRPG/commit/cd11db6daa47371da385100a4f990fc962764474);
the sole intervening commit adds independent ceiling-contact evidence.
All ten existing imported source blobs were individually read at the
delivery base and matched the checked base. They are referenced at their
authoritative paths, not vendored here; see [BASE-BLOBS.tsv](BASE-BLOBS.tsv).
The approved contact definition in the existing wall-grazing package
is byte-identical to the archived #95 definition (SHA-256
`257d4186e5e0aefa11db6615072d8c213da07754e2acd36d95ed8235930d62d5`).
No signed source or CI workflow changes.

## Authored quantities and exact independent expectations

Take #251's ordinary flat A/B/C layout and translate X and Z by +2 cells
(+4000 mm on each horizontal axis). Choose an exact 50 mm unit for every
coordinate and length, since 2000 mm cell, 250 mm whole-level pitch, 800 mm
body radius, 1800 mm body height, 3000 mm wall height, and both wall halves
are divisible by 50. The model stores cell half 20, pitch 5, radius 16 and
height 36; the body encoding is Body{15,35}. This uses nonnegative natural-number
coordinates and an orthogonal flat leg, satisfying the approved contact
model's input boundary for both fixed snapshots. This is not a conversion
of a saved Rust map. The authored cells are:

| Tile ID | Original X,Z,whole level | Translated X,Z,whole level | Scaled foot centre |
| --- | --- | --- | --- |
| 23 | -2,1,0 | 0,3,0 | 20,0,140 |
| 7 | 3,-2,4 | 5,0,4 | 220,20,20 |
| 61 | 4,-2,4 | 6,0,4 | 260,20,20 |

A single directed typed Portal 19 A→B is authored. The B/C shared logical
edge is (6,0)→(6,1), level 4 (scaled x=240). The sole authored Wall, with
Boundary ID 43, belongs to C's EAST edge (7,0)→(7,1), level 4, not the
shared walking edge. The wall centre plane is scaled x=280. The derived
projection therefore retains the ordinary Neighbor(7,61) and exposes
that actual compiled selection. No generated exterior walls are supplied. The two cases differ only in the wall's half-thickness:

| | Thick wall (#251 shape) | Thin wall (exact endpoint graze) |
| --- | --- | --- |
| Thickness | 16 = 800 mm | 8 = 400 mm |
| Solid X span | [272,288] | [276,284] |
| Solid Y span | [20,80] | [20,80] |
| Solid Z span | [0,40] | [0,40] |
| Final body's open X interval | (244,276) | (244,276) |
| Exact first-contact result | Blocked{0,36,3,87} | Clear |

For both variants the expected first selected row is Portal19(23,7)
and returned Tile 7. A and B stand clear: horizontal body extent around B's
centre reaches only x236, and coplanar flat tops lie at the feet, outside
the *open* body. B→C route is precisely one eastward leg of length 40
(2000 mm), foot x220→260 with y20/z20 constant. The body fits the square
top (16≤20). Along the two-floor strip [200,280]×[0,40] at y20, the
full closed body footprint remains within [204,276]×[4,36].
This elementary authored support argument applies only to the scoped
flat, colevel and east-neighbor layout; it is not general support proof.

For the thick wall, x of first contact is its near face 272 minus radius
16 = 256. The entry infimum is 256−220=36 units (=1800 mm); contact is
positive after that distance, and at C the body overlaps by 4 units
(200 mm). Y and Z overlap strictly. For the thin wall near face 276,
only endpoint edge touch occurs. No inward movement follows, so there
is no hit and C stands clear. Both outcomes therefore have a live Walk
row rather than a missing or WrongOrigin request.

The contact list is built from all three authored flat top rectangles
(allowed zero thickness on Y), then the authored Wall. Each flat plate
spans 40 units along X and Z. The first three tags are even, 46, 14, 122
(2*Tile ID); the wall is tag 87 (2*43+1) at rank 3. For the thick case,
the exact full hit is leg 0, entry 36, rank 3, tag 87, and the observed
provenance must be the distinct BoundaryId Word64 43, owner Tile Word64
61, logical EAST edge at x7/z0/level4. Both roots compare the actual
body and ordered solids against independently literal expected raw
values. They also compare the whole returned typed trace and actual
query, not a projection of the expected-answer routine.

## Composition boundary

`fixture.bend` declares the same authored shape twice, differing only
in half-thickness. `subject.bend` resolves the wall's authored owner via
full Tile IDs and derives its shared-edge tag from that edge; it derives
both PW1 and metric geometry from those same authored cell records and
dimensional inputs. It checks the existing word-based PW1 admission and
the bounded eastward same-level shape, plus positive/fitting dimensions.
No physical clearance flag, preselected row, or preset landed state is a
premise. The PW1 witness module is imported for word encodings; its
all-true Given helper is neither called nor used as a premise.

Unchanged PW1 `compile` creates the catalog, and unchanged `follow` (real
`select`/lookup plus `settle`) produces the first Portal step. The subject
gets its actual current via `D.state_after(actual)`; both initial and
committed landing centres are resolved from that actual state and authored
cells, and are checked by approved `C.first` with Stand queries. Portal is
instantaneous here; no Portal sweep or additional runtime permission is
claimed. The second `follow` uses the same compiled catalog and exactly
this actual returned state. Its logical Landed is provisional. Resolved
current and proposed-arrival centres generate a nonempty X-only route.
The actual approved `C.first` chooses Clear or Blocked, with no forced
Boolean. Clear checks the actual destination standing before finalising
the unchanged typed settlement. Blocked maps rank AND tag back through
the original ordered tagged records and retains the actual input state,
rather than committing the provisional destination or reconstructing a
fresh landing state. Only the committed/retained one-field `D.State` is
claimed; no Rust actor beyond that abstraction.

The projection intentionally uses the small supplied natural IDs and
translated nonnegative grid coordinates. It is not a validator for arbitrary
fixed-width encodings, malformed arbitrary records, arbitrary maps,
boundary variants, or signed elevation/word extremes. It supports this
one flat shape and one far-east wall with two widths, not a general wall
projection, arbitrary-direction Walk, generalized clearance/standing,
support, Portal permissions, persistence, editor behavior or Rust
correspondence. The two statements are finite unsigned regression roots,
not new locked owner-approved laws, nor proof of any universal law.
#251 is one separate compiled Rust fixture; PW1's signed handoff presumes
physical clearance; #307's two-live Portal check has no subsequent Walk.
W500/W600 have no Portal and use a different Nat-only scene/actor and
a side-wall rather than a far-end wall geometry.

## Exact mathematical checks and separate controls

[DECLARATION-SOURCES.sha256](DECLARATION-SOURCES.sha256) pins the 13
project declaration/import files; [PROOF-SOURCES.sha256](PROOF-SOURCES.sha256)
extends the exact closure with `proof.bend` (14 files). The entry supplies
two closed reflexivity bodies for the unchanged full observations
`thick_wall_blocks` and `thin_wall_grazes`. The author and fresh independent
replay verified identical inputs, stock frontend formation, normal
mathematical verdict, separate stock emission and direct kernel verdict.
Both emitted the same 246,175-byte book, 310 unique definitions, SHA-256
`0fcdc94a492c5dcf10696713f4e0a22bbff7d5cacaad401f8f5990b2c537e859`.
The actual emitted roots were
`statements_3a_thick__wall__blocks` and
`statements_3a_thin__wall__grazes`; full root and raw receipt digests
are recorded in [REPLAY-RECEIPTS.json](REPLAY-RECEIPTS.json).
The R2–R4 attempts stopped at ordinary frontend formation/type inference
errors, before a normal verdict or a negative control. They were neither
proof passes nor theorem refutations. R5 repaired only grammar, binder
position and explicit local constructor types over the same fixed
fixture, subject behavior, statements and proof bodies.

**Wrong expected observation.** Both replays checked the separate
`wrong_retained_destination` expectation control after stock acceptance.
It kept the exact subject and fixture but replaced the correct thick
observation's terminal retained Tile ID 7 with 61 in an isolated named
root. The full rendered equality diagnostic matched actual left-hand
Tile 7 and wrong right-hand Tile 61, all preceding Trace and WalkBlocked
fields identical. In particular it preserved the same Portal landing,
typed Walk selection, body, four ordered solids, exact query, hit
0/36/3/87 and typed Wall43, owner61, edge (7,0,4). The raw diagnostic was
byte-identical on the two runs (independent full structured readback).
This is an incorrect-observation frontend rejection, not a mutation of
the model or a direct invalid-proof-body test.

**Wrong model behavior.** A third, separate bounded frontend check
independently exercised a one-line model mutation, with the correct
stock fixtures, both correct declarations and proof bodies unchanged.
Only the blocked case of `after_sweep` passes its provisional `next`
state rather than the actual `retained` state to `named_block`.
The frontend rejected `thick_wall_blocks` at its intended equality.
In the full diagnostic the actual left-hand observation retained
61 instead of the correct right-hand 7; all preceding geometry,
query, hit and typed Wall provenance were identical, with the two full
terms exactly swapped from the wrong-expectation control. This is a
pure-model behavior mutation and a distinct rejection. Only that named
thick root rejection was checked; no separate thin-root run, negative
emission, or direct control checker acceptance is claimed. The
disposable control sources and raw output are not shipped; their exact
source/patch/diagnostic/receipt seals and mutation descriptions are in
the receipt record.

For an opt-in replay, use the
[pinned Bend 2.0.41 and Lean 4.34.0 toolchain](../toolchains/bend-2.0.41/README.md),
including its separate Base/toolchain pins. From the repository root
verify `PROOF-SOURCES.sha256` against the repository-relative paths.
Stage exactly the 14 paths preserving relative locations and invoke
`proof.bend` from the package directory, separately for frontend,
verdict, emission and direct kernel as in the toolchain guide. No
source-gate or replay step is added to normal Verify/CI.
See [review and receipts](../../docs/reviews/I162-PORTAL-BLOCKED-WALK-PROOF.md).
#162 remains open.
