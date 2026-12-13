import Base
import ./connections.bend as C
import ./plan_spec.bend as S
import ./plan_arithmetic.bend as A
import ./plan_edges.bend as E
import ./plan_marks.bend as M

def third(a: Bool, b: Bool, -c: Bool, ok: {Bool.and(a, Bool.and(b, c)) == True{} : Bool}) ->
    {c == True{} : Bool}:
  match a b:
    case False{} _:
      Empty.absurd({c == True{} : Bool}, A.absurd(ok))
    case True{} False{}:
      Empty.absurd({c == True{} : Bool}, A.absurd(ok))
    case True{} True{}:
      ok

def same_height(a: E.Point, b: E.Point, eq: {E.same(a, b) == True{} : Bool}) ->
    {E.level(a) == E.level(b) : C.Int}:
  match a b:
    case E.Point{x, z, l} E.Point{u, v, h}:
      A.int_equal(l, h, third(C.Int.same(x, u), C.Int.same(z, v), C.Int.same(l, h), eq))

def height(m: Maybe<&2, S.Mark>, default: C.Int) -> C.Int:
  match m:
    case None{}:
      default
    case Some{S.Mark{at, _, _}}:
      E.level(E.point(at))

def height_step(hit: Bool, +a: S.Site, +q: S.Site, -v: C.Face, -n: Nat, -tail: Maybe<&2, S.Mark>,
    eq: {S.same_site(a, q) == hit : Bool},
    rest: {height(tail, E.level(E.point(q))) == E.level(E.point(q)) : C.Int}) ->
    {height(Bool.pick(Maybe<&2, S.Mark>, hit, Some{S.Mark{a, v, n}}, tail), E.level(E.point(q))) ==
      E.level(E.point(q)) : C.Int}:
  match hit:
    case False{}:
      rest
    case True{}:
      same_height(E.point(a), E.point(q),
        Equal.trans(Bool, E.same(E.point(a), E.point(q)), S.same_site(a, q), True{}, E.compare(a, q), eq))

def stored(ms: List<&2, S.Mark>, +q: S.Site) ->
    {height(S.find(ms, q), E.level(E.point(q))) == E.level(E.point(q)) : C.Int}:
  match ms:
    case Nil{}:
      {==}
    case Con{S.Mark{+a, v, n}, +t}:
      height_step(S.same_site(a, q), a, q, v, n, S.find(t, q), {==}, stored(t, q))

def order(a: Maybe<&2, S.Mark>, b: Maybe<&2, S.Mark>, l: C.Int, h: C.Int) -> Bool:
  C.Int.is_le(height(a, l), height(b, h))

def either(-a: Maybe<&2, S.Mark>, -b: Maybe<&2, S.Mark>, lower: Bool,
    forward: {C.crossing.ordered(M.project(a), M.project(b)) == S.passage(a, b) : Maybe<&2, C.Crossing>},
    reverse: {C.crossing.ordered(M.project(b), M.project(a)) == S.passage(a, b) : Maybe<&2, C.Crossing>}) ->
    {C.crossing.faces(M.project(a), M.project(b), lower) == S.passage(a, b) : Maybe<&2, C.Crossing>}:
  match lower:
    case True{}:
      forward
    case False{}:
      reverse

def doors(lower: Bool, -i: Nat, -j: Nat) ->
    {C.crossing.faces(Some{C.PlacedFace{C.Door{}, i}}, Some{C.PlacedFace{C.Door{}, j}}, lower) ==
      Some{C.ViaDoor{Bool.pick(Nat, Bool.not(lower), j, i)}} : Maybe<&2, C.Crossing>}:
  match lower:
    case True{}:
      {==}
    case False{}:
      {==}

# Only two doors require comparing the stored levels. On a tie the first ID wins.
def travel(a: Maybe<&2, S.Mark>, b: Maybe<&2, S.Mark>, l: C.Int, h: C.Int) ->
    {C.crossing.faces(M.project(a), M.project(b), order(a, b, l, h)) == S.passage(a, b) : Maybe<&2, C.Crossing>}:
  match a b:
    case None{} None{}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case None{} Some{S.Mark{_, C.Wall{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case None{} Some{S.Mark{_, C.Opening{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case None{} Some{S.Mark{S.Site{_, _, _}, C.Door{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{_, C.Wall{}, _}} None{}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{_, C.Wall{}, _}} Some{S.Mark{_, C.Wall{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{_, C.Wall{}, _}} Some{S.Mark{_, C.Opening{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{_, C.Wall{}, _}} Some{S.Mark{S.Site{_, _, _}, C.Door{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{_, C.Opening{}, _}} None{}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{_, C.Opening{}, _}} Some{S.Mark{_, C.Wall{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{_, C.Opening{}, _}} Some{S.Mark{_, C.Opening{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{_, C.Opening{}, _}} Some{S.Mark{S.Site{_, _, _}, C.Door{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{S.Site{_, _, _}, C.Door{}, _}} None{}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{S.Site{_, _, _}, C.Door{}, _}} Some{S.Mark{_, C.Wall{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{S.Site{_, _, _}, C.Door{}, _}} Some{S.Mark{_, C.Opening{}, _}}:
      either(a, b, order(a, b, l, h), {==}, {==})
    case Some{S.Mark{S.Site{_, _, +x}, C.Door{}, i}} Some{S.Mark{S.Site{_, _, +y}, C.Door{}, j}}:
      %A.higher(x, y) : {C.crossing.faces(M.project(a), M.project(b), order(a, b, l, h)) ==
        Some{C.ViaDoor{Bool.pick(Nat, _, j, i)}} : Maybe<&2, C.Crossing>}
      doors(C.Int.is_le(A.norm(x), A.norm(y)), i, j)

def at(+ms: List<&2, S.Mark>, +a: E.Point, +b: E.Point) -> Maybe<&2, C.Crossing>:
  C.crossing.faces(M.lookup(ms, a), M.lookup(ms, b), C.Int.is_le(E.level(a), E.level(b)))

def passage(+ms: List<&2, S.Mark>, +a: S.Site, +b: S.Site) ->
    {at(ms, E.point(a), E.point(b)) == S.passage(S.find(ms, a), S.find(ms, b)) : Maybe<&2, C.Crossing>}:
  +ma = S.find(ms, a)
  +mb = S.find(ms, b)
  +l = E.level(E.point(a))
  +h = E.level(E.point(b))
  -fa = M.lookup(ms, E.point(a))
  -fb = M.lookup(ms, E.point(b))
  -lhs = at(ms, E.point(a), E.point(b))
  %travel(ma, mb, l, h) : {lhs == _ : Maybe<&2, C.Crossing>}
  %M.find(ms, a) : {lhs == C.crossing.faces(_, M.project(mb), order(ma, mb, l, h)) : Maybe<&2, C.Crossing>}
  %M.find(ms, b) : {lhs == C.crossing.faces(fa, _, order(ma, mb, l, h)) : Maybe<&2, C.Crossing>}
  %stored(ms, a) : {C.crossing.faces(fa, fb, C.Int.is_le(_, h)) == C.crossing.faces(fa, fb, order(ma, mb, l, h)) :
    Maybe<&2, C.Crossing>}
  %stored(ms, b) : {C.crossing.faces(fa, fb, C.Int.is_le(height(ma, l), _)) ==
    C.crossing.faces(fa, fb, order(ma, mb, l, h)) : Maybe<&2, C.Crossing>}
  {==}
