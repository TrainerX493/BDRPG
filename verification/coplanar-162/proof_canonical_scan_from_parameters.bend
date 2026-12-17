import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_order.bend as H
import ./proof_support_primitives.bend as P
import ./proof_canonical_parameters.bend as F
import ./proof_canonical_centres.bend as X
import ./proof_canonical_scan.bend as V
import ./proof_canonical_scalar_order.bend as D
import ./proof_canonical_extent.bend as E
import ./proof_canonical_parameterize.bend as L
import ./proof_canonical_affine_points.bend as B
import ./proof_support_blend_ends.bend as K

def OnAxis(+l: L.Line, t: T.Rat) -> T.Rat:
  B.AlongBlend(L.axis(l), L.start(l), L.end(l), t)

def DirectedEnds(+l: L.Line) -> Bool:
  O.directed(L.up(l), L.lo(l), L.hi(l))

def LineCert(-l: L.Line) -> Type:
  Pair({L.CertHeight(l) == True{} : Bool},
    Pair({L.CertCross(l) == True{} : Bool}, {DirectedEnds(l) == True{} : Bool}))

def certify_line(+l: L.Line, fixed: B.FlatAt(L.end(l), L.axis(l), L.height(l), L.across(l)),
    order: L.Direction(l, L.lo(l), L.hi(l))) -> LineCert(l):

  (h, c) = fixed
  (P.eq_complete(X.y_coord(L.end(l)), L.height(l), h),
    (P.eq_complete(O.across(L.axis(l), L.end(l)), L.across(l), c),
     V.direction_complete(L.up(l), L.lo(l), L.hi(l), order)))

def two_lines(-l: L.Line,
    hs: Pair({L.CertHeight(l) == True{} : Bool}, {L.CertHeight(l) == True{} : Bool}),
    cs: Pair({L.CertCross(l) == True{} : Bool}, {L.CertCross(l) == True{} : Bool}),
    ds: Pair({DirectedEnds(l) == True{} : Bool}, {DirectedEnds(l) == True{} : Bool})) -> Pair(LineCert(l), LineCert(l)):
  (h, i) = hs
  (c, d) = cs
  (e, f) = ds
  ((h, (c, e)), (i, (d, f)))

def copy_line(+l: L.Line, cert: LineCert(l)) -> Pair(LineCert(l), LineCert(l)):
  (h, (c, d)) = cert
  two_lines(l, X.copies_true(L.CertHeight(l), h), X.copies_true(L.CertCross(l), c), X.copies_true(DirectedEnds(l), d))

def reflected_same(+a: T.Rat, +b: T.Rat, truths: Pair({A.eq(a, b) == True{} : Bool}, {A.eq(a, b) == True{} : Bool})) ->
    Pair(R.Same(a, b), R.Same(a, b)):
  (c, d) = truths
  (P.eq_sound(a, b, c), P.eq_sound(a, b, d))

def copy_same(+a: T.Rat, +b: T.Rat, same: R.Same(a, b)) -> Pair(R.Same(a, b), R.Same(a, b)):
  reflected_same(a, b, X.copies_true(A.eq(a, b), P.eq_complete(a, b, same)))

def blend_directed(+l: L.Line, +t: T.Rat, +u: T.Rat, step: R.AtMost(t, u), yes: {DirectedEnds(l) == True{} : Bool}) ->
    L.Direction(l, OnAxis(l, t), OnAxis(l, u)):
  D.blend_oriented(L.up(l), L.lo(l), L.hi(l), t, u,
    V.direction_sound(L.up(l), L.lo(l), L.hi(l), yes), step)

def both_directions(d: Bool, +a: T.Rat, +b: T.Rat, ab: V.Direction(a, b, d), ba: V.Direction(b, a, d)) ->
    R.Same(a, b):
  match d:
    case True{}:
      H.le_antisym(a, b, ab, ba)
    case False{}:
      H.le_antisym(a, b, ba, ab)

def same_at_parameters(+l: L.Line, +t: T.Rat, +u: T.Rat, 
    orders: Pair(R.AtMost(t, u), R.AtMost(u, t)),
    dirs: Pair({DirectedEnds(l) == True{} : Bool}, {DirectedEnds(l) == True{} : Bool})) ->
    R.Same(OnAxis(l, t), OnAxis(l, u)):
  (tu, ut) = orders
  (d1, d2) = dirs
  both_directions(L.up(l), OnAxis(l, t), OnAxis(l, u), blend_directed(l, t, u, tu, d1), blend_directed(l, u, t, ut, d2))

def zero_parameter(+l: L.Line, +t: T.Rat, same: R.Same(t, A.nat(0n)), direction: {DirectedEnds(l) == True{} : Bool}) ->
    R.Same(OnAxis(l, t), L.lo(l)):
  H.same_trans(OnAxis(l, t), OnAxis(l, A.nat(0n)), L.lo(l),
    same_at_parameters(l, t, A.nat(0n), H.same_orders(t, A.nat(0n), same), X.copies_true(DirectedEnds(l), direction)),
    H.same_sym(L.lo(l), OnAxis(l, A.nat(0n)), K.endpoint_zero(L.lo(l), L.hi(l))))

def complete_tail(+rest: List<&2, T.Point>, +l: L.Line, +p: T.Point, +prev: T.Rat, +t: T.Rat, +u: T.Rat,
    fixed: B.FlatAt(p, L.axis(l), L.height(l), L.across(l)),
    same_prev: R.Same(prev, OnAxis(l, t)),
    next: Pair(R.Same(L.extent_axis(l, p), OnAxis(l, u)), R.Same(L.extent_axis(l, p), OnAxis(l, u))),
    in_order: L.Direction(l, OnAxis(l, t), OnAxis(l, u)),
    rest_step: R.Same(L.extent_axis(l, p), OnAxis(l, u)) -> L.Scan(rest, l, L.extent_axis(l, p))) ->
    L.Scan(p <> rest, l, prev):
  T.Point{_, _, _} = p
  (h, c) = fixed
  (next_first, next_last) = next
  (h, (c, (L.subst_direction(L.up(l), OnAxis(l, t), OnAxis(l, u), prev, L.extent_axis(l, p), same_prev,
      H.same_sym(L.extent_axis(l, p), OnAxis(l, u), next_first), in_order), rest_step(next_last))))

def with_point_line(+rest: List<&2, T.Point>, +l: L.Line, +p: T.Point, +prev: T.Rat, +t: T.Rat, +u: T.Rat,
    point: B.LineAt(p, L.axis(l), L.height(l), L.across(l), OnAxis(l, u)),
    previous: R.Same(prev, OnAxis(l, t)), in_order: L.Direction(l, OnAxis(l, t), OnAxis(l, u)),
    rest_step: R.Same(L.extent_axis(l, p), OnAxis(l, u)) -> L.Scan(rest, l, L.extent_axis(l, p))) ->
    L.Scan(p <> rest, l, prev):
  (h, (c, along)) = point
  complete_tail(rest, l, p, prev, t, u, (h, c), previous,
    copy_same(L.extent_axis(l, p), OnAxis(l, u), along), in_order, rest_step)

def with_line_cert(+rest: List<&2, T.Point>, +l: L.Line, +p: T.Point, +prev: T.Rat, +t: T.Rat, +u: T.Rat,
    current: LineCert(l), bounded: F.UnitRange(u), order: R.AtMost(t, u),
    coincides: R.SamePoint(p, S.affine(L.leg(l), u)), prev_same: R.Same(prev, OnAxis(l, t)),
    rest_step: R.Same(L.extent_axis(l, p), OnAxis(l, u)) -> L.Scan(rest, l, L.extent_axis(l, p))) ->
    L.Scan(p <> rest, l, prev):
  (h, (c, directed)) = current
  with_point_line(rest, l, p, prev, t, u,
    B.locate_affine_point(p, L.axis(l), L.start(l), L.end(l), u,
      (P.eq_sound(X.y_coord(L.end(l)), L.height(l), h),
        P.eq_sound(O.across(L.axis(l), L.end(l)), L.across(l), c)),
      F.unit_complete(u, bounded), coincides),
    prev_same, blend_directed(l, t, u, order, directed), rest_step)

def step_certified(+ps: List<&2, T.Point>, +ts: List<&2, T.Rat>, +l: L.Line, +p: T.Point, +prev: T.Rat,
    +t: T.Rat, +u: T.Rat, proof: F.ParameterTail(p <> ps, u <> ts, t, L.leg(l)),
    certs: Pair(LineCert(l), LineCert(l)), prev_same: R.Same(prev, OnAxis(l, t)),
    recurse: LineCert(l) -> R.Same(L.extent_axis(l, p), OnAxis(l, u)) ->
      F.ParameterTail(ps, ts, u, L.leg(l)) -> L.Scan(ps, l, L.extent_axis(l, p))) ->
    L.Scan(p <> ps, l, prev):
  (bound, (ordered, (coincides, rest))) = proof
  (current, future) = certs
  with_line_cert(ps, l, p, prev, t, u, current, bound, ordered, coincides, prev_same,
    next => recurse(future, next, rest))

def from_tail(ps: List<&2, T.Point>, ts: List<&2, T.Rat>, +l: L.Line, +prev: T.Rat, +t: T.Rat,
    cert: LineCert(l), prev_same: R.Same(prev, OnAxis(l, t)),
    proof: F.ParameterTail(ps, ts, t, L.leg(l))) -> L.Scan(ps, l, prev):
  match ps ts:
    case Nil{} Nil{}:
      Unit{}
    case Nil{} Con{_, _}:
      Empty.absurd(L.Scan([], l, prev), proof)
    case Con{+p, +rest} Con{+u, +more}:
      step_certified(rest, more, l, p, prev, t, u, proof, copy_line(l, cert), prev_same,
        next => check => after => from_tail(rest, more, l, L.extent_axis(l, p), u, next, check, after))
    case Con{+p, +rest} Nil{}:
      Empty.absurd(L.Scan(p <> rest, l, prev), proof)
