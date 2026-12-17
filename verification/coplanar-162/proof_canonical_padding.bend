import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_order.bend as H
import ./proof_support_order_nat.bend as Z
import ./proof_support_ops.bend as F
import ./proof_support_ring.bend as K
import ./proof_support_adequacy.bend as X
import ./statements/coplanar_rational_adequacy.bend as Q
import ./proof_canonical_scan.bend as V

def nat_mul_one(+p: Nat) -> {Nat.mul(p, 1n) == p : Nat}:
  %Equal.sym(Nat, Nat.mul(p, 1n), Nat.add(p, Nat.mul(p, 0n)), N.mul_succ(p, 0n)) : {_ == p : Nat}
  %Equal.sym(Nat, Nat.mul(p, 0n), 0n, N.mul_zero(p)) : {Nat.add(p, _) == p : Nat}
  N.add_zero(p)

def credit(+n: Nat, r: T.Rat) -> T.Rat:
  T.Frac{p, q, +d} = r
  T.Frac{Nat.add(p, Nat.mul(n, 1n+d)), q, d}

def debit(+n: Nat, r: T.Rat) -> T.Rat:
  T.Frac{p, q, +d} = r
  T.Frac{p, Nat.add(q, Nat.mul(n, 1n+d)), d}

def exact_credit(+n: Nat, +r: T.Rat) -> {A.plus(r, A.nat(n)) == credit(n, r) : T.Rat}:
  T.Frac{+p, +q, +d} = r
  %Equal.sym(T.Rat, A.plus(r, A.nat(n)), F.add_shape(r, A.nat(n), 1n+d, 1n),
      F.add_shape_exact(r, A.nat(n))) : {_ == credit(n, r) : T.Rat}
  %Equal.sym(Nat, Nat.mul(p, 1n), p, nat_mul_one(p)) :
    {T.Frac{Nat.add(_, Nat.mul(n, 1n+d)), Nat.add(Nat.mul(q, 1n), 0n), Nat.sub(Nat.mul(1n+d, 1n), 1n)} ==
      credit(n, r) : T.Rat}
  %Equal.sym(Nat, Nat.mul(q, 1n), q, nat_mul_one(q)) :
    {T.Frac{Nat.add(p, Nat.mul(n, 1n+d)), Nat.add(_, 0n), Nat.sub(Nat.mul(1n+d, 1n), 1n)} ==
      credit(n, r) : T.Rat}
  %Equal.sym(Nat, Nat.add(q, 0n), q, N.add_zero(q)) :
    {T.Frac{Nat.add(p, Nat.mul(n, 1n+d)), _, Nat.sub(Nat.mul(1n+d, 1n), 1n)} == credit(n, r) : T.Rat}
  %Equal.sym(Nat, Nat.mul(1n+d, 1n), 1n+d, nat_mul_one(1n+d)) :
    {T.Frac{Nat.add(p, Nat.mul(n, 1n+d)), q, Nat.sub(_, 1n)} == credit(n, r) : T.Rat}
  %Equal.sym(Nat, Nat.sub(d, 0n), d, F.sub_zero(d)) :
    {T.Frac{Nat.add(p, Nat.mul(n, 1n+d)), q, _} == credit(n, r) : T.Rat}
  {==}

def exact_debit(+n: Nat, +r: T.Rat) -> {A.minus(r, A.nat(n)) == debit(n, r) : T.Rat}:
  T.Frac{+p, +q, +d} = r
  %Equal.sym(T.Rat, A.plus(r, T.Frac{0n, n, 0n}), F.add_shape(r, T.Frac{0n, n, 0n}, 1n+d, 1n),
      F.add_shape_exact(r, T.Frac{0n, n, 0n})) : {_ == debit(n, r) : T.Rat}
  %Equal.sym(Nat, Nat.mul(p, 1n), p, nat_mul_one(p)) :
    {T.Frac{Nat.add(_, 0n), Nat.add(Nat.mul(q, 1n), Nat.mul(n, 1n+d)), Nat.sub(Nat.mul(1n+d, 1n), 1n)} ==
      debit(n, r) : T.Rat}
  %Equal.sym(Nat, Nat.mul(q, 1n), q, nat_mul_one(q)) :
    {T.Frac{Nat.add(p, 0n), Nat.add(_, Nat.mul(n, 1n+d)), Nat.sub(Nat.mul(1n+d, 1n), 1n)} ==
      debit(n, r) : T.Rat}
  %Equal.sym(Nat, Nat.add(p, 0n), p, N.add_zero(p)) :
    {T.Frac{_, Nat.add(q, Nat.mul(n, 1n+d)), Nat.sub(Nat.mul(1n+d, 1n), 1n)} == debit(n, r) : T.Rat}
  %Equal.sym(Nat, Nat.mul(1n+d, 1n), 1n+d, nat_mul_one(1n+d)) :
    {T.Frac{p, Nat.add(q, Nat.mul(n, 1n+d)), Nat.sub(_, 1n)} == debit(n, r) : T.Rat}
  %Equal.sym(Nat, Nat.sub(d, 0n), d, F.sub_zero(d)) :
    {T.Frac{p, Nat.add(q, Nat.mul(n, 1n+d)), _} == debit(n, r) : T.Rat}
  {==}


def credit_gain(+p: Nat, +q: Nat, +step: Nat, +d: Nat) ->
    R.AtMost(T.Frac{p, q, d}, T.Frac{Nat.add(p, step), q, d}):
  +k = Nat.mul(1n+d, p)
  +l = Nat.mul(1n+d, q)
  +g = Nat.mul(1n+d, step)
  %Equal.sym(Nat, Nat.mul(1n+d, Nat.add(p, step)), Nat.add(k, g), K.mul_distrib_right(1n+d, p, step)) :
    N.Gap(Nat.add(k, l), Nat.add(l, _))
  (g, Equal.trans(Nat, Nat.add(Nat.add(k, l), g), Nat.add(k, Nat.add(l, g)), Nat.add(l, Nat.add(k, g)),
    N.add_assoc(k, l, g), N.swap_first(k, l, g)))

def debit_loss(+p: Nat, +q: Nat, +step: Nat, +d: Nat) ->
    R.AtMost(T.Frac{p, Nat.add(q, step), d}, T.Frac{p, q, d}):
  +k = Nat.mul(1n+d, p)
  +l = Nat.mul(1n+d, q)
  +g = Nat.mul(1n+d, step)
  %Equal.sym(Nat, Nat.mul(1n+d, Nat.add(q, step)), Nat.add(l, g), K.mul_distrib_right(1n+d, q, step)) :
    N.Gap(Nat.add(k, l), Nat.add(_, k))
  (g, Equal.trans(Nat, Nat.add(Nat.add(k, l), g), Nat.add(k, Nat.add(l, g)), Nat.add(Nat.add(l, g), k),
    N.add_assoc(k, l, g), N.add_comm(k, Nat.add(l, g))))

def credit_le(n: Nat, r: T.Rat) -> R.AtMost(r, credit(n, r)):
  T.Frac{p, q, +d} = r
  credit_gain(p, q, Nat.mul(n, 1n+d), d)

def debit_le(n: Nat, r: T.Rat) -> R.AtMost(debit(n, r), r):
  T.Frac{p, q, +d} = r
  debit_loss(p, q, Nat.mul(n, 1n+d), d)

def add_pad(+n: Nat, +r: T.Rat) -> R.AtMost(r, A.plus(r, A.nat(n))):
  %Equal.sym(T.Rat, A.plus(r, A.nat(n)), credit(n, r), exact_credit(n, r)) : R.AtMost(r, _)
  credit_le(n, r)

def sub_pad(+n: Nat, +r: T.Rat) -> R.AtMost(A.minus(r, A.nat(n)), r):
  %Equal.sym(T.Rat, A.minus(r, A.nat(n)), debit(n, r), exact_debit(n, r)) : R.AtMost(_, r)
  debit_le(n, r)

def min_first(-a: T.Rat, -b: T.Rat, selection: Q.Extrema(a, b)) -> R.AtMost(A.minimum(a, b), a):
  ((q, (_, _)), _) = selection
  q

def min_last(-a: T.Rat, -b: T.Rat, selection: Q.Extrema(a, b)) -> R.AtMost(A.minimum(a, b), b):
  ((_, (q, _)), _) = selection
  q

def max_first(-a: T.Rat, -b: T.Rat, selection: Q.Extrema(a, b)) -> R.AtMost(a, A.maximum(a, b)):
  (_, (q, (_, _))) = selection
  q

def max_last(-a: T.Rat, -b: T.Rat, selection: Q.Extrema(a, b)) -> R.AtMost(b, A.maximum(a, b)):
  (_, (_, (q, _))) = selection
  q

def Padded(-a: T.Rat, -b: T.Rat, -pad: Nat, -x: T.Rat) -> Type:
  Pair(R.AtMost(A.minus(A.minimum(a, b), A.nat(pad)), x),
       R.AtMost(x, A.plus(A.maximum(a, b), A.nat(pad))))

def expand(+a: T.Rat, +b: T.Rat, +pad: Nat, +x: T.Rat,
    low: R.AtMost(A.minimum(a, b), x),
    high: R.AtMost(x, A.maximum(a, b))) -> Padded(a, b, pad, x):
  +lo = A.minimum(a, b)
  +hi = A.maximum(a, b)
  (H.le_trans(A.minus(lo, A.nat(pad)), lo, x, sub_pad(pad, lo), low),
   H.le_trans(x, hi, A.plus(hi, A.nat(pad)), high, add_pad(pad, hi)))

def oriented_inside(up: Bool, +a: T.Rat, +b: T.Rat, pad: Nat, +x: T.Rat,
    enter: V.Direction(a, x, up), exit: V.Direction(x, b, up)) -> Padded(a, b, pad, x):
  match up:
    case True{}:
      expand(a, b, pad, x,
        H.le_trans(A.minimum(a, b), a, x, min_first(a, b, X.extrema(a, b)), enter),
        H.le_trans(x, b, A.maximum(a, b), exit, max_last(a, b, X.extrema(a, b))))
    case False{}:
      expand(a, b, pad, x,
        H.le_trans(A.minimum(a, b), b, x, min_last(a, b, X.extrema(a, b)), exit),
        H.le_trans(x, a, A.maximum(a, b), enter, max_first(a, b, X.extrema(a, b))))

def fixed_between(+a: T.Rat, +b: T.Rat, +pad: Nat, +x: T.Rat,
    both: Pair(R.AtMost(x, a), R.AtMost(a, x))) -> Padded(a, b, pad, x):
  (xa, ax) = both
  expand(a, b, pad, x,
    H.le_trans(A.minimum(a, b), a, x, min_first(a, b, X.extrema(a, b)), ax),
    H.le_trans(x, a, A.maximum(a, b), xa, max_first(a, b, X.extrema(a, b))))

def fixed_inside(+a: T.Rat, b: T.Rat, pad: Nat, +x: T.Rat, eq: R.Same(x, a)) -> Padded(a, b, pad, x):
  fixed_between(a, b, pad, x, H.same_orders(x, a, eq))
