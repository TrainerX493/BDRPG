import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_identity.bend as D
import ./proof_support_point.bend as J
import ./proof_canonical_classify.bend as C
import ./proof_canonical_scan.bend as V
import ./proof_canonical_orientation.bend as Z
import ./proof_canonical_extent.bend as E
import ./proof_canonical_box.bend as B

def projected_axis(k: O.Axis, a: T.Point, b: T.Point, eq: R.SamePoint(a, b)) ->
    R.Same(O.along(k, a), O.along(k, b)):
  match k a b:
    case O.AlongX{} T.Point{_, _, _} T.Point{_, _, _}:
      (same, _) = eq
      same
    case O.AlongZ{} T.Point{_, _, _} T.Point{_, _, _}:
      (_, (_, same)) = eq
      same

def last_projects(xs: List<&2, T.Point>, +axis: O.Axis, a: T.Point) ->
    {O.along(axis, S.last_vertex(xs, a)) == E.last_along(xs, axis, O.along(axis, a)) : T.Rat}:
  match xs:
    case Nil{}:
      {==}
    case Con{b, rest}:
      last_projects(rest, axis, b)

def checked_last(+xs: List<&2, T.Point>, +axis: O.Axis, +from: T.Point, +to: T.Point,
    yes: {I.has_last(xs, from, to) == True{} : Bool}) ->
    R.Same(E.last_along(xs, axis, O.along(axis, from)), O.along(axis, to)):
  %last_projects(xs, axis, from) : R.Same(_, O.along(axis, to))
  +last = S.last_vertex(xs, from)
  projected_axis(axis, last, to,
    J.point_sound(last, to, Equal.trans(Bool, A.point_equal(last, to), I.has_last(xs, from, to),
      True{}, C.last_check(xs, from, to), yes)))

def keep_right(-left: Bool, -right: Bool,
    both: Pair({left == True{} : Bool}, {right == True{} : Bool})) -> {right == True{} : Bool}:
  (_, yes) = both
  yes

def right_truth(a: Bool, b: Bool, both: {Bool.and(a, b) == True{} : Bool}) ->
    {b == True{} : Bool}:
  keep_right(a, b, D.and_sound(a, b, both))

def terminal_along(xs: List<&2, T.Point>, +a: T.Point, +b: T.Point, +axis: O.Axis,
    ends: {I.has_terminals(xs, a, b) == True{} : Bool}) ->
    R.Same(E.last_along(xs, axis, O.along(axis, a)), O.along(axis, b)):
  match xs:
    case Nil{}:
      Empty.absurd(R.Same(O.along(axis, a), O.along(axis, b)), N.false_not_true(ends))
    case Con{h, Nil{}}:
      Empty.absurd(R.Same(O.along(axis, h), O.along(axis, b)), N.false_not_true(ends))
    case Con{+h, Con{+n, +rest}}:
      checked_last(rest, axis, n, b, right_truth(A.point_equal(h, a), I.has_last(rest, n, b), ends))

def convert_extent(+xs: List<&2, T.Point>, +a: T.Point, +b: T.Point, +axis: O.Axis, +up: Bool, pad: Nat,
    same: R.Same(E.last_along(xs, axis, O.along(axis, a)), O.along(axis, b)),
    extent: E.Extent(xs, axis, up, Z.y_coordinate(a), O.across(axis, a), O.along(axis, a))) ->
    {I.every_vertex(I.inset_bounds(a, b, A.nat(pad)), xs) == True{} : Bool}:
  (_, bounded) = extent
  B.all_inside(xs, a, b, axis, up, pad, E.last_along(xs, axis, O.along(axis, a)), same, bounded)

def axis_box(+xs: List<&2, T.Point>, +a: T.Point, +b: T.Point, +axis: O.Axis, +up: Bool, pad: Nat,
    terms: {I.has_terminals(xs, a, b) == True{} : Bool},
    scanned: {O.vertices(xs, axis, up, Z.y_coordinate(a), O.across(axis, a), O.along(axis, a)) == True{} : Bool}) ->
    {I.every_vertex(I.inset_bounds(a, b, A.nat(pad)), xs) == True{} : Bool}:
  +first = O.along(axis, a)
  +h = Z.y_coordinate(a)
  +other = O.across(axis, a)
  convert_extent(xs, a, b, axis, up, pad, terminal_along(xs, a, b, axis, terms),
    E.from_chain(xs, axis, up, h, other, first, V.scan_sound(xs, axis, up, h, other, first, scanned)))

def centres_box(+xs: List<&2, T.Point>, +a: T.Point, +b: T.Point, pad: Nat,
    terms: {I.has_terminals(xs, a, b) == True{} : Bool},
    scanned: {O.order_on_centres(a, b, xs) == True{} : Bool}) ->
    {I.every_vertex(I.inset_bounds(a, b, A.nat(pad)), xs) == True{} : Bool}:
  T.Point{_, _, _} = a
  +axis = O.axis(a, b)
  axis_box(xs, a, b, axis, A.le(O.along(axis, a), O.along(axis, b)), pad, terms, scanned)

def vertices_to_decision(-b: I.Bounds, -xs: List<&2, T.Point>,
    yes: {I.every_vertex(b, xs) == True{} : Bool}) ->
    {I.vertices_result(I.every_vertex(b, xs)) == T.Accepted{} : T.Decision}:
  %Equal.sym(Bool, I.every_vertex(b, xs), True{}, yes) : {I.vertices_result(_) == T.Accepted{} : T.Decision}
  {==}

def ready_box(+p: T.RectPair, r: T.Route,
    matched: {I.route_matches(p, r) == True{} : Bool},
    scanned: {O.check_gate(T.PairReady{p, r}) == True{} : Bool}) ->
    {I.gate_result(T.PairReady{p, r}) == T.Accepted{} : T.Decision}:
  T.RectPair{+k, T.FloorRow{+a, _, _, _}, T.FloorRow{+b, _, _, _}, +c, _, +w} = p
  T.Route{rk, ra, rb, +xs} = r
  +start = I.start(p)
  +end = I.destination(p)
  terms = right_truth(A.frame_equal(rk, k) && A.tile_equal(ra, a) && A.tile_equal(rb, b),
    I.has_terminals(xs, start, end), matched)
  vertices_to_decision(I.bounds(p), xs,
    centres_box(xs, start, end, Nat.sub(c, w), terms, scanned))

def route_branch(+p: T.RectPair, +r: T.Route, ok: Bool,
    exact: {I.route_matches(p, r) == ok : Bool},
    yes: {O.check_gate(I.with_route(ok, p, r)) == True{} : Bool}) ->
    {I.gate_result(I.with_route(ok, p, r)) == T.Accepted{} : T.Decision}:
  match ok:
    case False{}:
      Empty.absurd({T.InvalidRoute{} == T.Accepted{} : T.Decision}, N.false_not_true(yes))
    case True{}:
      ready_box(p, r, exact, yes)

def pair_branch(+p: T.RectPair, +r: T.Route, ordinary: Bool,
    yes: {O.check_gate(I.with_pair(ordinary, p, r)) == True{} : Bool}) ->
    {I.gate_result(I.with_pair(ordinary, p, r)) == T.Accepted{} : T.Decision}:
  match ordinary:
    case False{}:
      Empty.absurd({T.OutsidePair{} == T.Accepted{} : T.Decision}, N.false_not_true(yes))
    case True{}:
      route_branch(p, r, I.route_matches(p, r), {==}, yes)

def width_branch(+p: T.RectPair, r: T.Route, fits: Bool,
    yes: {O.check_gate(I.with_width(fits, p, r)) == True{} : Bool}) ->
    {I.gate_result(I.with_width(fits, p, r)) == T.Accepted{} : T.Decision}:
  match fits:
    case False{}:
      Empty.absurd({T.Malformed{} == T.Accepted{} : T.Decision}, N.false_not_true(yes))
    case True{}:
      pair_branch(p, r, I.plain_pair(p), yes)

def SoundGate(-g: T.Gate) -> Type:
  {O.check_gate(g) == True{} : Bool} -> {I.gate_result(g) == T.Accepted{} : T.Decision}

def transport_gate(-a: T.Gate, -b: T.Gate, eq: {a == b : T.Gate}, pass: SoundGate(b)) -> SoundGate(a):
  %Equal.sym(T.Gate, a, b, eq) : SoundGate(_)
  pass

def offer_accepted(+p: T.RectPair, +r: T.Route) -> SoundGate(I.checked(p, r)):
  transport_gate(I.checked(p, r), I.with_width(C.WidthPredictor(p), p, r), C.checked_width(p, r),
    yes => width_branch(p, r, C.WidthPredictor(p), yes))

# This is the exact second component of the approved QueryDuty, for
# arbitrary queries. It does not assume either classifier equivalence or
# the separately required affine-parameter equivalence.
def accepted_if_canonical(q: T.Query, yes: {O.check(q) == True{} : Bool}) ->
    {I.check(q) == T.Accepted{} : T.Decision}:
  match q:
    case T.WireFailure{}:
      Empty.absurd({T.Malformed{} == T.Accepted{} : T.Decision}, N.false_not_true(yes))
    case T.Offer{p, r}:
      offer_accepted(p, r)(yes)
