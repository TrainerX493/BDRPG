import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_order.bend as O
import ./proof_support_int_project.bend as Z
import ./proof_support_ops.bend as G

def up(a: T.Rat, k: Nat) -> T.Rat:
  T.Frac{p, n, +d} = a
  T.Frac{Nat.add(p, Nat.mul(1n+d, k)), n, d}

def down(a: T.Rat, k: Nat) -> T.Rat:
  T.Frac{p, n, +d} = a
  T.Frac{p, Nat.add(n, Nat.mul(1n+d, k)), d}

def unit_right_denom(+d: Nat) -> {Nat.sub(Nat.mul(1n+d, 1n), 1n) == d : Nat}:
  %Equal.sym(Nat, Nat.mul(1n+d, 1n), 1n+d, Z.mul_one(1n+d)) : {Nat.sub(_, 1n) == d : Nat}
  G.sub_zero(d)

def moved_magnitude(+f: Nat, +p: Nat, +k: Nat) ->
    {Nat.add(Nat.mul(p, 1n), Nat.mul(k, f)) == Nat.add(p, Nat.mul(f, k)) : Nat}:
  %Equal.sym(Nat, Nat.mul(p, 1n), p, Z.mul_one(p)) : {Nat.add(_, Nat.mul(k, f)) == Nat.add(p, Nat.mul(f, k)) : Nat}
  Equal.cong(Nat, Nat, x => Nat.add(p, x), Nat.mul(k, f), Nat.mul(f, k), N.mul_comm(k, f))

def base_magnitude(+p: Nat) -> {Nat.add(Nat.mul(p, 1n), 0n) == p : Nat}:
  Equal.trans(Nat, Nat.add(Nat.mul(p, 1n), 0n), Nat.mul(p, 1n), p, N.add_zero(Nat.mul(p, 1n)), Z.mul_one(p))

def up_exact(+a: T.Rat, +k: Nat) -> {A.plus(a, A.nat(k)) == up(a, k) : T.Rat}:
  T.Frac{+p, +n, +d} = a
  %Equal.sym(T.Rat, A.plus(a, A.nat(k)), G.add_shape(a, A.nat(k), 1n+d, 1n), G.add_shape_exact(a, A.nat(k))) :
    {_ == up(a, k) : T.Rat}
  %Equal.sym(Nat, Nat.sub(Nat.mul(1n+d, 1n), 1n), d, unit_right_denom(d)) :
    {T.Frac{Nat.add(Nat.mul(p, 1n), Nat.mul(k, 1n+d)), Nat.add(Nat.mul(n, 1n), 0n), _} == up(a, k) : T.Rat}
  Z.frac_cong(Nat.add(Nat.mul(p, 1n), Nat.mul(k, 1n+d)), Nat.add(Nat.mul(n, 1n), 0n),
    Nat.add(p, Nat.mul(1n+d, k)), n, d, moved_magnitude(1n+d, p, k), base_magnitude(n))

def down_exact(+a: T.Rat, +k: Nat) -> {A.minus(a, A.nat(k)) == down(a, k) : T.Rat}:
  T.Frac{+p, +n, +d} = a
  %Equal.sym(T.Rat, A.plus(a, T.Frac{0n, k, 0n}), G.add_shape(a, T.Frac{0n, k, 0n}, 1n+d, 1n),
      G.add_shape_exact(a, T.Frac{0n, k, 0n})) : {_ == down(a, k) : T.Rat}
  %Equal.sym(Nat, Nat.sub(Nat.mul(1n+d, 1n), 1n), d, unit_right_denom(d)) :
    {T.Frac{Nat.add(Nat.mul(p, 1n), 0n), Nat.add(Nat.mul(n, 1n), Nat.mul(k, 1n+d)), _} == down(a, k) : T.Rat}
  Z.frac_cong(Nat.add(Nat.mul(p, 1n), 0n), Nat.add(Nat.mul(n, 1n), Nat.mul(k, 1n+d)),
    p, Nat.add(n, Nat.mul(1n+d, k)), d, base_magnitude(p), moved_magnitude(1n+d, n, k))

def commute_coefficients(+a: Nat, +b: Nat, +k: Nat) ->
    {Nat.mul(b, Nat.mul(a, k)) == Nat.mul(a, Nat.mul(b, k)) : Nat}:
  %M.mul_assoc(b, a, k) : {_ == Nat.mul(a, Nat.mul(b, k)) : Nat}
  %N.mul_comm(a, b) : {Nat.mul(_, k) == Nat.mul(a, Nat.mul(b, k)) : Nat}
  M.mul_assoc(a, b, k)

def transfer_term(+a: Nat, +b: Nat, +p: Nat, +q: Nat, +k: Nat) ->
    {Nat.add(Nat.mul(b, Nat.add(p, Nat.mul(a, k))), Nat.mul(a, q)) ==
     Nat.add(Nat.mul(b, p), Nat.mul(a, Nat.add(q, Nat.mul(b, k)))) : Nat}:
  %Equal.sym(Nat, Nat.mul(b, Nat.add(p, Nat.mul(a, k))), Nat.add(Nat.mul(b, p), Nat.mul(b, Nat.mul(a, k))),
      M.mul_distrib_right(b, p, Nat.mul(a, k))) :
    {Nat.add(_, Nat.mul(a, q)) == Nat.add(Nat.mul(b, p), Nat.mul(a, Nat.add(q, Nat.mul(b, k)))) : Nat}
  %Equal.sym(Nat, Nat.mul(a, Nat.add(q, Nat.mul(b, k))), Nat.add(Nat.mul(a, q), Nat.mul(a, Nat.mul(b, k))),
      M.mul_distrib_right(a, q, Nat.mul(b, k))) :
    {Nat.add(Nat.add(Nat.mul(b, p), Nat.mul(b, Nat.mul(a, k))), Nat.mul(a, q)) == Nat.add(Nat.mul(b, p), _) : Nat}
  %commute_coefficients(a, b, k) :
    {Nat.add(Nat.add(Nat.mul(b, p), Nat.mul(b, Nat.mul(a, k))), Nat.mul(a, q)) ==
     Nat.add(Nat.mul(b, p), Nat.add(Nat.mul(a, q), _)) : Nat}
  %N.add_comm(Nat.mul(b, Nat.mul(a, k)), Nat.mul(a, q)) :
    {Nat.add(Nat.add(Nat.mul(b, p), Nat.mul(b, Nat.mul(a, k))), Nat.mul(a, q)) == Nat.add(Nat.mul(b, p), _) : Nat}
  N.add_assoc(Nat.mul(b, p), Nat.mul(b, Nat.mul(a, k)), Nat.mul(a, q))

def cross_debit_credit(a: T.Rat, b: T.Rat, +k: Nat) -> {R.cleared_pair(down(a, k), b) == R.cleared_pair(a, up(b, k)) : R.SpecCrossSums}:
  T.Frac{ap, an, +ad} = a
  T.Frac{bp, bn, +bd} = b
  O.cross_eq(Nat.add(Nat.mul(1n+bd, ap), Nat.mul(1n+ad, bn)),
    Nat.add(Nat.mul(1n+bd, Nat.add(an, Nat.mul(1n+ad, k))), Nat.mul(1n+ad, bp)),
    Nat.add(Nat.mul(1n+bd, ap), Nat.mul(1n+ad, bn)),
    Nat.add(Nat.mul(1n+bd, an), Nat.mul(1n+ad, Nat.add(bp, Nat.mul(1n+bd, k)))),
    {==}, transfer_term(1n+ad, 1n+bd, an, bp, k))

def cross_credit_debit(a: T.Rat, b: T.Rat, +k: Nat) -> {R.cleared_pair(up(a, k), b) == R.cleared_pair(a, down(b, k)) : R.SpecCrossSums}:
  T.Frac{ap, an, +ad} = a
  T.Frac{bp, bn, +bd} = b
  O.cross_eq(Nat.add(Nat.mul(1n+bd, Nat.add(ap, Nat.mul(1n+ad, k))), Nat.mul(1n+ad, bn)),
    Nat.add(Nat.mul(1n+bd, an), Nat.mul(1n+ad, bp)),
    Nat.add(Nat.mul(1n+bd, ap), Nat.mul(1n+ad, Nat.add(bn, Nat.mul(1n+bd, k)))),
    Nat.add(Nat.mul(1n+bd, an), Nat.mul(1n+ad, bp)),
    transfer_term(1n+ad, 1n+bd, ap, bn, k), {==})

def cross_sub_to_add(+a: T.Rat, +b: T.Rat, +k: Nat) ->
    {R.cleared_pair(A.minus(a, A.nat(k)), b) == R.cleared_pair(a, A.plus(b, A.nat(k))) : R.SpecCrossSums}:
  %Equal.sym(T.Rat, A.minus(a, A.nat(k)), down(a, k), down_exact(a, k)) :
    {R.cleared_pair(_, b) == R.cleared_pair(a, A.plus(b, A.nat(k))) : R.SpecCrossSums}
  %Equal.sym(T.Rat, A.plus(b, A.nat(k)), up(b, k), up_exact(b, k)) :
    {R.cleared_pair(down(a, k), b) == R.cleared_pair(a, _) : R.SpecCrossSums}
  cross_debit_credit(a, b, k)

def cross_add_to_sub(+a: T.Rat, +b: T.Rat, +k: Nat) ->
    {R.cleared_pair(A.plus(a, A.nat(k)), b) == R.cleared_pair(a, A.minus(b, A.nat(k))) : R.SpecCrossSums}:
  %Equal.sym(T.Rat, A.plus(a, A.nat(k)), up(a, k), up_exact(a, k)) :
    {R.cleared_pair(_, b) == R.cleared_pair(a, A.minus(b, A.nat(k))) : R.SpecCrossSums}
  %Equal.sym(T.Rat, A.minus(b, A.nat(k)), down(b, k), down_exact(b, k)) :
    {R.cleared_pair(up(a, k), b) == R.cleared_pair(a, _) : R.SpecCrossSums}
  cross_credit_debit(a, b, k)

def sub_to_add(a: T.Rat, b: T.Rat, k: Nat, le: R.AtMost(A.minus(a, A.nat(k)), b)) -> R.AtMost(a, A.plus(b, A.nat(k))):
  %cross_sub_to_add(a, b, k) : R.nonnegative_gap(_)
  le

def sub_from_add(+a: T.Rat, +b: T.Rat, +k: Nat, le: R.AtMost(a, A.plus(b, A.nat(k)))) ->
    R.AtMost(A.minus(a, A.nat(k)), b):
  %Equal.sym(R.SpecCrossSums, R.cleared_pair(A.minus(a, A.nat(k)), b), R.cleared_pair(a, A.plus(b, A.nat(k))),
      cross_sub_to_add(a, b, k)) : R.nonnegative_gap(_)
  le

def add_to_sub(a: T.Rat, b: T.Rat, k: Nat, le: R.AtMost(A.plus(a, A.nat(k)), b)) -> R.AtMost(a, A.minus(b, A.nat(k))):
  %cross_add_to_sub(a, b, k) : R.nonnegative_gap(_)
  le

def add_from_sub(+a: T.Rat, +b: T.Rat, +k: Nat, le: R.AtMost(a, A.minus(b, A.nat(k)))) ->
    R.AtMost(A.plus(a, A.nat(k)), b):
  %Equal.sym(R.SpecCrossSums, R.cleared_pair(A.plus(a, A.nat(k)), b), R.cleared_pair(a, A.minus(b, A.nat(k))),
      cross_add_to_sub(a, b, k)) : R.nonnegative_gap(_)
  le
