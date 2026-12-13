import Base
import ./connections.bend as C
import ./plan_spec.bend as S
import ./plan_arithmetic.bend as A
import ./plan_coordinates.bend as D
import ./plan_edges.bend as E
import ./plan_marks.bend as M
import ./plan_passage.bend as P
import ./plan_adjacency.bend as G
import ./plan_alignment.bend as H

def marks(+m: C.Plan) -> List<&2, S.Mark>:
  M.raw(C.Plan.floors(m), C.Plan.boundaries(m), 1n)

def read(ms: List<&2, S.Mark>, pair: H.Faces) -> Maybe<&2, C.Crossing>:
  H.Faces{a, b} = pair
  P.at(ms, a, b)

def test(side: Maybe<&2, C.Side>, ok: Bool, result: Maybe<&2, C.Crossing>) -> Maybe<&2, C.Crossing>:
  Bool.pick(Maybe<&2, C.Crossing>, Bool.and(G.found(side), ok), result, None{})

def height(f: C.Floor, s: C.Side) -> {C.Floor.level(f) == E.level(E.encoded(C.edge(f, s))) : C.Int}:
  match f s:
    case C.Floor{_, _, _, _} C.North{}:
      {==}
    case C.Floor{_, _, _, _} C.South{}:
      {==}
    case C.Floor{_, _, _, _} C.East{}:
      {==}
    case C.Floor{_, _, _, _} C.West{}:
      {==}

def eligible(side: Maybe<&2, C.Side>, ok: Bool, +m: C.Plan, +a: C.Floor, +b: C.Floor) ->
    {C.crossing.side(m, a, b, side, ok) == test(side, ok, read(marks(m), H.target(side, a, b))) : Maybe<&2, C.Crossing>}:
  match side ok:
    case None{} _:
      {==}
    case Some{_} False{}:
      {==}
    case Some{+s} True{}:
      -lhs = C.crossing.side(m, a, b, Some{s}, True{})
      +ea = C.edge(a, s)
      +eb = C.edge(b, C.opposite(s))
      -fa = C.face_on.numbered(m, C.Plan.boundaries(m), ea, 1n)
      -lower = C.Int.is_le(C.Floor.level(a), C.Floor.level(b))
      -ma = M.lookup(marks(m), E.encoded(ea))
      -mb = M.lookup(marks(m), E.encoded(eb))
      %height(a, s) : {lhs == C.crossing.faces(ma, mb, C.Int.is_le(_, E.level(E.encoded(eb)))) : Maybe<&2, C.Crossing>}
      %height(b, C.opposite(s)) : {lhs == C.crossing.faces(ma, mb, C.Int.is_le(C.Floor.level(a), _)) : Maybe<&2, C.Crossing>}
      %M.numbered(m, C.Plan.boundaries(m), ea, 1n) : {lhs == C.crossing.faces(_, mb, lower) : Maybe<&2, C.Crossing>}
      %M.numbered(m, C.Plan.boundaries(m), eb, 1n) : {lhs == C.crossing.faces(fa, _, lower) : Maybe<&2, C.Crossing>}
      {==}

def query(x: C.Int, z: C.Int, u: C.Int, v: C.Int, l: C.Int) -> S.Site:
  S.Site{S.plus(S.signed(x), S.signed(u)), S.plus(S.signed(z), S.signed(v)), S.signed(l)}

def point(-x: C.Int, -z: C.Int, -u: C.Int, -v: C.Int, l: C.Int) ->
    {E.Point{D.mix(x, u), D.mix(z, v), l} == E.point(query(x, z, u, v, l)) : E.Point}:
  %A.normal(l) : {E.Point{D.mix(x, u), D.mix(z, v), _} == E.point(query(x, z, u, v, l)) : E.Point}
  {==}

def shared(+ms: List<&2, S.Mark>, +x: C.Int, +z: C.Int, +u: C.Int, +v: C.Int, +l: C.Int, +h: C.Int) ->
    {read(ms, H.join(D.mix(x, u), D.mix(z, v), l, h)) ==
      S.passage(S.find(ms, query(x, z, u, v, l)), S.find(ms, query(x, z, u, v, h))) : Maybe<&2, C.Crossing>}:
  -lhs = read(ms, H.join(D.mix(x, u), D.mix(z, v), l, h))
  %P.passage(ms, query(x, z, u, v, l), query(x, z, u, v, h)) : {lhs == _ : Maybe<&2, C.Crossing>}
  %point(x, z, u, v, l) : {lhs == P.at(ms, _, E.point(query(x, z, u, v, h))) : Maybe<&2, C.Crossing>}
  %point(x, z, u, v, h) : {lhs == P.at(ms, E.Point{D.mix(x, u), D.mix(z, v), l}, _) : Maybe<&2, C.Crossing>}
  {==}

def between(+ms: List<&2, S.Mark>, a: C.Floor, b: C.Floor, -reach: Nat) ->
    {test(C.side_to(a, b), C.matches(reach, C.Floor.level(a), C.Floor.level(b)), read(ms, H.span(a, b))) ==
      S.between(reach, ms, S.site(a), S.site(b)) : Maybe<&2, C.Crossing>}:
  match a b:
    case C.Floor{_, +x, +z, +l} C.Floor{_, +u, +v, +h}:
      -s = G.side(x, z, u, v)
      -lhs = test(s, C.matches(reach, l, h), read(ms, H.span(a, b)))
      -faces = S.passage(S.find(ms, query(x, z, u, v, l)), S.find(ms, query(x, z, u, v, h)))
      %G.cardinal(x, z, u, v) : {lhs == Bool.pick(Maybe<&2, C.Crossing>,
        Bool.and(_, Nat.is_le(S.distance(S.signed(l), S.signed(h)), reach)), faces, None{}) : Maybe<&2, C.Crossing>}
      %A.signed(l, h) : {lhs == Bool.pick(Maybe<&2, C.Crossing>,
        Bool.and(G.found(s), Nat.is_le(_, reach)), faces, None{}) : Maybe<&2, C.Crossing>}
      %shared(ms, x, z, u, v, l, h) : {lhs == test(s, C.matches(reach, l, h), _) : Maybe<&2, C.Crossing>}
      {==}

def crossing(+m: C.Plan, +a: C.Floor, +b: C.Floor) ->
    {C.crossing(m, a, b) == S.between(C.Plan.reach(m), marks(m), S.site(a), S.site(b)) : Maybe<&2, C.Crossing>}:
  +s = C.side_to(a, b)
  +ok = C.matches(C.Plan.reach(m), C.Floor.level(a), C.Floor.level(b))
  %between(marks(m), a, b, C.Plan.reach(m)) : {C.crossing(m, a, b) == _ : Maybe<&2, C.Crossing>}
  %Equal.sym(H.Faces, H.span(a, b), H.target(s, a, b), H.aligned(a, b)) :
    {C.crossing(m, a, b) == test(s, ok, read(marks(m), _)) : Maybe<&2, C.Crossing>}
  eligible(s, ok, m, a, b)
