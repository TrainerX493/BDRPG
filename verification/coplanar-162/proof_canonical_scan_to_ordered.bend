import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_canonical_law.bend as C
import ./proof_support_nat.bend as N
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as H
import ./proof_support_identity.bend as D
import ./proof_support_point.bend as J
import ./proof_canonical_centres.bend as X
import ./proof_canonical_scan.bend as V
import ./proof_canonical_orientation.bend as Z
import ./proof_canonical_implies_support.bend as U
import ./proof_canonical_admitted_axis.bend as K
import ./proof_canonical_parameters.bend as F
import ./proof_canonical_parameterize.bend as L
import ./proof_canonical_affine_points.bend as G
import ./proof_canonical_change_legs.bend as Y
import ./proof_canonical_route_context.bend as B
import ./proof_canonical_scalar_order.bend as Q
import ./proof_canonical_scalar_inverse.bend as Rv

def start_parameter_zero(+l: L.Line, +p: T.Point, anchor: R.Same(L.extent_axis(l, p), L.lo(l)),
    inv1: {L.CertInv(l) == True{} : Bool}, inv2: {L.CertInv(l) == True{} : Bool}) ->
    {A.eq(L.param(l, L.extent_axis(l, p)), A.nat(0n)) == True{} : Bool}:
  +x = L.extent_axis(l, p)
  P.eq_complete(L.param(l, x), A.nat(0n),
    H.same_trans(L.param(l, x), L.param(l, L.lo(l)), A.nat(0n),
      Q.rate_same(L.up(l), L.lo(l), x, L.lo(l), L.inverse(l), anchor,
        P.le_sound(A.nat(0n), L.inverse(l), inv1)),
      Q.rate_initial(L.up(l), L.lo(l), L.inverse(l), P.le_sound(A.nat(0n), L.inverse(l), inv2))))

def param_zero_from(+l: L.Line, +p: T.Point, anchor: {A.point_equal(p, L.start(l)) == True{} : Bool},
    invs: Pair({L.CertInv(l) == True{} : Bool}, {L.CertInv(l) == True{} : Bool})) ->
    {A.eq(L.param(l, L.extent_axis(l, p)), A.nat(0n)) == True{} : Bool}:
  (i, j) = invs
  start_parameter_zero(l, p, U.projected_axis(L.axis(l), p, L.start(l), J.point_sound(p, L.start(l), anchor)), i, j)

def prepend_ordered(+p: T.RectPair, +x: T.Point, +tail: List<&2, T.Point>, +t: T.Rat,
    zero: {A.eq(t, A.nat(0n)) == True{} : Bool}, first: {A.point_equal(x, S.first_centre(p)) == True{} : Bool},
    recovered: Exists(List<&2, T.Rat>, ts => F.ParameterTail(tail, ts, t, B.GameLeg(p)))) ->
    B.OrderedPoints(p, x <> tail):
  (+ts, rest) = recovered
  +v = A.point_equal(x, S.first_centre(p))
  +z = A.eq(t, A.nat(0n))
  (t <> ts, D.and_intro(z && v, S.parameter_tail(tail, ts, t, B.GameLeg(p)),
    D.and_intro(z, v, zero, first), F.tail_complete(tail, ts, t, B.GameLeg(p), rest)))

def remap_recovered(+p: T.RectPair, +inv: T.Rat, +x: T.Point, +tail: List<&2, T.Point>,
    recovered: L.Recovered(tail, B.interval_line(p, inv), L.extent_axis(B.interval_line(p, inv), x))) ->
    Exists(List<&2, T.Rat>, ts =>
      F.ParameterTail(tail, ts, L.param(B.interval_line(p, inv), L.extent_axis(B.interval_line(p, inv), x)), B.GameLeg(p))):
  (+ts, done) = recovered
  +l = B.interval_line(p, inv)
  (ts, Y.change_legs(tail, ts, B.IntervalLeg(p), B.GameLeg(p), L.param(l, L.extent_axis(l, x)), done, B.both_semantic_leg(p)))

def use_start(+p: T.RectPair, +inv: T.Rat, +x: T.Point, +tail: List<&2, T.Point>, 
    anchors: Pair({A.point_equal(x, I.start(p)) == True{} : Bool}, {A.point_equal(x, I.start(p)) == True{} : Bool}),
    terminal: L.Terminal(tail, B.interval_line(p, inv), L.extent_axis(B.interval_line(p, inv), x)),
    forward: L.Direction(B.interval_line(p, inv), L.lo(B.interval_line(p, inv)), L.extent_axis(B.interval_line(p, inv), x)),
    chain: L.Scan(tail, B.interval_line(p, inv), L.extent_axis(B.interval_line(p, inv), x)),
    primary: L.Certificate(B.interval_line(p, inv)), inv_zero: {L.CertInv(B.interval_line(p, inv)) == True{} : Bool}) ->
    B.OrderedPoints(p, x <> tail):
  (numeric, logic) = anchors
  +l = B.interval_line(p, inv)
  prepend_ordered(p, x, tail, L.param(l, L.extent_axis(l, x)),
    param_zero_from(l, x, numeric, X.copies_true(L.CertInv(l), inv_zero)),
    B.FirstProjected(p, x, logic),
    remap_recovered(p, inv, x, tail, L.parameter_tail(tail, l, L.extent_axis(l, x), forward, chain, terminal, primary)))

def uncons_scan(+p: T.RectPair, +inv: T.Rat, +x: T.Point, +tail: List<&2, T.Point>,
    anchor: {A.point_equal(x, I.start(p)) == True{} : Bool},
    terminal: L.Terminal(tail, B.interval_line(p, inv), L.extent_axis(B.interval_line(p, inv), x)),
    accepts: L.Scan(x <> tail, B.interval_line(p, inv), L.lo(B.interval_line(p, inv))),
    certs: Pair(L.Certificate(B.interval_line(p, inv)), L.Certificate(B.interval_line(p, inv)))) ->
    B.OrderedPoints(p, x <> tail):
  T.Point{_, _, _} = x
  (_, (_, (first, chain))) = accepts
  (dispatch, (_, (_, (inv_pos, _)))) = certs
  use_start(p, inv, x, tail, X.copies_true(A.point_equal(x, I.start(p)), anchor), terminal, first, chain, dispatch, inv_pos)

def start_and_end(+p: T.RectPair, +inv: T.Rat, +x: T.Point, +y: T.Point, +tail: List<&2, T.Point>,
    bits: Pair({A.point_equal(x, I.start(p)) == True{} : Bool}, {I.has_last(tail, y, I.destination(p)) == True{} : Bool}),
    accepts: L.Scan(x <> y <> tail, B.interval_line(p, inv), L.lo(B.interval_line(p, inv))),
    cert: L.Certificate(B.interval_line(p, inv))) ->
    B.OrderedPoints(p, x <> y <> tail):
  (first, last) = bits
  +l = B.interval_line(p, inv)
  uncons_scan(p, inv, x, y <> tail, first, U.checked_last(tail, L.axis(l), y, I.destination(p), last),
    accepts, L.copy_cert(l, cert))

def checked_vertices(ps: List<&2, T.Point>, +p: T.RectPair, +inv: T.Rat,
    ends: {I.has_terminals(ps, I.start(p), I.destination(p)) == True{} : Bool},
    accepts: L.Scan(ps, B.interval_line(p, inv), L.lo(B.interval_line(p, inv))),
    cert: L.Certificate(B.interval_line(p, inv))) -> B.OrderedPoints(p, ps):
  match ps:
    case Nil{}:
      Empty.absurd(B.OrderedPoints(p, []), N.false_not_true(ends))
    case Con{+x, Nil{}}:
      Empty.absurd(B.OrderedPoints(p, [x]), N.false_not_true(ends))
    case Con{+x, Con{+y, +tail}}:
      start_and_end(p, inv, x, y, tail,
        D.and_sound(A.point_equal(x, I.start(p)), I.has_last(tail, y, I.destination(p)), ends),
        accepts, cert)

def use_inverse(+p: T.RectPair, +r: T.Route,
    solved: Rv.Inverse(Q.Offset(L.up(B.interval_line(p, A.nat(0n))),
      L.lo(B.interval_line(p, A.nat(0n))), L.hi(B.interval_line(p, A.nat(0n))))),
    same_height: R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p))),
    cross: R.Same(O.across(O.axis(I.start(p), I.destination(p)), I.destination(p)),
                 O.across(O.axis(I.start(p), I.destination(p)), I.start(p))),
    pass: {O.check_gate(T.PairReady{p, r}) == True{} : Bool}, ends: B.RouteTerminals(p, r)) ->
    C.OrderedAffine(p, r):
  (+inv, (inv0, one)) = solved
  +l = B.interval_line(p, inv)
  +ps = B.vertices(r)
  B.from_ordered_points(p, r, checked_vertices(ps, p, inv, ends,
    V.scan_sound(ps, L.axis(l), L.up(l), L.height(l), L.across(l), L.lo(l),
      Equal.trans(Bool, B.ScanFlag(ps, l), O.check_gate(T.PairReady{p, r}), True{},
        Equal.sym(Bool, O.check_gate(T.PairReady{p, r}), B.ScanFlag(ps, l), B.scanned_form(p, r, inv)), pass)),
    L.make_cert(l, same_height, cross, inv0, one)))

def same_height_projection(a: T.Point, b: T.Point, same: Z.HeightSame(a, b)) ->
    R.Same(X.y_coord(b), X.y_coord(a)):
  T.Point{_, _, _} = a
  T.Point{_, _, _} = b
  same

def gate_forward(+p: T.RectPair, +r: T.Route, shape: K.AxisFacts(I.start(p), I.destination(p)),
    yes: {O.check_gate(T.PairReady{p, r}) == True{} : Bool}, eligible_route: B.RouteTerminals(p, r)) ->
    C.OrderedAffine(p, r):
  (h, (c, separated)) = shape
  +l = B.interval_line(p, A.nat(0n))
  use_inverse(p, r, K.inverse_for_axis(L.up(l), L.lo(l), L.hi(l), B.line_order(p, A.nat(0n)), separated),
    same_height_projection(I.start(p), I.destination(p), h), c, yes, eligible_route)

def scan_to_ordered(+p: T.RectPair, +r: T.Route, valid: {S.valid_pair(p) == True{} : Bool},
    admitted_route: B.RouteTerminals(p, r), yes: {O.check_gate(T.PairReady{p, r}) == True{} : Bool}) ->
    C.OrderedAffine(p, r):
  gate_forward(p, r, B.facts_for_pair(p, valid), yes, admitted_route)
