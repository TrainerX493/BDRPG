import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_semantics.bend as S
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_order.bend as O
import ./proof_support_ops.bend as G
import ./proof_support_int_project.bend as Z
import ./proof_support_route_endpoints.bend as E

def unit_zero() -> T.Rat:
  T.Frac{0n, 0n, 0n}

def unit_one() -> T.Rat:
  T.Frac{1n, 0n, 0n}

def zero_parameter() -> {S.unit_parameter(unit_zero()) == True{} : Bool}:
  {==}

def one_parameter() -> {S.unit_parameter(unit_one()) == True{} : Bool}:
  {==}

def stretch(z: T.Rat, +e: Nat) -> T.Rat:
  T.Frac{p, n, d} = z
  T.Frac{Nat.mul(p, 1n+e), Nat.mul(n, 1n+e), Nat.sub(Nat.mul(1n+d, 1n+e), 1n)}

def turn_factors(+a: Nat, +b: Nat, +p: Nat) ->
    {Nat.mul(Nat.mul(a, b), p) == Nat.mul(a, Nat.mul(p, b)) : Nat}:
  %N.mul_comm(b, p) : {Nat.mul(Nat.mul(a, b), p) == Nat.mul(a, _) : Nat}
  M.mul_assoc(a, b, p)

def stretch_terms(+z: T.Rat, +e: Nat) ->
    {R.scale(R.numerator(z), Nat.mul(R.denominator(z), 1n+e)) ==
     R.scale(R.numerator(stretch(z, e)), R.denominator(z)) : R.SpecNumerator}:
  T.Frac{p, n, +d} = z
  O.numerator_eq(Nat.mul(Nat.mul(1n+d, 1n+e), p), Nat.mul(Nat.mul(1n+d, 1n+e), n),
    Nat.mul(1n+d, Nat.mul(p, 1n+e)), Nat.mul(1n+d, Nat.mul(n, 1n+e)),
    turn_factors(1n+d, 1n+e, p), turn_factors(1n+d, 1n+e, n))

def stretch_same(+z: T.Rat, +e: Nat) -> R.Same(z, stretch(z, e)):
  T.Frac{_, _, +d} = z
  -denom = Nat.mul(1n+d, 1n+e)
  +rhs = R.scale(R.numerator(stretch(z, e)), 1n+d)
  %Equal.sym(Nat, 1n+Nat.sub(denom, 1n), denom, G.product_den(d, e)) :
    R.balanced(R.cross_sums(R.scale(R.numerator(z), _), rhs))
  %Equal.sym(R.SpecNumerator, R.scale(R.numerator(z), denom), rhs, stretch_terms(z, e)) :
    R.balanced(R.cross_sums(_, rhs))
  G.balance_self(rhs)

def shift(z: T.Rat, +k: Nat) -> T.Rat:
  T.Frac{p, n, d} = z
  T.Frac{Nat.add(k, p), Nat.add(k, n), d}

def swap_ends(+a: Nat, +b: Nat, +c: Nat) ->
    {Nat.add(a, Nat.add(b, c)) == Nat.add(c, Nat.add(b, a)) : Nat}:
  %N.swap_first(b, c, a) : {Nat.add(a, Nat.add(b, c)) == _ : Nat}
  %N.add_comm(a, c) : {Nat.add(a, Nat.add(b, c)) == Nat.add(b, _) : Nat}
  N.swap_first(a, b, c)

def shift_same(+z: T.Rat, +k: Nat) -> R.Same(z, shift(z, k)):
  T.Frac{+p, +n, +d} = z
  +f: Nat = 1n+d
  %Equal.sym(Nat, Nat.mul(f, Nat.add(k, n)), Nat.add(Nat.mul(f, k), Nat.mul(f, n)),
      M.mul_distrib_right(f, k, n)) : {Nat.add(Nat.mul(f, p), _) == Nat.add(Nat.mul(f, n), Nat.mul(f, Nat.add(k, p))) : Nat}
  %Equal.sym(Nat, Nat.mul(f, Nat.add(k, p)), Nat.add(Nat.mul(f, k), Nat.mul(f, p)),
      M.mul_distrib_right(f, k, p)) : {Nat.add(Nat.mul(f, p), Nat.add(Nat.mul(f, k), Nat.mul(f, n))) == Nat.add(Nat.mul(f, n), _) : Nat}
  swap_ends(Nat.mul(f, p), Nat.mul(f, k), Nat.mul(f, n))

def right_zero_shape(+a: T.Rat, +e: Nat) -> {A.plus(a, T.Frac{0n, 0n, e}) == stretch(a, e) : T.Rat}:
  T.Frac{+p, +n, +d} = a
  %Equal.sym(T.Rat, A.plus(a, T.Frac{0n, 0n, e}),
      G.add_shape(a, T.Frac{0n, 0n, e}, R.denominator(a), 1n+e), G.add_shape_exact(a, T.Frac{0n, 0n, e})) :
    {_ == stretch(a, e) : T.Rat}
  Z.frac_cong(Nat.add(Nat.mul(p, 1n+e), 0n), Nat.add(Nat.mul(n, 1n+e), 0n),
    Nat.mul(p, 1n+e), Nat.mul(n, 1n+e), Nat.sub(Nat.mul(1n+d, 1n+e), 1n),
    N.add_zero(Nat.mul(p, 1n+e)), N.add_zero(Nat.mul(n, 1n+e)))

def right_zero(+a: T.Rat, +e: Nat) -> R.Same(a, A.plus(a, T.Frac{0n, 0n, e})):
  %Equal.sym(T.Rat, A.plus(a, T.Frac{0n, 0n, e}), stretch(a, e), right_zero_shape(a, e)) :
    R.Same(a, _)
  stretch_same(a, e)

def left_balance_shape(+a: T.Rat, +e: Nat, +k: Nat) ->
    {A.plus(T.Frac{k, k, e}, a) == shift(stretch(a, e), Nat.mul(k, R.denominator(a))) : T.Rat}:
  T.Frac{+p, +n, +d} = a
  %Equal.sym(T.Rat, A.plus(T.Frac{k, k, e}, a), G.add_shape(T.Frac{k, k, e}, a, 1n+e, 1n+d),
      G.add_shape_exact(T.Frac{k, k, e}, a)) :
    {_ == shift(stretch(a, e), Nat.mul(k, 1n+d)) : T.Rat}
  %N.mul_comm(1n+e, 1n+d) :
    {G.add_shape(T.Frac{k, k, e}, a, 1n+e, 1n+d) ==
     T.Frac{Nat.add(Nat.mul(k, 1n+d), Nat.mul(p, 1n+e)), Nat.add(Nat.mul(k, 1n+d), Nat.mul(n, 1n+e)), Nat.sub(_, 1n)} : T.Rat}
  {==}

def left_balance(+a: T.Rat, +e: Nat, +k: Nat) -> R.Same(a, A.plus(T.Frac{k, k, e}, a)):
  %Equal.sym(T.Rat, A.plus(T.Frac{k, k, e}, a), shift(stretch(a, e), Nat.mul(k, R.denominator(a))),
      left_balance_shape(a, e, k)) : R.Same(a, _)
  O.same_trans(a, stretch(a, e), shift(stretch(a, e), Nat.mul(k, R.denominator(a))),
    stretch_same(a, e), shift_same(stretch(a, e), Nat.mul(k, R.denominator(a))))

def unit_den(+d: Nat) -> {Nat.sub(Nat.mul(1n, Nat.add(d, 1n)), 1n) == d : Nat}:
  %Equal.sym(Nat, Nat.add(Nat.add(d, 1n), 0n), Nat.add(d, 1n), N.add_zero(Nat.add(d, 1n))) :
    {Nat.sub(_, 1n) == d : Nat}
  %N.add_comm(1n, d) : {Nat.sub(_, 1n) == d : Nat}
  G.sub_zero(d)

def rem(a: T.Rat) -> Nat:
  T.Frac{_, _, d} = a
  d

def zero_times(a: T.Rat) -> {A.times(unit_zero(), a) == T.Frac{0n, 0n, rem(a)} : T.Rat}:
  T.Frac{_, _, d} = a
  Equal.cong(Nat, T.Rat, e => T.Frac{0n, 0n, e}, Nat.sub(Nat.mul(1n, Nat.add(d, 1n)), 1n), d, unit_den(d))

def twice_zero(+p: Nat) -> {Nat.add(Nat.add(p, 0n), 0n) == p : Nat}:
  Equal.trans(Nat, Nat.add(Nat.add(p, 0n), 0n), Nat.add(p, 0n), p,
    N.add_zero(Nat.add(p, 0n)), N.add_zero(p))

def times_one(+a: T.Rat) -> {A.times(unit_one(), a) == a : T.Rat}:
  T.Frac{+p, +n, +d} = a
  %Equal.sym(Nat, Nat.sub(Nat.mul(1n, Nat.add(d, 1n)), 1n), d, unit_den(d)) :
    {T.Frac{Nat.add(Nat.add(p, 0n), 0n), Nat.add(Nat.add(n, 0n), 0n), _} == T.Frac{p, n, d} : T.Rat}
  Z.frac_cong(Nat.add(Nat.add(p, 0n), 0n), Nat.add(Nat.add(n, 0n), 0n), p, n, d, twice_zero(p), twice_zero(n))

def balance_mass(a: T.Rat) -> Nat:
  T.Frac{p, n, _} = a
  Nat.add(p, n)

def unit_sum(+p: Nat, +n: Nat) -> {Nat.add(Nat.add(p, 0n), Nat.add(n, 0n)) == Nat.add(p, n) : Nat}:
  %Equal.sym(Nat, Nat.add(p, 0n), p, N.add_zero(p)) : {Nat.add(_, Nat.add(n, 0n)) == Nat.add(p, n) : Nat}
  %Equal.sym(Nat, Nat.add(n, 0n), n, N.add_zero(n)) : {Nat.add(p, _) == Nat.add(p, n) : Nat}
  {==}

def balanced_unit_times(+a: T.Rat) ->
    {A.times(T.Frac{1n, 1n, 0n}, a) == T.Frac{balance_mass(a), balance_mass(a), rem(a)} : T.Rat}:
  T.Frac{+p, +n, +d} = a
  %Equal.sym(Nat, Nat.sub(Nat.mul(1n, Nat.add(d, 1n)), 1n), d, unit_den(d)) :
    {T.Frac{Nat.add(Nat.add(p, 0n), Nat.add(n, 0n)), Nat.add(Nat.add(n, 0n), Nat.add(p, 0n)), _} ==
     T.Frac{Nat.add(p, n), Nat.add(p, n), d} : T.Rat}
  Z.frac_cong(Nat.add(Nat.add(p, 0n), Nat.add(n, 0n)), Nat.add(Nat.add(n, 0n), Nat.add(p, 0n)),
    Nat.add(p, n), Nat.add(p, n), d, unit_sum(p, n),
    Equal.trans(Nat, Nat.add(Nat.add(n, 0n), Nat.add(p, 0n)), Nat.add(n, p), Nat.add(p, n),
      unit_sum(n, p), N.add_comm(n, p)))

def endpoint_zero(+a: T.Rat, +b: T.Rat) -> R.Same(a, S.blend(unit_zero(), a, b)):
  %Equal.sym(T.Rat, A.times(unit_one(), a), a, times_one(a)) :
    R.Same(a, A.plus(_, A.times(unit_zero(), b)))
  %Equal.sym(T.Rat, A.times(unit_zero(), b), T.Frac{0n, 0n, rem(b)}, zero_times(b)) :
    R.Same(a, A.plus(a, _))
  right_zero(a, rem(b))

def endpoint_one(+a: T.Rat, +b: T.Rat) -> R.Same(b, S.blend(unit_one(), a, b)):
  %Equal.sym(T.Rat, A.times(unit_one(), b), b, times_one(b)) :
    R.Same(b, A.plus(A.times(T.Frac{1n, 1n, 0n}, a), _))
  %Equal.sym(T.Rat, A.times(T.Frac{1n, 1n, 0n}, a), T.Frac{balance_mass(a), balance_mass(a), rem(a)}, balanced_unit_times(a)) :
    R.Same(b, A.plus(_, b))
  left_balance(b, rem(a), balance_mass(a))

def affine_zero(l: T.Leg) -> R.SamePoint(E.from(l), S.affine(l, unit_zero())):
  T.Leg{T.Point{x, y, z}, T.Point{u, v, w}} = l
  (endpoint_zero(x, u), (endpoint_zero(y, v), endpoint_zero(z, w)))

def affine_one(l: T.Leg) -> R.SamePoint(E.to(l), S.affine(l, unit_one())):
  T.Leg{T.Point{x, y, z}, T.Point{u, v, w}} = l
  (endpoint_one(x, u), (endpoint_one(y, v), endpoint_one(z, w)))
