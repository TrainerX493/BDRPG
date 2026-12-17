import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_order.bend as O
import ./proof_support_ops.bend as G
import ./proof_support_num_order.bend as K

def scaled_products_field(+p: Nat, +q: Nat, +r: Nat, +s: Nat, +k: Nat) ->
    {Nat.add(Nat.mul(Nat.mul(k, p), r), Nat.mul(Nat.mul(k, q), s)) ==
     Nat.mul(k, Nat.add(Nat.mul(p, r), Nat.mul(q, s))) : Nat}:
  %Equal.sym(Nat, Nat.mul(Nat.mul(k, p), r), Nat.mul(k, Nat.mul(p, r)), M.mul_assoc(k, p, r)) :
    {Nat.add(_, Nat.mul(Nat.mul(k, q), s)) == Nat.mul(k, Nat.add(Nat.mul(p, r), Nat.mul(q, s))) : Nat}
  %Equal.sym(Nat, Nat.mul(Nat.mul(k, q), s), Nat.mul(k, Nat.mul(q, s)), M.mul_assoc(k, q, s)) :
    {Nat.add(Nat.mul(k, Nat.mul(p, r)), _) == Nat.mul(k, Nat.add(Nat.mul(p, r), Nat.mul(q, s))) : Nat}
  Equal.sym(Nat, Nat.mul(k, Nat.add(Nat.mul(p, r), Nat.mul(q, s))),
    Nat.add(Nat.mul(k, Nat.mul(p, r)), Nat.mul(k, Nat.mul(q, s))), M.mul_distrib_right(k, Nat.mul(p, r), Nat.mul(q, s)))

def product_scale(a: R.SpecNumerator, b: R.SpecNumerator, +k: Nat) ->
    {R.product(R.scale(a, k), b) == R.scale(R.product(a, b), k) : R.SpecNumerator}:
  R.SpecNum{+ap, +an} = a
  R.SpecNum{+bp, +bn} = b
  O.numerator_eq(Nat.add(Nat.mul(Nat.mul(k, ap), bp), Nat.mul(Nat.mul(k, an), bn)),
    Nat.add(Nat.mul(Nat.mul(k, ap), bn), Nat.mul(Nat.mul(k, an), bp)),
    Nat.mul(k, Nat.add(Nat.mul(ap, bp), Nat.mul(an, bn))), Nat.mul(k, Nat.add(Nat.mul(ap, bn), Nat.mul(an, bp))),
    scaled_products_field(ap, an, bp, bn, k), scaled_products_field(ap, an, bn, bp, k))

def drop_zero_term(+k: Nat, +p: Nat) -> {Nat.add(Nat.mul(k, 0n), Nat.add(p, 0n)) == p : Nat}:
  %Equal.sym(Nat, Nat.mul(k, 0n), 0n, N.mul_zero(k)) : {Nat.add(_, Nat.add(p, 0n)) == p : Nat}
  N.add_zero(p)

def nonnegative_fields(p: Nat, n: Nat, +d: Nat, pos: R.AtMost(A.nat(0n), T.Frac{p, n, d})) -> N.Gap(n, p):
  %O.cross_eq(Nat.add(Nat.mul(1n+d, 0n), Nat.add(n, 0n)), Nat.add(Nat.mul(1n+d, 0n), Nat.add(p, 0n)),
      n, p, drop_zero_term(1n+d, n), drop_zero_term(1n+d, p)) : R.nonnegative_gap(_)
  pos

def actual_side(a: T.Rat, b: T.Rat, +t: T.Rat) -> R.SpecNumerator:
  R.scale(R.numerator(A.times(a, t)), R.denominator(A.times(b, t)))

def product_side(a: T.Rat, b: T.Rat, t: T.Rat) -> R.SpecNumerator:
  R.product(R.scale(R.numerator(a), R.denominator(b)), R.numerator(t))

def product_lift(+a: T.Rat, +b: T.Rat, +t: T.Rat) ->
    {actual_side(a, b, t) == R.scale(product_side(a, b, t), R.denominator(t)) : R.SpecNumerator}:
  T.Frac{_, _, _} = a
  T.Frac{_, _, +e} = b
  T.Frac{_, _, +f} = t
  +prod = R.product(R.numerator(a), R.numerator(t))
  %Equal.sym(T.Rat, A.times(a, t), G.mul_shape(a, t, R.denominator(a), R.denominator(t)), G.mul_shape_exact(a, t)) :
    {R.scale(R.numerator(_), R.denominator(A.times(b, t))) == R.scale(product_side(a, b, t), R.denominator(t)) : R.SpecNumerator}
  %Equal.sym(T.Rat, A.times(b, t), G.mul_shape(b, t, R.denominator(b), R.denominator(t)), G.mul_shape_exact(b, t)) :
    {R.scale(prod, R.denominator(_)) == R.scale(product_side(a, b, t), R.denominator(t)) : R.SpecNumerator}
  %Equal.sym(Nat, 1n+Nat.sub(Nat.mul(1n+e, 1n+f), 1n), Nat.mul(1n+e, 1n+f), G.product_den(e, f)) :
    {R.scale(prod, _) == R.scale(product_side(a, b, t), R.denominator(t)) : R.SpecNumerator}
  %Equal.sym(R.SpecNumerator, R.scale(prod, Nat.mul(1n+e, 1n+f)), R.scale(R.scale(prod, 1n+e), 1n+f),
      O.scale_twice(prod, 1n+e, 1n+f)) :
    {_ == R.scale(product_side(a, b, t), R.denominator(t)) : R.SpecNumerator}
  Equal.cong(R.SpecNumerator, R.SpecNumerator, n => R.scale(n, 1n+f),
    R.scale(prod, 1n+e), product_side(a, b, t),
    Equal.sym(R.SpecNumerator, product_side(a, b, t), R.scale(prod, 1n+e),
      product_scale(R.numerator(a), R.numerator(t), 1n+e)))

def multiplied_order(+a: T.Rat, +b: T.Rat, +t: T.Rat, ab: R.AtMost(a, b), t0: R.AtMost(A.nat(0n), t)) ->
    R.AtMost(A.times(a, t), A.times(b, t)):
  T.Frac{+p, +n, +d} = t
  %Equal.sym(R.SpecNumerator, actual_side(a, b, t), R.scale(product_side(a, b, t), 1n+d), product_lift(a, b, t)) :
    K.NumLE(_, actual_side(b, a, t))
  %Equal.sym(R.SpecNumerator, actual_side(b, a, t), R.scale(product_side(b, a, t), 1n+d), product_lift(b, a, t)) :
    K.NumLE(R.scale(product_side(a, b, t), 1n+d), _)
  K.scale_order(product_side(a, b, t), product_side(b, a, t), 1n+d,
    K.nonnegative_products(R.scale(R.numerator(a), R.denominator(b)), R.scale(R.numerator(b), R.denominator(a)),
      p, n, nonnegative_fields(p, n, d, t0), ab))
