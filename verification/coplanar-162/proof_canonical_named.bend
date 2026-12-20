import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_identity.bend as D
import ./proof_support_primitives.bend as P

def point_refl(p: T.Point) -> {A.point_equal(p, p) == True{} : Bool}:
  T.Point{+x, +y, +z} = p
  xy = D.and_intro(A.eq(x, x), A.eq(y, y), P.eq_complete(x, x, P.same_refl(x)),
    P.eq_complete(y, y, P.same_refl(y)))
  D.and_intro(A.eq(x, x) && A.eq(y, y), A.eq(z, z), xy, P.eq_complete(z, z, P.same_refl(z)))

def with_terminal(xs: List<&2, T.Point>, tail: T.Point) -> List<&2, T.Point>:
  List.append(&2, T.Point, xs, [tail])

def terminal_of_appended(xs: List<&2, T.Point>, a: T.Point, +tail: T.Point) ->
    {S.last_vertex(with_terminal(xs, tail), a) == tail : T.Point}:
  match xs:
    case Nil{}:
      {==}
    case Con{head, rest}:
      terminal_of_appended(rest, head, tail)

def named_points(+p: T.RectPair, middle: List<&2, T.Point>) -> List<&2, T.Point>:
  S.first_centre(p) <> with_terminal(middle, S.last_centre(p))

def final_endpoint(+bs: List<&2, T.Point>, +middle: T.Point, +tail: T.Point) ->
    {A.point_equal(S.last_vertex(with_terminal(bs, tail), middle), tail) == True{} : Bool}:
  %Equal.sym(T.Point, S.last_vertex(with_terminal(bs, tail), middle), tail,
    terminal_of_appended(bs, middle, tail)) : {A.point_equal(_, tail) == True{} : Bool}
  point_refl(tail)

def middle_endpoints(+p: T.RectPair, middle: List<&2, T.Point>) ->
    {S.endpoints(p, named_points(p, middle)) == True{} : Bool}:
  match middle:
    case Nil{}:
      +first = S.first_centre(p)
      +last = S.last_centre(p)
      D.and_intro(A.point_equal(first, first), A.point_equal(last, last), point_refl(first), point_refl(last))
    case Con{+m, +rest}:
      +first = S.first_centre(p)
      +last = S.last_centre(p)
      D.and_intro(A.point_equal(first, first), A.point_equal(S.last_vertex(with_terminal(rest, last), m), last),
        point_refl(first), final_endpoint(rest, m, last))

def named_ok(+p: T.RectPair, +xs: List<&2, T.Point>, ends: {S.endpoints(p, xs) == True{} : Bool}) ->
    {S.route_ok(p, S.address(p, xs)) == True{} : Bool}:
  T.RectPair{+f, T.FloorRow{+a, _, _, _}, T.FloorRow{+b, _, _, _}, _, _, _} = p
  framed_a = D.and_intro(A.frame_equal(f, f), A.tile_equal(a, a), D.frame_self(f), D.tile_self(a))
  framed_b = D.and_intro(A.frame_equal(f, f) && A.tile_equal(a, a), A.tile_equal(b, b), framed_a, D.tile_self(b))
  D.and_intro(A.frame_equal(f, f) && A.tile_equal(a, a) && A.tile_equal(b, b), S.endpoints(p, xs), framed_b, ends)

def ready_bits(+p: T.RectPair, +r: T.Route,
    guard: Pair({S.body_fits(p) == True{} : Bool}, {S.adjacent_pair(p) == True{} : Bool}),
    route: {S.route_ok(p, r) == True{} : Bool}) ->
    {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate}:
  (fits, adjacent) = guard
  %Equal.sym(Bool, S.body_fits(p), True{}, fits) :
    {S.eligible_gate(p, r, _, S.adjacent_pair(p)) == T.PairReady{p, r} : T.Gate}
  %Equal.sym(Bool, S.adjacent_pair(p), True{}, adjacent) :
    {S.eligible_gate(p, r, True{}, _) == T.PairReady{p, r} : T.Gate}
  %Equal.sym(Bool, S.route_ok(p, r), True{}, route) :
    {S.route_gate(_, p, r) == T.PairReady{p, r} : T.Gate}
  {==}

def ready_semantic(+p: T.RectPair, +r: T.Route,
    valid: {S.valid_pair(p) == True{} : Bool},
    route: {S.route_ok(p, r) == True{} : Bool}) ->
    {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate}:
  ready_bits(p, r, D.and_sound(S.body_fits(p), S.adjacent_pair(p), valid), route)

def named_route(+p: T.RectPair, middle: List<&2, T.Point>) -> T.Route:
  S.address(p, named_points(p, middle))

def named_semantic(+p: T.RectPair, +middle: List<&2, T.Point>,
    valid: {S.valid_pair(p) == True{} : Bool}) ->
    {S.classify(T.Offer{p, named_route(p, middle)}) == T.PairReady{p, named_route(p, middle)} : T.Gate}:
  ready_semantic(p, named_route(p, middle), valid, named_ok(p, named_points(p, middle), middle_endpoints(p, middle)))

def straight_semantic(+p: T.RectPair, valid: {S.valid_pair(p) == True{} : Bool}) ->
    {S.classify(T.Offer{p, S.address(p, [S.first_centre(p), S.last_centre(p)])}) ==
      T.PairReady{p, S.address(p, [S.first_centre(p), S.last_centre(p)])} : T.Gate}:
  named_semantic(p, [], valid)

