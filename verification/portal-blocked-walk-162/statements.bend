import Base
import ../portal-walk-162/model/domain.bend as D
import ../portal-walk-162/model/prior_r3/port.bend as P
import ../portal-walk-162/model/witnesses.bend as W
import ../wall-grazing-162/model/approved_contact/contact.bend as C
import ./fixture.bend as F
import ./subject.bend as S

# Expectations use only literal values and typed word construction. They
# do not call the subject's compilation, geometry, lookup, or settlement.
def expected_portal() -> D.Step:
  D.Landed{D.Link{D.Transition{D.TransitionId{W.bits64_small(19n)}},
    P.TileId{W.bits64_small(23n)}, P.TileId{W.bits64_small(7n)}, D.ViaPortal{}},
    D.At{P.TileId{W.bits64_small(7n)}}}

def expected_walk() -> D.Selected:
  D.Link{D.Neighbor{P.TileId{W.bits64_small(7n)}, P.TileId{W.bits64_small(61n)}},
    P.TileId{W.bits64_small(7n)}, P.TileId{W.bits64_small(61n)}, D.Walk{}}

def expected_query() -> C.Query:
  C.Route{C.Point{220n, 20n, 20n}, [C.X{260n}]}

# Independent literal authored slab boxes, then the explicit selected
# wall geometry in the very order that the hit rank must use.
def expected_solids(wall: C.Solid) -> List<&2, C.Solid>:
  [C.Solid{46n, C.Point{0n, 0n, 120n}, 39n, 0n, 39n},
    C.Solid{14n, C.Point{200n, 20n, 0n}, 39n, 0n, 39n},
    C.Solid{122n, C.Point{240n, 20n, 0n}, 39n, 0n, 39n}, wall]

# Thick wall inner x=272, body radius 16: first contact at foot x=256,
# 36 units from x=220. Rank 3 (three noncolliding floor tops ahead of Wall),
# tag 87=2*43+1. Retain the same Portal-selected Tile 7.
law thick_wall_blocks:
  {S.run(F.thick(), F.ask_portal(), F.ask_walk()) ==
    S.Trace{expected_portal(), C.Point{20n, 0n, 140n}, C.Point{220n, 20n, 20n},
      C.Clear{}, C.Clear{}, C.Body{15n, 35n},
      expected_solids(C.Solid{87n, C.Point{272n, 20n, 0n}, 15n, 60n, 39n}),
      S.WalkBlocked{expected_walk(), expected_query(),
        C.Blocked{0n, 36n, 3n, 87n},
        S.AuthoredWall{S.BoundaryId{W.bits64_small(43n)}, P.TileId{W.bits64_small(61n)},
          S.EastEdge{7n, 0n, 4n}},
        D.At{P.TileId{W.bits64_small(7n)}}}} : S.Observation}

# Thin wall inner x=276 equals final foot x=260 plus radius 16.
# The body's open boundary merely touches; request reaches actual Tile 61.
law thin_wall_grazes:
  {S.run(F.thin(), F.ask_portal(), F.ask_walk()) ==
    S.Trace{expected_portal(), C.Point{20n, 0n, 140n}, C.Point{220n, 20n, 20n},
      C.Clear{}, C.Clear{}, C.Body{15n, 35n},
      expected_solids(C.Solid{87n, C.Point{276n, 20n, 0n}, 7n, 60n, 39n}),
      S.WalkClear{
        D.Landed{expected_walk(), D.At{P.TileId{W.bits64_small(61n)}}},
        expected_query(), C.Clear{}, C.Clear{}}} : S.Observation}
