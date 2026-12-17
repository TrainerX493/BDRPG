import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_order.bend as O
import ./proof_support_ops.bend as G
import ./proof_support_int_project.bend as Z
import ./proof_support_identity.bend as H
import ./proof_support_primitives.bend as P
import ./proof_support_product_order.bend as M
import ./proof_support_sum_order.bend as U
import ./proof_support_bounds_transport.bend as C

def remainder(t: T.Rat) -> T.Rat:
  A.minus(A.nat(1n), t)

def normalized_remainder(t: T.Rat) -> T.Rat:
  T.Frac{p, n, +d} = t
  T.Frac{Nat.add(1n+d, n), p, d}

def rem_den(+d: Nat) -> {Nat.sub(Nat.mul(1n, 1n+d), 1n) == d : Nat}:
  %Equal.sym(Nat, Nat.add(1n+d, 0n), 1n+d, N.add_zero(1n+d)) : {Nat.sub(_, 1n) == d : Nat}
  G.sub_zero(d)

def clean_credit(+n: Nat, +d: Nat) ->
    {Nat.add(Nat.add(1n+d, 0n), Nat.mul(n, 1n)) == Nat.add(1n+d, n) : Nat}:
  %Equal.sym(Nat, Nat.add(1n+d, 0n), 1n+d, N.add_zero(1n+d)) : {Nat.add(_, Nat.mul(n, 1n)) == Nat.add(1n+d, n) : Nat}
  Equal.cong(Nat, Nat, y => Nat.add(1n+d, y), Nat.mul(n, 1n), n, Z.mul_one(n))

def remainder_exact(+t: T.Rat) -> {remainder(t) == normalized_remainder(t) : T.Rat}:
  T.Frac{+p, +n, +d} = t
  %Equal.sym(T.Rat, A.plus(A.nat(1n), T.Frac{n, p, d}), G.add_shape(A.nat(1n), T.Frac{n, p, d}, 1n, 1n+d),
      G.add_shape_exact(A.nat(1n), T.Frac{n, p, d})) : {_ == normalized_remainder(t) : T.Rat}
  %Equal.sym(Nat, Nat.sub(Nat.mul(1n, 1n+d), 1n), d, rem_den(d)) :
    {T.Frac{Nat.add(Nat.add(1n+d, 0n), Nat.mul(n, 1n)), Nat.mul(p, 1n), _} == normalized_remainder(t) : T.Rat}
  Z.frac_cong(Nat.add(Nat.add(1n+d, 0n), Nat.mul(n, 1n)), Nat.mul(p, 1n), Nat.add(1n+d, n), p, d,
    clean_credit(n, d), Z.mul_one(p))

def credit_to_unit(+p: Nat, d: Nat) -> {Nat.add(Nat.add(p, 0n), Nat.mul(1n+d, 0n)) == p : Nat}:
  %Equal.sym(Nat, Nat.mul(1n+d, 0n), 0n, N.mul_zero(1n+d)) : {Nat.add(Nat.add(p, 0n), _) == p : Nat}
  Equal.trans(Nat, Nat.add(Nat.add(p, 0n), 0n), Nat.add(p, 0n), p, N.add_zero(Nat.add(p, 0n)), N.add_zero(p))

def debit_to_unit(+n: Nat, +d: Nat) -> {Nat.add(Nat.add(n, 0n), Nat.mul(1n+d, 1n)) == Nat.add(1n+d, n) : Nat}:
  %Equal.sym(Nat, Nat.add(n, 0n), n, N.add_zero(n)) : {Nat.add(_, Nat.mul(1n+d, 1n)) == Nat.add(1n+d, n) : Nat}
  %Equal.sym(Nat, Nat.mul(1n+d, 1n), 1n+d, Z.mul_one(1n+d)) : {Nat.add(n, _) == Nat.add(1n+d, n) : Nat}
  N.add_comm(n, 1n+d)

def remainder_cross(+t: T.Rat) -> {R.cleared_pair(A.nat(0n), remainder(t)) == R.cleared_pair(t, A.nat(1n)) : R.SpecCrossSums}:
  T.Frac{+p, +n, +d} = t
  %Equal.sym(T.Rat, remainder(t), normalized_remainder(t), remainder_exact(t)) :
    {R.cleared_pair(A.nat(0n), _) == R.cleared_pair(t, A.nat(1n)) : R.SpecCrossSums}
  O.cross_eq(Nat.add(Nat.mul(1n+d, 0n), Nat.add(p, 0n)),
    Nat.add(Nat.mul(1n+d, 0n), Nat.add(Nat.add(1n+d, n), 0n)),
    Nat.add(Nat.add(p, 0n), Nat.mul(1n+d, 0n)), Nat.add(Nat.add(n, 0n), Nat.mul(1n+d, 1n)),
    Equal.trans(Nat, Nat.add(Nat.mul(1n+d, 0n), Nat.add(p, 0n)), p, Nat.add(Nat.add(p, 0n), Nat.mul(1n+d, 0n)),
      M.drop_zero_term(1n+d, p),
      Equal.sym(Nat, Nat.add(Nat.add(p, 0n), Nat.mul(1n+d, 0n)), p, credit_to_unit(p, d))),
    Equal.trans(Nat, Nat.add(Nat.mul(1n+d, 0n), Nat.add(Nat.add(1n+d, n), 0n)), Nat.add(1n+d, n),
      Nat.add(Nat.add(n, 0n), Nat.mul(1n+d, 1n)), M.drop_zero_term(1n+d, Nat.add(1n+d, n)),
      Equal.sym(Nat, Nat.add(Nat.add(n, 0n), Nat.mul(1n+d, 1n)), Nat.add(1n+d, n), debit_to_unit(n, d))))

def complement_nonnegative(+t: T.Rat, upper: R.AtMost(t, A.nat(1n))) -> R.AtMost(A.nat(0n), remainder(t)):
  %Equal.sym(R.SpecCrossSums, R.cleared_pair(A.nat(0n), remainder(t)), R.cleared_pair(t, A.nat(1n)), remainder_cross(t)) :
    R.nonnegative_gap(_)
  upper

def weights_from_flags(+t: T.Rat,
    flags: Pair({A.le(A.nat(0n), t) == True{} : Bool}, {A.le(t, A.nat(1n)) == True{} : Bool})) ->
    Pair(R.AtMost(A.nat(0n), remainder(t)), R.AtMost(A.nat(0n), t)):
  (lo, hi) = flags
  (complement_nonnegative(t, P.le_sound(t, A.nat(1n), hi)), P.le_sound(A.nat(0n), t, lo))

def nonnegative_weights(+t: T.Rat, unit: {S.unit_parameter(t) == True{} : Bool}) ->
    Pair(R.AtMost(A.nat(0n), remainder(t)), R.AtMost(A.nat(0n), t)):
  weights_from_flags(t, H.and_sound(A.le(A.nat(0n), t), A.le(t, A.nat(1n)), unit))

def credit_swap(+p: Nat, +n: Nat, +q: Nat, +m: Nat) ->
    {Nat.add(Nat.mul(p, q), Nat.mul(n, m)) == Nat.add(Nat.mul(q, p), Nat.mul(m, n)) : Nat}:
  %N.mul_comm(p, q) : {Nat.add(Nat.mul(p, q), Nat.mul(n, m)) == Nat.add(_, Nat.mul(m, n)) : Nat}
  %N.mul_comm(n, m) : {Nat.add(Nat.mul(p, q), Nat.mul(n, m)) == Nat.add(Nat.mul(p, q), _) : Nat}
  {==}

def debit_swap(+p: Nat, +n: Nat, +q: Nat, +m: Nat) ->
    {Nat.add(Nat.mul(p, m), Nat.mul(n, q)) == Nat.add(Nat.mul(q, n), Nat.mul(m, p)) : Nat}:
  %N.mul_comm(n, q) : {Nat.add(Nat.mul(p, m), Nat.mul(n, q)) == Nat.add(_, Nat.mul(m, p)) : Nat}
  %N.mul_comm(p, m) : {Nat.add(Nat.mul(p, m), Nat.mul(n, q)) == Nat.add(Nat.mul(n, q), _) : Nat}
  N.add_comm(Nat.mul(p, m), Nat.mul(n, q))

def times_swap(+a: T.Rat, +b: T.Rat) -> {A.times(a, b) == A.times(b, a) : T.Rat}:
  T.Frac{+p, +n, +d} = a
  T.Frac{+q, +m, +e} = b
  %N.mul_comm(Nat.add(d, 1n), Nat.add(e, 1n)) :
    {A.times(a, b) == T.Frac{Nat.add(Nat.mul(q, p), Nat.mul(m, n)),
      Nat.add(Nat.mul(q, n), Nat.mul(m, p)), Nat.sub(_, 1n)} : T.Rat}
  Z.frac_cong(Nat.add(Nat.mul(p, q), Nat.mul(n, m)), Nat.add(Nat.mul(p, m), Nat.mul(n, q)),
    Nat.add(Nat.mul(q, p), Nat.mul(m, n)), Nat.add(Nat.mul(q, n), Nat.mul(m, p)),
    Nat.sub(Nat.mul(Nat.add(d, 1n), Nat.add(e, 1n)), 1n),
    credit_swap(p, n, q, m), debit_swap(p, n, q, m))

def multiplied_order_left(+a: T.Rat, +b: T.Rat, +t: T.Rat, ab: R.AtMost(a, b), nonnegative: R.AtMost(A.nat(0n), t)) ->
    R.AtMost(A.times(t, a), A.times(t, b)):
  %times_swap(a, t) : R.AtMost(_, A.times(t, b))
  %times_swap(b, t) : R.AtMost(A.times(a, t), _)
  M.multiplied_order(a, b, t, ab, nonnegative)

def blend_order_from_weights(+t: T.Rat, +a: T.Rat, +b: T.Rat, +c: T.Rat, +d: T.Rat, ac: R.AtMost(a, c), bd: R.AtMost(b, d),
    weights: Pair(R.AtMost(A.nat(0n), remainder(t)), R.AtMost(A.nat(0n), t))) -> R.AtMost(S.blend(t, a, b), S.blend(t, c, d)):
  (w0, w1) = weights
  U.added_order(A.times(remainder(t), a), A.times(remainder(t), c), A.times(t, b), A.times(t, d),
    multiplied_order_left(a, c, remainder(t), ac, w0), multiplied_order_left(b, d, t, bd, w1))

def blend_order(+t: T.Rat, a: T.Rat, b: T.Rat, c: T.Rat, d: T.Rat, ac: R.AtMost(a, c), bd: R.AtMost(b, d),
    unit: {S.unit_parameter(t) == True{} : Bool}) -> R.AtMost(S.blend(t, a, b), S.blend(t, c, d)):
  blend_order_from_weights(t, a, b, c, d, ac, bd, nonnegative_weights(t, unit))

def unit_twice(-t: T.Rat, unit: {S.unit_parameter(t) == True{} : Bool}) ->
    Pair({S.unit_parameter(t) == True{} : Bool}, {S.unit_parameter(t) == True{} : Bool}):
  %Equal.sym(Bool, S.unit_parameter(t), True{}, unit) : Pair({_ == True{} : Bool}, {_ == True{} : Bool})
  ({==}, {==})

def interval_lift_given(+t: T.Rat, +a: T.Rat, +b: T.Rat, +lo: T.Rat, +hi: T.Rat,
    u: Pair({S.unit_parameter(t) == True{} : Bool}, {S.unit_parameter(t) == True{} : Bool}),
    below: R.Same(lo, S.blend(t, lo, lo)), above: R.Same(S.blend(t, hi, hi), hi),
    ar: C.Range(lo, a, hi), br: C.Range(lo, b, hi)) -> C.Range(lo, S.blend(t, a, b), hi):
  (ul, uh) = u
  (al, ah) = ar
  (bl, bh) = br
  (O.le_trans(lo, S.blend(t, lo, lo), S.blend(t, a, b),
      Pair.fst(R.AtMost(lo, S.blend(t, lo, lo)), R.AtMost(S.blend(t, lo, lo), lo), O.same_orders(lo, S.blend(t, lo, lo), below)),
      blend_order(t, lo, lo, a, b, al, bl, ul)),
   O.le_trans(S.blend(t, a, b), S.blend(t, hi, hi), hi, blend_order(t, a, b, hi, hi, ah, bh, uh),
      Pair.fst(R.AtMost(S.blend(t, hi, hi), hi), R.AtMost(hi, S.blend(t, hi, hi)), O.same_orders(S.blend(t, hi, hi), hi, above))))

def convex_interval_given(+t: T.Rat, a: T.Rat, b: T.Rat, lo: T.Rat, hi: T.Rat,
    u: {S.unit_parameter(t) == True{} : Bool},
    below: R.Same(lo, S.blend(t, lo, lo)), above: R.Same(S.blend(t, hi, hi), hi),
    ar: C.Range(lo, a, hi), br: C.Range(lo, b, hi)) -> C.Range(lo, S.blend(t, a, b), hi):
  interval_lift_given(t, a, b, lo, hi, unit_twice(t, u), below, above, ar, br)
