import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_canonical_law.bend as C
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as H
import ./proof_support_identity.bend as D
import ./proof_canonical_orientation.bend as Z
import ./proof_canonical_centres.bend as X
import ./proof_canonical_scan.bend as V
import ./proof_canonical_parameters.bend as F
import ./proof_canonical_parameterize.bend as L
import ./proof_canonical_route_context.bend as B
import ./proof_canonical_change_legs.bend as Y
import ./proof_canonical_admitted_axis.bend as K
import ./proof_canonical_affine_points.bend as Aft
import ./proof_canonical_scan_from_parameters.bend as U
import ./proof_canonical_scan_to_ordered.bend as W

def attach_tail(+p: T.RectPair, +x: T.Point, +tail: List<&2, T.Point>, +ts: List<&2, T.Rat>, +t: T.Rat,
    hh: R.Same(X.y_coord(x), L.height(B.interval_line(p, A.nat(0n)))),
    cc: R.Same(O.across(L.axis(B.interval_line(p, A.nat(0n))), x), L.across(B.interval_line(p, A.nat(0n)))),
    alongs: Pair(R.Same(L.extent_axis(B.interval_line(p, A.nat(0n)), x), L.lo(B.interval_line(p, A.nat(0n)))),
                 R.Same(L.extent_axis(B.interval_line(p, A.nat(0n)), x), L.lo(B.interval_line(p, A.nat(0n))))),
    zero: R.Same(t, A.nat(0n)), forward: {U.DirectedEnds(B.interval_line(p, A.nat(0n))) == True{} : Bool},
    line_cert: U.LineCert(B.interval_line(p, A.nat(0n))),
    later: F.ParameterTail(tail, ts, t, B.IntervalLeg(p))) ->
    L.Scan(x <> tail, B.interval_line(p, A.nat(0n)), L.lo(B.interval_line(p, A.nat(0n)))):
  T.Point{_, _, _} = x
  (first, next) = alongs
  +l = B.interval_line(p, A.nat(0n))
  +x0 = L.extent_axis(l, x)
  +lo = L.lo(l)
  (hh, (cc, (L.subst_direction(L.up(l), lo, lo, lo, x0, P.same_refl(lo), H.same_sym(x0, lo, first),
      Z.direction_refl(lo, L.up(l))),
    U.from_tail(tail, ts, l, x0, t, line_cert,
      H.same_trans(x0, lo, U.OnAxis(l, t), next,
        H.same_sym(U.OnAxis(l, t), lo, U.zero_parameter(l, t, zero, forward))), later))))

def started_scan(+p: T.RectPair, +x: T.Point, +tail: List<&2, T.Point>, +ts: List<&2, T.Rat>, +t: T.Rat,
    first: Aft.LineAt(x, L.axis(B.interval_line(p, A.nat(0n))), L.height(B.interval_line(p, A.nat(0n))),
      L.across(B.interval_line(p, A.nat(0n))), L.lo(B.interval_line(p, A.nat(0n)))),
    zero: {A.eq(t, A.nat(0n)) == True{} : Bool},
    certificates: Pair(U.LineCert(B.interval_line(p, A.nat(0n))), U.LineCert(B.interval_line(p, A.nat(0n)))),
    later: F.ParameterTail(tail, ts, t, B.GameLeg(p))) ->
    L.Scan(x <> tail, B.interval_line(p, A.nat(0n)), L.lo(B.interval_line(p, A.nat(0n)))):
  (h, (c, along)) = first
  ((_, (_, forward)), line_cert) = certificates
  +l = B.interval_line(p, A.nat(0n))
  attach_tail(p, x, tail, ts, t, h, c, U.copy_same(L.extent_axis(l, x), L.lo(l), along),
    P.eq_sound(t, A.nat(0n), zero), forward, line_cert,
    Y.change_legs(tail, ts, B.GameLeg(p), B.IntervalLeg(p), t, later, B.both_interval_leg(p)))

def start_scan_with_bits(+p: T.RectPair, +x: T.Point, +tail: List<&2, T.Point>, +ts: List<&2, T.Rat>, +t: T.Rat,
    actual: Pair({A.eq(t, A.nat(0n)) == True{} : Bool}, Pair({A.point_equal(x, S.first_centre(p)) == True{} : Bool},
       {S.parameter_tail(tail, ts, t, B.GameLeg(p)) == True{} : Bool})),
    valid: {S.valid_pair(p) == True{} : Bool},
    cert: U.LineCert(B.interval_line(p, A.nat(0n)))) -> {B.ScanFlag(x <> tail, B.interval_line(p, A.nat(0n))) == True{} : Bool}:
  (zero, (first, rest)) = actual
  +l = B.interval_line(p, A.nat(0n))
  V.scan_complete(x <> tail, L.axis(l), L.up(l), L.height(l), L.across(l), L.lo(l),
    started_scan(p, x, tail, ts, t, Aft.point_to_line(L.axis(l), x, I.start(p), B.FirstToInterval(p, x, first)), zero,
      U.copy_line(l, cert), F.tail_sound(tail, ts, t, B.GameLeg(p), rest)))

def exact_scan(ps: List<&2, T.Point>, ts: List<&2, T.Rat>, +p: T.RectPair,
    yes: {B.OrderedProgram(p, ps, ts) == True{} : Bool}, valid: {S.valid_pair(p) == True{} : Bool},
    cert: U.LineCert(B.interval_line(p, A.nat(0n)))) -> {B.ScanFlag(ps, B.interval_line(p, A.nat(0n))) == True{} : Bool}:
  match ps ts:
    case Nil{} Nil{}:
      Empty.absurd({B.ScanFlag([], B.interval_line(p, A.nat(0n))) == True{} : Bool}, N.false_not_true(yes))
    case Nil{} Con{_, _}:
      Empty.absurd({B.ScanFlag([], B.interval_line(p, A.nat(0n))) == True{} : Bool}, N.false_not_true(yes))
    case Con{x, rest} Nil{}:
      Empty.absurd({B.ScanFlag(x <> rest, B.interval_line(p, A.nat(0n))) == True{} : Bool}, N.false_not_true(yes))
    case Con{+x, +rest} Con{+t, +more}:
      start_scan_with_bits(p, x, rest, more, t, D.and3_sound(A.eq(t, A.nat(0n)),
         A.point_equal(x, S.first_centre(p)), S.parameter_tail(rest, more, t, B.GameLeg(p)), yes), valid, cert)

def certified_line(+p: T.RectPair, evidence: K.AxisFacts(I.start(p), I.destination(p))) -> U.LineCert(B.interval_line(p, A.nat(0n))):
  (height, (cross, _)) = evidence
  +l = B.interval_line(p, A.nat(0n))
  U.certify_line(l, (W.same_height_projection(I.start(p), I.destination(p), height), cross), B.line_order(p, A.nat(0n)))

def from_ordered_points(+p: T.RectPair, +r: T.Route, valid: {S.valid_pair(p) == True{} : Bool},
    cert: U.LineCert(B.interval_line(p, A.nat(0n))), proof: B.OrderedPoints(p, B.vertices(r))) ->
    {O.check_gate(T.PairReady{p, r}) == True{} : Bool}:
  (ts, good) = proof
  Equal.trans(Bool, O.check_gate(T.PairReady{p, r}), B.ScanFlag(B.vertices(r), B.interval_line(p, A.nat(0n))), True{},
    B.scanned_form(p, r, A.nat(0n)), exact_scan(B.vertices(r), ts, p, good, valid, cert))

def check_both(+p: T.RectPair, +r: T.Route, flags: Pair({S.valid_pair(p) == True{} : Bool}, {S.valid_pair(p) == True{} : Bool}),
    ordered: C.OrderedAffine(p, r)) -> {O.check_gate(T.PairReady{p, r}) == True{} : Bool}:
  (valid, geometry) = flags
  from_ordered_points(p, r, valid, certified_line(p, B.facts_for_pair(p, geometry)), B.to_ordered_points(p, r, ordered))

def ordered_to_scan(+p: T.RectPair, +r: T.Route, valid: {S.valid_pair(p) == True{} : Bool}, witness: C.OrderedAffine(p, r)) ->
    {O.check_gate(T.PairReady{p, r}) == True{} : Bool}:
  check_both(p, r, X.copies_true(S.valid_pair(p), valid), witness)
