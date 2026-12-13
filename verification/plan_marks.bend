import Base
import ./connections.bend as C
import ./plan_spec.bend as S
import ./plan_edges.bend as E
import ./plan_portals.bend as P
import ./plan_floors.bend as F

# Number every source record, even when a missing floor will invalidate the plan.
def push(f: Maybe<&2, C.Floor>, side: C.Side, face: C.Face, n: Nat, tail: List<&2, S.Mark>) -> List<&2, S.Mark>:
  match f:
    case None{}:
      tail
    case Some{a}:
      S.Mark{S.midpoint(S.site(a), side), face, n} <> tail

def raw(+fs: List<&2, C.Floor>, bs: List<&2, C.Boundary>, +n: Nat) -> List<&2, S.Mark>:
  match bs:
    case Nil{}:
      Nil{}
    case Con{C.Boundary{i, s, f}, t}:
      push(C.floor_at(fs, i), s, f, n, raw(fs, t, 1n+n))

def project(m: Maybe<&2, S.Mark>) -> Maybe<&2, C.PlacedFace>:
  match m:
    case None{}:
      None{}
    case Some{S.Mark{_, face, n}}:
      Some{C.PlacedFace{face, n}}

def lookup(ms: List<&2, S.Mark>, +q: E.Point) -> Maybe<&2, C.PlacedFace>:
  match ms:
    case Nil{}:
      None{}
    case Con{S.Mark{site, face, n}, t}:
      C.face_on.pick(C.PlacedFace{face, n}, E.same(E.point(site), q), lookup(t, q))

def put(k: Bool, -a: S.Site, -face: C.Face, -n: Nat, -tail: Maybe<&2, S.Mark>) ->
    {C.face_on.pick(C.PlacedFace{face, n}, k, project(tail)) ==
      project(Bool.pick(Maybe<&2, S.Mark>, k, Some{S.Mark{a, face, n}}, tail)) : Maybe<&2, C.PlacedFace>}:
  match k:
    case False{}:
      {==}
    case True{}:
      {==}

def find(ms: List<&2, S.Mark>, +q: S.Site) ->
    {lookup(ms, E.point(q)) == project(S.find(ms, q)) : Maybe<&2, C.PlacedFace>}:
  match ms:
    case Nil{}:
      {==}
    case Con{S.Mark{+a, face, n}, +t}:
      -lhs = lookup(S.Mark{a, face, n} <> t, E.point(q))
      %put(S.same_site(a, q), a, face, n, S.find(t, q)) : {lhs == _ : Maybe<&2, C.PlacedFace>}
      %E.compare(a, q) : {lhs == C.face_on.pick(C.PlacedFace{face, n}, _, project(S.find(t, q))) : Maybe<&2, C.PlacedFace>}
      %find(t, q) : {lhs == C.face_on.pick(C.PlacedFace{face, n}, E.same(E.point(a), E.point(q)), _) : Maybe<&2, C.PlacedFace>}
      {==}

def match_mark(+a: C.Floor, +s: C.Side, +e: C.Edge) ->
    {C.edge_same(C.edge(a, s), e) == E.same(E.point(S.midpoint(S.site(a), s)), E.encoded(e)) : Bool}:
  %Equal.sym(E.Point, E.point(S.midpoint(S.site(a), s)), E.encoded(C.edge(a, s)), E.midpoint(a, s)) :
    {C.edge_same(C.edge(a, s), e) == E.same(_, E.encoded(e)) : Bool}
  E.edge_same(C.edge(a, s), e)

def lookup_step(f: Maybe<&2, C.Floor>, s: C.Side, -v: C.Face, -n: Nat, -tail: List<&2, S.Mark>, e: C.Edge) ->
    {C.face_on.pick(C.PlacedFace{v, n}, C.face_on.at(f, s, e), lookup(tail, E.encoded(e))) ==
      lookup(push(f, s, v, n, tail), E.encoded(e)) : Maybe<&2, C.PlacedFace>}:
  match f:
    case None{}:
      {==}
    case Some{a}:
      %match_mark(a, s, e) : {C.face_on.pick(C.PlacedFace{v, n}, C.edge_same(C.edge(a, s), e), lookup(tail, E.encoded(e))) ==
        C.face_on.pick(C.PlacedFace{v, n}, _, lookup(tail, E.encoded(e))) : Maybe<&2, C.PlacedFace>}
      {==}

def numbered(+m: C.Plan, bs: List<&2, C.Boundary>, +e: C.Edge, +n: Nat) ->
    {C.face_on.numbered(m, bs, e, n) == lookup(raw(C.Plan.floors(m), bs, n), E.encoded(e)) : Maybe<&2, C.PlacedFace>}:
  match bs:
    case Nil{}:
      {==}
    case Con{C.Boundary{+i, +s, v}, +t}:
      -lhs = C.face_on.numbered(m, C.Boundary{i, s, v} <> t, e, n)
      %lookup_step(C.floor_at(C.Plan.floors(m), i), s, v, n, raw(C.Plan.floors(m), t, 1n+n), e) :
        {lhs == _ : Maybe<&2, C.PlacedFace>}
      %numbered(m, t, e, 1n+n) : {lhs == C.face_on.pick(C.PlacedFace{v, n}, C.face_on.hit(m, i, s, e), _) :
        Maybe<&2, C.PlacedFace>}
      {==}

def nothing(m: Maybe<&2, C.PlacedFace>) -> Bool:
  Maybe.is_none(&2, C.PlacedFace, m)

def flip(a: E.Point, b: E.Point) -> {E.same(a, b) == E.same(b, a) : Bool}:
  match a b:
    case E.Point{x, z, l} E.Point{u, v, h}:
      -lhs = E.same(E.Point{x, z, l}, E.Point{u, v, h})
      %F.int_flip(x, u) : {lhs == Bool.and(_, Bool.and(C.Int.same(v, z), C.Int.same(h, l))) : Bool}
      %F.int_flip(z, v) : {lhs == Bool.and(C.Int.same(x, u), Bool.and(_, C.Int.same(h, l))) : Bool}
      %F.int_flip(l, h) : {lhs == Bool.and(C.Int.same(x, u), Bool.and(C.Int.same(z, v), _)) : Bool}
      {==}

def clear_mark(+a: C.Floor, +s: C.Side, +e: C.Edge) ->
    {C.edge_same(e, C.edge(a, s)) == E.same(E.point(S.midpoint(S.site(a), s)), E.encoded(e)) : Bool}:
  -lhs = C.edge_same(e, C.edge(a, s))
  %Equal.sym(E.Point, E.point(S.midpoint(S.site(a), s)), E.encoded(C.edge(a, s)), E.midpoint(a, s)) :
    {lhs == E.same(_, E.encoded(e)) : Bool}
  %flip(E.encoded(e), E.encoded(C.edge(a, s))) : {lhs == _ : Bool}
  E.edge_same(e, C.edge(a, s))

def clear_pick(k: Bool, -v: C.PlacedFace, -r: Maybe<&2, C.PlacedFace>) ->
    {Bool.and(Bool.not(k), nothing(r)) == nothing(C.face_on.pick(v, k, r)) : Bool}:
  match k:
    case False{}:
      {==}
    case True{}:
      {==}

def clear_step(f: Maybe<&2, C.Floor>, +s: C.Side, -v: C.Face, -n: Nat, -tail: List<&2, S.Mark>, +e: C.Edge) ->
    {Bool.and(C.edge_free.one(e, C.boundary_edge.at(f, s)), nothing(lookup(tail, E.encoded(e)))) ==
      nothing(lookup(push(f, s, v, n, tail), E.encoded(e))) : Bool}:
  match f:
    case None{}:
      {==}
    case Some{+a}:
      -rest = lookup(tail, E.encoded(e))
      -lhs = Bool.and(Bool.not(C.edge_same(e, C.edge(a, s))), nothing(rest))
      %clear_pick(E.same(E.point(S.midpoint(S.site(a), s)), E.encoded(e)), C.PlacedFace{v, n}, rest) : {lhs == _ : Bool}
      %clear_mark(a, s, e) : {lhs == Bool.and(Bool.not(_), nothing(rest)) : Bool}
      {==}

def free(+e: C.Edge, +fs: List<&2, C.Floor>, bs: List<&2, C.Boundary>, +n: Nat) ->
    {C.edge_free(e, fs, bs) == nothing(lookup(raw(fs, bs, n), E.encoded(e))) : Bool}:
  match bs:
    case Nil{}:
      {==}
    case Con{C.Boundary{i, s, v}, +t}:
      -lhs = C.edge_free(e, fs, C.Boundary{i, s, v} <> t)
      %clear_step(C.floor_at(fs, i), s, v, n, raw(fs, t, 1n+n), e) : {lhs == _ : Bool}
      %free(e, fs, t, 1n+n) : {lhs == Bool.and(C.edge_free.one(e, C.boundary_edge.at(C.floor_at(fs, i), s)), _) : Bool}
      {==}

def unused(+a: C.Floor, +s: C.Side, +fs: List<&2, C.Floor>, +bs: List<&2, C.Boundary>, +n: Nat) ->
    {C.edge_free(C.edge(a, s), fs, bs) == nothing(project(S.find(raw(fs, bs, n), S.midpoint(S.site(a), s)))) : Bool}:
  -lhs = C.edge_free(C.edge(a, s), fs, bs)
  %find(raw(fs, bs, n), S.midpoint(S.site(a), s)) : {lhs == nothing(_) : Bool}
  %Equal.sym(E.Point, E.point(S.midpoint(S.site(a), s)), E.encoded(C.edge(a, s)), E.midpoint(a, s)) :
    {lhs == nothing(lookup(raw(fs, bs, n), _)) : Bool}
  free(C.edge(a, s), fs, bs, n)

def output(ok: Bool, ms: List<&2, S.Mark>) -> Maybe<&2, List<&2, S.Mark>>:
  Bool.pick(Maybe<&2, List<&2, S.Mark>>, ok, Some{ms}, None{})

def add(-ms: List<&2, S.Mark>, -mark: S.Mark, prior: Maybe<&2, S.Mark>) ->
    {output(Bool.and(nothing(project(prior)), True{}), mark <> ms) == S.add(ms, mark, prior) :
      Maybe<&2, List<&2, S.Mark>>}:
  match prior:
    case None{}:
      {==}
    case Some{S.Mark{_, _, _}}:
      {==}

def failed(ok: Bool, -ms: List<&2, S.Mark>) ->
    {output(Bool.and(ok, False{}), ms) == None{} : Maybe<&2, List<&2, S.Mark>>}:
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

def place(origin: Maybe<&2, S.Site>, side: C.Side, face: C.Face, n: Nat,
    tail: Maybe<&2, List<&2, S.Mark>>) -> Maybe<&2, List<&2, S.Mark>>:
  do Maybe<&2, List<&2, S.Mark>>:
    a : S.Site <- origin
    +ms : List<&2, S.Mark> <- tail
    +at : S.Site = S.midpoint(a, side)
    S.add(ms, S.Mark{at, face, n}, S.find(ms, at))

def validate(origin: Maybe<&2, C.Floor>, ok: Bool, +s: C.Side, +v: C.Face, +n: Nat,
    +fs: List<&2, C.Floor>, +t: List<&2, C.Boundary>) ->
    {output(Bool.and(C.boundaries_ok.one(C.boundary_edge.at(origin, s), fs, t), ok),
      push(origin, s, v, n, raw(fs, t, 1n+n))) ==
      place(P.site(origin), s, v, n, output(ok, raw(fs, t, 1n+n))) : Maybe<&2, List<&2, S.Mark>>}:
  match origin ok:
    case None{} _:
      {==}
    case Some{a} False{}:
      failed(C.edge_free(C.edge(a, s), fs, t), push(Some{a}, s, v, n, raw(fs, t, 1n+n)))
    case Some{+a} True{}:
      +at = S.midpoint(S.site(a), s)
      +ms = raw(fs, t, 1n+n)
      -lhs = output(Bool.and(C.edge_free(C.edge(a, s), fs, t), True{}), S.Mark{at, v, n} <> ms)
      %add(ms, S.Mark{at, v, n}, S.find(ms, at)) : {lhs == _ : Maybe<&2, List<&2, S.Mark>>}
      %unused(a, s, fs, t, 1n+n) : {lhs == output(Bool.and(_, True{}), S.Mark{at, v, n} <> ms) :
        Maybe<&2, List<&2, S.Mark>>}
      {==}

def marks(+fs: List<&2, C.Floor>, bs: List<&2, C.Boundary>, +n: Nat) ->
    {output(C.boundaries_ok(fs, bs), raw(fs, bs, n)) == S.marks(fs, bs, n) : Maybe<&2, List<&2, S.Mark>>}:
  match bs:
    case Nil{}:
      {==}
    case Con{C.Boundary{+i, +s, +v}, +t}:
      -lhs = output(C.boundaries_ok(fs, C.Boundary{i, s, v} <> t), raw(fs, C.Boundary{i, s, v} <> t, n))
      %marks(fs, t, 1n+n) : {lhs == place(S.locate(fs, i), s, v, n, _) : Maybe<&2, List<&2, S.Mark>>}
      %P.locate(fs, i) : {lhs == place(_, s, v, n, output(C.boundaries_ok(fs, t), raw(fs, t, 1n+n))) :
        Maybe<&2, List<&2, S.Mark>>}
      validate(C.floor_at(fs, i), C.boundaries_ok(fs, t), s, v, n, fs, t)
