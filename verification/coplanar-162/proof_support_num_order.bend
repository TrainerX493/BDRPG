import Base
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_order_nat.bend as K
import ./proof_support_order.bend as O

def NumLE(a: R.SpecNumerator, b: R.SpecNumerator) -> Type:
  R.nonnegative_gap(R.cross_sums(a, b))

def change_sides(-a: R.SpecNumerator, -b: R.SpecNumerator, -x: R.SpecNumerator, -y: R.SpecNumerator,
    l: {a == x : R.SpecNumerator}, r: {b == y : R.SpecNumerator}, proof: NumLE(a, b)) -> NumLE(x, y):
  %l : NumLE(_, y)
  %r : NumLE(a, _)
  proof

def append_gap_equation(+prefix: Nat, +a: Nat, -b: Nat, -g: Nat, e: {Nat.add(a, g) == b : Nat}) ->
    {Nat.add(Nat.add(prefix, a), g) == Nat.add(prefix, b) : Nat}:
  %e : {Nat.add(Nat.add(prefix, a), g) == Nat.add(prefix, _) : Nat}
  N.add_assoc(prefix, a, g)

def append_prefix(p: Nat, a: Nat, -b: Nat, proof: N.Gap(a, b)) -> N.Gap(Nat.add(p, a), Nat.add(p, b)):
  (+g, e) = proof
  (g, append_gap_equation(p, a, b, g, e))

def sum_order(a: R.SpecNumerator, b: R.SpecNumerator, c: R.SpecNumerator, d: R.SpecNumerator,
    ab: NumLE(a, b), cd: NumLE(c, d)) -> NumLE(R.sum(a, c), R.sum(b, d)):
  R.SpecNum{+ap, +an} = a
  R.SpecNum{+bp, +bn} = b
  R.SpecNum{+cp, +cn} = c
  R.SpecNum{+dp, +dn} = d
  K.transport_gap(Nat.add(Nat.add(ap, bn), Nat.add(cp, dn)), Nat.add(Nat.add(an, bp), Nat.add(cn, dp)),
    Nat.add(Nat.add(ap, cp), Nat.add(bn, dn)), Nat.add(Nat.add(an, cn), Nat.add(bp, dp)),
    K.move_left(ap, bn, cp, dn), K.move_left(an, bp, cn, dp),
    K.gap_sum(Nat.add(ap, bn), Nat.add(an, bp), Nat.add(cp, dn), Nat.add(cn, dp), ab, cd))

def scale_zero_case(c: R.SpecCrossSums) -> R.nonnegative_gap(O.scale_cross(c, 0n)):
  R.CrossSums{_, _} = c
  (0n, {==})

def widen_cross_nonnegative(c: R.SpecCrossSums, f: Nat, proof: R.nonnegative_gap(c)) ->
    R.nonnegative_gap(O.scale_cross(c, f)):
  match f:
    case 0n:
      scale_zero_case(c)
    case 1n+k:
      O.scale_cross_gap(c, k, proof)

def scale_order(+a: R.SpecNumerator, +b: R.SpecNumerator, +f: Nat, proof: NumLE(a, b)) ->
    NumLE(R.scale(a, f), R.scale(b, f)):
  %Equal.sym(R.SpecCrossSums, R.cross_sums(R.scale(a, f), R.scale(b, f)), O.scale_cross(R.cross_sums(a, b), f),
      O.move_scale(a, b, f)) : R.nonnegative_gap(_)
  widen_cross_nonnegative(R.cross_sums(a, b), f, proof)

def shift_both(a: R.SpecNumerator, +k: Nat) -> R.SpecNumerator:
  R.SpecNum{p, n} = a
  R.SpecNum{Nat.add(k, p), Nat.add(k, n)}

def shift_order(a: R.SpecNumerator, b: R.SpecNumerator, +ka: Nat, +kb: Nat, before: NumLE(a, b)) ->
    NumLE(shift_both(a, ka), shift_both(b, kb)):
  R.SpecNum{+ap, +an} = a
  R.SpecNum{+bp, +bn} = b
  -prefix = Nat.add(ka, kb)
  K.transport_gap(Nat.add(prefix, Nat.add(ap, bn)), Nat.add(prefix, Nat.add(an, bp)),
    Nat.add(Nat.add(ka, ap), Nat.add(kb, bn)), Nat.add(Nat.add(ka, an), Nat.add(kb, bp)),
    K.move_left(ka, kb, ap, bn), K.move_left(ka, kb, an, bp),
    append_prefix(Nat.add(ka, kb), Nat.add(ap, bn), Nat.add(an, bp), before))

def num_total(a: R.SpecNumerator) -> Nat:
  R.SpecNum{p, n} = a
  Nat.add(p, n)

def rearrange_sum(+p: Nat, +n: Nat, +k: Nat, +g: Nat) ->
    {Nat.add(Nat.mul(p, k), Nat.add(Nat.mul(p, g), Nat.mul(n, k))) ==
     Nat.add(Nat.add(Nat.mul(p, k), Nat.mul(n, k)), Nat.mul(p, g)) : Nat}:
  %Equal.sym(Nat, Nat.add(Nat.add(Nat.mul(p, k), Nat.mul(n, k)), Nat.mul(p, g)),
      Nat.add(Nat.mul(p, k), Nat.add(Nat.mul(n, k), Nat.mul(p, g))),
      N.add_assoc(Nat.mul(p, k), Nat.mul(n, k), Nat.mul(p, g))) :
    {Nat.add(Nat.mul(p, k), Nat.add(Nat.mul(p, g), Nat.mul(n, k))) == _ : Nat}
  Equal.cong(Nat, Nat, x => Nat.add(Nat.mul(p, k), x), Nat.add(Nat.mul(p, g), Nat.mul(n, k)),
    Nat.add(Nat.mul(n, k), Nat.mul(p, g)), N.add_comm(Nat.mul(p, g), Nat.mul(n, k)))

def add_product_first(+p: Nat, +n: Nat, +k: Nat, +g: Nat) ->
    {Nat.add(Nat.mul(p, Nat.add(k, g)), Nat.mul(n, k)) ==
     Nat.add(Nat.mul(k, Nat.add(p, n)), Nat.mul(g, p)) : Nat}:
  %Equal.sym(Nat, Nat.mul(p, Nat.add(k, g)), Nat.add(Nat.mul(p, k), Nat.mul(p, g)),
      M.mul_distrib_right(p, k, g)) :
    {Nat.add(_, Nat.mul(n, k)) == Nat.add(Nat.mul(k, Nat.add(p, n)), Nat.mul(g, p)) : Nat}
  %Equal.sym(Nat, Nat.mul(k, Nat.add(p, n)), Nat.add(Nat.mul(k, p), Nat.mul(k, n)),
      M.mul_distrib_right(k, p, n)) :
    {Nat.add(Nat.add(Nat.mul(p, k), Nat.mul(p, g)), Nat.mul(n, k)) == Nat.add(_, Nat.mul(g, p)) : Nat}
  %N.mul_comm(p, k) :
    {Nat.add(Nat.add(Nat.mul(p, k), Nat.mul(p, g)), Nat.mul(n, k)) == Nat.add(Nat.add(_, Nat.mul(k, n)), Nat.mul(g, p)) : Nat}
  %N.mul_comm(n, k) :
    {Nat.add(Nat.add(Nat.mul(p, k), Nat.mul(p, g)), Nat.mul(n, k)) == Nat.add(Nat.add(Nat.mul(p, k), _), Nat.mul(g, p)) : Nat}
  %N.mul_comm(p, g) :
    {Nat.add(Nat.add(Nat.mul(p, k), Nat.mul(p, g)), Nat.mul(n, k)) == Nat.add(Nat.add(Nat.mul(p, k), Nat.mul(n, k)), _) : Nat}
  %Equal.sym(Nat, Nat.add(Nat.add(Nat.mul(p, k), Nat.mul(p, g)), Nat.mul(n, k)),
      Nat.add(Nat.mul(p, k), Nat.add(Nat.mul(p, g), Nat.mul(n, k))),
      N.add_assoc(Nat.mul(p, k), Nat.mul(p, g), Nat.mul(n, k))) :
    {_ == Nat.add(Nat.add(Nat.mul(p, k), Nat.mul(n, k)), Nat.mul(p, g)) : Nat}
  rearrange_sum(p, n, k, g)

def add_product_second(+p: Nat, +n: Nat, +k: Nat, +g: Nat) ->
    {Nat.add(Nat.mul(p, k), Nat.mul(n, Nat.add(k, g))) ==
     Nat.add(Nat.mul(k, Nat.add(p, n)), Nat.mul(g, n)) : Nat}:
  %N.add_comm(Nat.mul(n, Nat.add(k, g)), Nat.mul(p, k)) :
    {_ == Nat.add(Nat.mul(k, Nat.add(p, n)), Nat.mul(g, n)) : Nat}
  %N.add_comm(n, p) :
    {Nat.add(Nat.mul(n, Nat.add(k, g)), Nat.mul(p, k)) == Nat.add(Nat.mul(k, _), Nat.mul(g, n)) : Nat}
  add_product_first(n, p, k, g)

def product_shifted(+a: R.SpecNumerator, +k: Nat, +g: Nat) ->
    {R.product(a, R.SpecNum{Nat.add(k, g), k}) == shift_both(R.scale(a, g), Nat.mul(k, num_total(a))) : R.SpecNumerator}:
  R.SpecNum{+p, +n} = a
  O.numerator_eq(Nat.add(Nat.mul(p, Nat.add(k, g)), Nat.mul(n, k)),
    Nat.add(Nat.mul(p, k), Nat.mul(n, Nat.add(k, g))),
    Nat.add(Nat.mul(k, Nat.add(p, n)), Nat.mul(g, p)), Nat.add(Nat.mul(k, Nat.add(p, n)), Nat.mul(g, n)),
    add_product_first(p, n, k, g), add_product_second(p, n, k, g))

def ordered_products(+a: R.SpecNumerator, +b: R.SpecNumerator, +k: Nat, +g: Nat, ab: NumLE(a, b)) ->
    NumLE(R.product(a, R.SpecNum{Nat.add(k, g), k}), R.product(b, R.SpecNum{Nat.add(k, g), k})):
  %Equal.sym(R.SpecNumerator, R.product(a, R.SpecNum{Nat.add(k, g), k}), shift_both(R.scale(a, g), Nat.mul(k, num_total(a))),
      product_shifted(a, k, g)) : NumLE(_, R.product(b, R.SpecNum{Nat.add(k, g), k}))
  %Equal.sym(R.SpecNumerator, R.product(b, R.SpecNum{Nat.add(k, g), k}), shift_both(R.scale(b, g), Nat.mul(k, num_total(b))),
      product_shifted(b, k, g)) : NumLE(shift_both(R.scale(a, g), Nat.mul(k, num_total(a))), _)
  shift_order(R.scale(a, g), R.scale(b, g), Nat.mul(k, num_total(a)), Nat.mul(k, num_total(b)), scale_order(a, b, g, ab))

def nonnegative_products(a: R.SpecNumerator, b: R.SpecNumerator, +p: Nat, +n: Nat,
    nonnegative: N.Gap(n, p), ab: NumLE(a, b)) -> NumLE(R.product(a, R.SpecNum{p, n}), R.product(b, R.SpecNum{p, n})):
  (g, equality) = nonnegative
  %equality : NumLE(R.product(a, R.SpecNum{_, n}), R.product(b, R.SpecNum{_, n}))
  ordered_products(a, b, n, g, ab)
