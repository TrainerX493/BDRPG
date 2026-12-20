import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./proof_support_order.bend as O
import ./proof_support_primitives.bend as P
import ./proof_support_sum_order.bend as U
import ./proof_support_convex_order.bend as V
import ./proof_support_adequacy.bend as Q
import ./proof_support_route_endpoints.bend as E
import ./proof_support_route_lifting.bend as L
import ./proof_support_bounds_transport.bend as C
import ./proof_canonical_affine_operations.bend as J

def UnitParameter(-t: T.Rat) -> Type:
  {S.unit_parameter(t) == True{} : Bool}

def unit_three(-t: T.Rat, e: UnitParameter(t)) -> Pair(UnitParameter(t), Pair(UnitParameter(t), UnitParameter(t))):
  %Equal.sym(Bool, S.unit_parameter(t), True{}, e) :
    Pair({_ == True{} : Bool}, Pair({_ == True{} : Bool}, {_ == True{} : Bool}))
  ({==}, ({==}, {==}))

def equal_mulpair(+t: T.Rat, +a: T.Rat, +b: T.Rat, compare: Pair(R.AtMost(a, b), R.AtMost(b, a)),
    sign: Pair(R.AtMost(A.nat(0n), t), R.AtMost(A.nat(0n), t))) -> R.Same(A.times(t, a), A.times(t, b)):
  (ab, ba) = compare
  (zt0, zt1) = sign
  O.le_antisym(A.times(t, a), A.times(t, b), V.multiplied_order_left(a, b, t, ab, zt0),
    V.multiplied_order_left(b, a, t, ba, zt1))

def equal_mul_left(+t: T.Rat, +a: T.Rat, +b: T.Rat, same: R.Same(a, b), nonnegative: R.AtMost(A.nat(0n), t)) ->
    R.Same(A.times(t, a), A.times(t, b)):
  equal_mulpair(t, a, b, O.same_orders(a, b, same), Q.duplicate_cross(R.cleared_pair(A.nat(0n), t), nonnegative))

def collapse_product(+t: T.Rat, +a: T.Rat, nonnegative: R.AtMost(A.nat(0n), t)) ->
    R.Same(A.times(t, A.minus(a, a)), A.nat(0n)):
  O.same_trans(A.times(t, A.minus(a, a)), A.times(t, A.nat(0n)), A.nat(0n),
    equal_mul_left(t, A.minus(a, a), A.nat(0n), J.subtract_self(a), nonnegative), J.zero_product(t))

def constant_with_nonnegative(+a: T.Rat, +t: T.Rat, nonnegative: R.AtMost(A.nat(0n), t)) ->
    R.Same(S.blend(t, a, a), a):
  O.same_trans(S.blend(t, a, a), A.plus(a, A.times(t, A.minus(a, a))), a,
    J.affine_from_start(a, a, t),
    O.same_trans(A.plus(a, A.times(t, A.minus(a, a))), A.plus(a, A.nat(0n)), a,
      U.added_equal(a, a, A.times(t, A.minus(a, a)), A.nat(0n), P.same_refl(a), collapse_product(t, a, nonnegative)),
      J.add_zero_exact(a)))

def constant_blend(a: T.Rat, +t: T.Rat, unit: UnitParameter(t)) -> R.Same(S.blend(t, a, a), a):
  constant_with_nonnegative(a, t, Pair.snd(R.AtMost(A.nat(0n), V.remainder(t)), R.AtMost(A.nat(0n), t),
    V.nonnegative_weights(t, unit)))

def blend_equal_branch(+a: T.Rat, +b: T.Rat, +t: T.Rat, order: Pair(R.AtMost(a, b), R.AtMost(b, a)),
    units: Pair(UnitParameter(t), Pair(UnitParameter(t), UnitParameter(t)))) ->
    R.Same(S.blend(t, a, b), a):
  (ab, ba) = order
  (forward, (back, constant)) = units
  O.same_trans(S.blend(t, a, b), S.blend(t, a, a), a,
    O.le_antisym(S.blend(t, a, b), S.blend(t, a, a),
      V.blend_order(t, a, b, a, a, O.le_refl(a), ba, forward),
      V.blend_order(t, a, a, a, b, O.le_refl(a), ab, back)),
    constant_blend(a, t, constant))

def blend_equal_ends(+a: T.Rat, +b: T.Rat, +t: T.Rat, same: R.Same(a, b), unit: UnitParameter(t)) ->
    R.Same(S.blend(t, a, b), a):
  blend_equal_branch(a, b, t, O.same_orders(a, b, same), unit_three(t, unit))

def interval_with_units(+t: T.Rat, a: T.Rat, b: T.Rat, +lo: T.Rat, +hi: T.Rat,
    units: Pair(UnitParameter(t), Pair(UnitParameter(t), UnitParameter(t))),
    ar: C.Range(lo, a, hi), br: C.Range(lo, b, hi)) -> C.Range(lo, S.blend(t, a, b), hi):
  (blend, (left, right)) = units
  V.convex_interval_given(t, a, b, lo, hi, blend,
    O.same_sym(S.blend(t, lo, lo), lo, constant_blend(lo, t, left)), constant_blend(hi, t, right),
    ar, br)

def convex_interval(+t: T.Rat, a: T.Rat, b: T.Rat, lo: T.Rat, hi: T.Rat, unit: UnitParameter(t),
    ar: C.Range(lo, a, hi), br: C.Range(lo, b, hi)) -> C.Range(lo, S.blend(t, a, b), hi):
  interval_with_units(t, a, b, lo, hi, unit_three(t, unit), ar, br)

def interval_same(+h: T.Rat, +x: T.Rat, same: R.Same(h, x)) -> C.Range(h, x, h):
  O.same_orders(h, x, same)

def squeeze(+a: T.Rat, +b: T.Rat, range: C.Range(a, b, a)) -> R.Same(a, b):
  (left, right) = range
  O.le_antisym(a, b, left, right)

def convex_constant_axis(+t: T.Rat, +a: T.Rat, +b: T.Rat, +h: T.Rat, unit: UnitParameter(t),
    left: R.Same(h, a), right: R.Same(h, b)) -> R.Same(h, S.blend(t, a, b)):
  squeeze(h, S.blend(t, a, b), convex_interval(t, a, b, h, h, unit, interval_same(h, a, left), interval_same(h, b, right)))

def convex_bounds_parts(b: I.Bounds, a: T.Point, c: T.Point, +t: T.Rat,
    units: Pair(UnitParameter(t), Pair(UnitParameter(t), UnitParameter(t))),
    left: C.Meaning(b, a), right: C.Meaning(b, c)) -> C.Meaning(b, S.affine(T.Leg{a, c}, t)):
  I.Bounds{x0, x1, z0, z1, h} = b
  T.Point{ax, ay, az} = a
  T.Point{cx, cy, cz} = c
  (ux, (uy, uz)) = units
  (lh, (lx, lz)) = left
  (rh, (rx, rz)) = right
  (convex_constant_axis(t, ay, cy, h, uy, lh, rh),
   (convex_interval(t, ax, cx, x0, x1, ux, lx, rx),
    convex_interval(t, az, cz, z0, z1, uz, lz, rz)))

def convex_bounds_inside(+b: I.Bounds, +l: T.Leg, +t: T.Rat, unit: UnitParameter(t),
    left: {I.in_bounds(b, E.from(l)) == True{} : Bool}, right: {I.in_bounds(b, E.to(l)) == True{} : Bool}) ->
    {I.in_bounds(b, S.affine(l, t)) == True{} : Bool}:
  T.Leg{+a, +c} = l
  C.bounds_complete(b, S.affine(l, t), convex_bounds_parts(b, a, c, t, unit_three(t, unit),
    C.bounds_sound(b, a, left), C.bounds_sound(b, c, right)))

def convex_bounds_leg(b: I.Bounds, l: T.Leg, t: T.Rat, unit: UnitParameter(t), good: E.EndsPass(b, l)) ->
    {I.in_bounds(b, S.affine(l, t)) == True{} : Bool}:
  (left, right) = good
  convex_bounds_inside(b, l, t, unit, left, right)

def convex_bounds(b: I.Bounds) -> L.ConvexBounds(b):
  l => t => unit => good => convex_bounds_leg(b, l, t, unit, good)
