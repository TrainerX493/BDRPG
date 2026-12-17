import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_canonical_law.bend as C
import ./proof_support_identity.bend as D
import ./proof_support_point.bend as J
import ./proof_support_center_agreement.bend as M
import ./proof_canonical_orientation.bend as V
import ./proof_canonical_centres.bend as X
import ./proof_canonical_geometry.bend as H
import ./proof_canonical_admitted_axis.bend as K
import ./proof_canonical_implies_support.bend as P
import ./proof_canonical_parameterize.bend as L
import ./proof_canonical_change_legs.bend as G

def vertices(r: T.Route) -> List<&2, T.Point>:
  T.Route{_, _, _, ps} = r
  ps

def GameLeg(+p: T.RectPair) -> T.Leg:
  T.Leg{S.first_centre(p), S.last_centre(p)}

def IntervalLeg(+p: T.RectPair) -> T.Leg:
  T.Leg{I.start(p), I.destination(p)}

def both_semantic_leg(+p: T.RectPair) -> G.Agreement(IntervalLeg(p), GameLeg(p)):
  (J.point_complete(I.start(p), S.first_centre(p), X.point_swap(S.first_centre(p), I.start(p), M.first_centre_agrees(p))),
   J.point_complete(I.destination(p), S.last_centre(p), X.point_swap(S.last_centre(p), I.destination(p), M.last_centre_agrees(p))))

def both_interval_leg(+p: T.RectPair) -> G.Agreement(GameLeg(p), IntervalLeg(p)):
  (J.point_complete(S.first_centre(p), I.start(p), M.first_centre_agrees(p)),
   J.point_complete(S.last_centre(p), I.destination(p), M.last_centre_agrees(p)))

def FirstAgreement(+p: T.RectPair) -> R.SamePoint(I.start(p), S.first_centre(p)):
  X.point_swap(S.first_centre(p), I.start(p), M.first_centre_agrees(p))

def FirstProjected(+p: T.RectPair, +x: T.Point, first: {A.point_equal(x, I.start(p)) == True{} : Bool}) ->
    {A.point_equal(x, S.first_centre(p)) == True{} : Bool}:
  X.compare_into(x, I.start(p), S.first_centre(p), FirstAgreement(p), first)

def FirstToInterval(+p: T.RectPair, +x: T.Point, first: {A.point_equal(x, S.first_centre(p)) == True{} : Bool}) ->
    R.SamePoint(x, I.start(p)):
  X.point_chain(x, S.first_centre(p), I.start(p), J.point_sound(x, S.first_centre(p), first), M.first_centre_agrees(p))

def RouteTerminals(+p: T.RectPair, r: T.Route) -> Type:
  {I.has_terminals(vertices(r), I.start(p), I.destination(p)) == True{} : Bool}

def terminal_guard(+p: T.RectPair, r: T.Route, properly_addressed: {I.route_matches(p, r) == True{} : Bool}) ->
    RouteTerminals(p, r):
  T.RectPair{+k, T.FloorRow{+a, _, _, _}, T.FloorRow{+b, _, _, _}, _, _, _} = p
  T.Route{rk, ra, rb, +ps} = r
  P.right_truth(A.frame_equal(rk, k) && A.tile_equal(ra, a) && A.tile_equal(rb, b),
    I.has_terminals(ps, I.start(p), I.destination(p)), properly_addressed)

def interval_line(+p: T.RectPair, inv: T.Rat) -> L.Line:
  +a = I.start(p)
  +b = I.destination(p)
  +k = O.axis(a, b)
  L.Line{k, A.le(O.along(k, a), O.along(k, b)), a, b, inv}

def line_order(+p: T.RectPair, +inv: T.Rat) ->
    L.Direction(interval_line(p, inv), L.lo(interval_line(p, inv)), L.hi(interval_line(p, inv))):
  V.ordered_endpoints(L.lo(interval_line(p, inv)), L.hi(interval_line(p, inv)))

def facts_for_pair(+p: T.RectPair, valid: {S.valid_pair(p) == True{} : Bool}) -> K.AxisFacts(I.start(p), I.destination(p)):
  K.axis_from_shape(I.start(p), I.destination(p), H.centres_from_valid(p, valid))

def ScanFlag(+ps: List<&2, T.Point>, +l: L.Line) -> Bool:
  O.vertices(ps, L.axis(l), L.up(l), L.height(l), L.across(l), L.lo(l))

def order_shape(+a: T.Point, +b: T.Point, +ps: List<&2, T.Point>, -inv: T.Rat) ->
    {O.order_on_centres(a, b, ps) ==
     ScanFlag(ps, L.Line{O.axis(a, b), A.le(O.along(O.axis(a, b), a), O.along(O.axis(a, b), b)), a, b, inv}) : Bool}:
  T.Point{_, _, _} = a
  {==}

def scanned_form(+p: T.RectPair, r: T.Route, inv: T.Rat) ->
    {O.check_gate(T.PairReady{p, r}) == ScanFlag(vertices(r), interval_line(p, inv)) : Bool}:
  T.Route{_, _, _, ps} = r
  order_shape(I.start(p), I.destination(p), ps, inv)

def OrderedProgram(+p: T.RectPair, ps: List<&2, T.Point>, ts: List<&2, T.Rat>) -> Bool:
  match ps ts:
    case Con{x, rest} Con{+t, more}:
      A.eq(t, A.nat(0n)) && A.point_equal(x, S.first_centre(p)) && S.parameter_tail(rest, more, t, GameLeg(p))
    case _ _:
      False{}

def ordered_program_eq(+p: T.RectPair, r: T.Route, +ts: List<&2, T.Rat>) ->
    {S.ordered_affine(p, r, ts) == OrderedProgram(p, vertices(r), ts) : Bool}:
  T.Route{_, _, _, ps} = r
  match ps ts:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{_, _}:
      {==}
    case Con{_, _} Nil{}:
      {==}
    case Con{_, _} Con{_, _}:
      {==}

def OrderedPoints(-p: T.RectPair, -ps: List<&2, T.Point>) -> Type:
  Exists(List<&2, T.Rat>, ts => {OrderedProgram(p, ps, ts) == True{} : Bool})

def from_ordered_points(+p: T.RectPair, +r: T.Route, proof: OrderedPoints(p, vertices(r))) -> C.OrderedAffine(p, r):
  (+ts, yes) = proof
  (ts, Equal.trans(Bool, S.ordered_affine(p, r, ts), OrderedProgram(p, vertices(r), ts), True{}, ordered_program_eq(p, r, ts), yes))

def to_ordered_points(+p: T.RectPair, +r: T.Route, proof: C.OrderedAffine(p, r)) -> OrderedPoints(p, vertices(r)):
  (+ts, yes) = proof
  (ts, Equal.trans(Bool, OrderedProgram(p, vertices(r), ts), S.ordered_affine(p, r, ts), True{},
    Equal.sym(Bool, S.ordered_affine(p, r, ts), OrderedProgram(p, vertices(r), ts), ordered_program_eq(p, r, ts)), yes))
