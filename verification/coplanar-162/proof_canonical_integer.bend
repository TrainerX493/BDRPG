import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_interval.bend as I
import ./proof_support_nat.bend as N
import ./proof_support_order_nat.bend as H
import ./proof_canonical_padding.bend as P

def integral(p: Nat, n: Nat) -> T.Rat:
  T.Frac{p, n, 0n}

def shape_plus(+p: Nat, +n: Nat, +u: Nat, +v: Nat) ->
    {A.plus(integral(p, n), integral(u, v)) == integral(Nat.add(p, u), Nat.add(n, v)) : T.Rat}:
  %Equal.sym(Nat, Nat.mul(p, 1n), p, P.nat_mul_one(p)) :
    {integral(Nat.add(_, Nat.mul(u, 1n)), Nat.add(Nat.mul(n, 1n), Nat.mul(v, 1n))) == integral(Nat.add(p, u), Nat.add(n, v)) : T.Rat}
  %Equal.sym(Nat, Nat.mul(u, 1n), u, P.nat_mul_one(u)) :
    {integral(Nat.add(p, _), Nat.add(Nat.mul(n, 1n), Nat.mul(v, 1n))) == integral(Nat.add(p, u), Nat.add(n, v)) : T.Rat}
  %Equal.sym(Nat, Nat.mul(n, 1n), n, P.nat_mul_one(n)) :
    {integral(Nat.add(p, u), Nat.add(_, Nat.mul(v, 1n))) == integral(Nat.add(p, u), Nat.add(n, v)) : T.Rat}
  %Equal.sym(Nat, Nat.mul(v, 1n), v, P.nat_mul_one(v)) :
    {integral(Nat.add(p, u), Nat.add(n, _)) == integral(Nat.add(p, u), Nat.add(n, v)) : T.Rat}
  {==}

def shape_minus(p: Nat, n: Nat, u: Nat, v: Nat) ->
    {A.minus(integral(p, n), integral(u, v)) == integral(Nat.add(p, v), Nat.add(n, u)) : T.Rat}:
  shape_plus(p, n, v, u)

def compare(+p: Nat, +n: Nat, +u: Nat, +v: Nat) ->
    {A.cmp(integral(p, n), integral(u, v)) == Nat.cmp(Nat.add(p, v), Nat.add(n, u)) : Cmp}:
  %Equal.sym(Nat, Nat.mul(p, 1n), p, P.nat_mul_one(p)) :
    {Nat.cmp(Nat.add(_, Nat.mul(v, 1n)), Nat.add(Nat.mul(n, 1n), Nat.mul(u, 1n))) ==
      Nat.cmp(Nat.add(p, v), Nat.add(n, u)) : Cmp}
  %Equal.sym(Nat, Nat.mul(v, 1n), v, P.nat_mul_one(v)) :
    {Nat.cmp(Nat.add(p, _), Nat.add(Nat.mul(n, 1n), Nat.mul(u, 1n))) ==
      Nat.cmp(Nat.add(p, v), Nat.add(n, u)) : Cmp}
  %Equal.sym(Nat, Nat.mul(n, 1n), n, P.nat_mul_one(n)) :
    {Nat.cmp(Nat.add(p, v), Nat.add(_, Nat.mul(u, 1n))) ==
      Nat.cmp(Nat.add(p, v), Nat.add(n, u)) : Cmp}
  %Equal.sym(Nat, Nat.mul(u, 1n), u, P.nat_mul_one(u)) :
    {Nat.cmp(Nat.add(p, v), Nat.add(n, _)) == Nat.cmp(Nat.add(p, v), Nat.add(n, u)) : Cmp}
  {==}

def equal(+p: Nat, +n: Nat, +u: Nat, +v: Nat) ->
    {A.eq(integral(p, n), integral(u, v)) == Nat.is_eq(Nat.add(p, v), Nat.add(n, u)) : Bool}:
  Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(integral(p, n), integral(u, v)),
    Nat.cmp(Nat.add(p, v), Nat.add(n, u)), compare(p, n, u, v))

def pos(+base: Nat, g: Nat) -> T.Rat:
  integral(Nat.add(base, g), base)

def neg(+base: Nat, g: Nat) -> T.Rat:
  integral(base, Nat.add(base, g))

def step_assoc(+base: Nat, +g: Nat, +k: Nat) ->
    {Nat.cmp(Nat.add(Nat.add(base, g), 0n), Nat.add(base, k)) == Nat.cmp(g, k) : Cmp}:
  %Equal.sym(Nat, Nat.add(Nat.add(base, g), 0n), Nat.add(base, g), N.add_zero(Nat.add(base, g))) :
    {Nat.cmp(_, Nat.add(base, k)) == Nat.cmp(g, k) : Cmp}
  H.cancel_cmp(base, g, k)

def pos_cmp_nat(+base: Nat, +g: Nat, +k: Nat) -> {A.cmp(pos(base, g), A.nat(k)) == Nat.cmp(g, k) : Cmp}:
  %Equal.sym(Cmp, A.cmp(pos(base, g), A.nat(k)), Nat.cmp(Nat.add(Nat.add(base, g), 0n), Nat.add(base, k)),
      compare(Nat.add(base, g), base, k, 0n)) : {_ == Nat.cmp(g, k) : Cmp}
  step_assoc(base, g, k)

def neg_cmp_nat(+base: Nat, +g: Nat, +k: Nat) ->
    {A.cmp(neg(base, g), A.nat(k)) == Nat.cmp(0n, Nat.add(g, k)) : Cmp}:
  %Equal.sym(Cmp, A.cmp(neg(base, g), A.nat(k)), Nat.cmp(Nat.add(base, 0n), Nat.add(Nat.add(base, g), k)),
      compare(base, Nat.add(base, g), k, 0n)) : {_ == Nat.cmp(0n, Nat.add(g, k)) : Cmp}
  %Equal.sym(Nat, Nat.add(Nat.add(base, g), k), Nat.add(base, Nat.add(g, k)), N.add_assoc(base, g, k)) :
    {Nat.cmp(Nat.add(base, 0n), _) == Nat.cmp(0n, Nat.add(g, k)) : Cmp}
  H.cancel_cmp(base, 0n, Nat.add(g, k))

def neg_cmp_neg_nat(+base: Nat, +g: Nat, +k: Nat) ->
    {A.cmp(neg(base, g), A.negative(A.nat(k))) == Nat.cmp(k, g) : Cmp}:
  %Equal.sym(Cmp, A.cmp(neg(base, g), A.negative(A.nat(k))), Nat.cmp(Nat.add(base, k), Nat.add(Nat.add(base, g), 0n)),
      compare(base, Nat.add(base, g), 0n, k)) : {_ == Nat.cmp(k, g) : Cmp}
  %Equal.sym(Nat, Nat.add(Nat.add(base, g), 0n), Nat.add(base, g), N.add_zero(Nat.add(base, g))) :
    {Nat.cmp(Nat.add(base, k), _) == Nat.cmp(k, g) : Cmp}
  H.cancel_cmp(base, k, g)

def pos_cmp_neg_nat(+base: Nat, +g: Nat, +k: Nat) ->
    {A.cmp(pos(base, g), A.negative(A.nat(k))) == Nat.cmp(Nat.add(g, k), 0n) : Cmp}:
  %Equal.sym(Cmp, A.cmp(pos(base, g), A.negative(A.nat(k))), Nat.cmp(Nat.add(Nat.add(base, g), k), Nat.add(base, 0n)),
      compare(Nat.add(base, g), base, 0n, k)) : {_ == Nat.cmp(Nat.add(g, k), 0n) : Cmp}
  %Equal.sym(Nat, Nat.add(Nat.add(base, g), k), Nat.add(base, Nat.add(g, k)), N.add_assoc(base, g, k)) :
    {Nat.cmp(_, Nat.add(base, 0n)) == Nat.cmp(Nat.add(g, k), 0n) : Cmp}
  H.cancel_cmp(base, Nat.add(g, k), 0n)
