import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_ops.bend as G
import ./proof_support_order.bend as O

def credit(r: T.Rat) -> Nat:
  T.Frac{p, _, _} = r
  p

def debit(r: T.Rat) -> Nat:
  T.Frac{_, n, _} = r
  n

def Parts(r: T.Rat, p: Nat, n: Nat, d: Nat) -> Type:
  Pair({credit(r) == p : Nat}, Pair({debit(r) == n : Nat}, {R.denominator(r) == d : Nat}))

def literal_parts(+p: Nat, +n: Nat, +d: Nat) -> Parts(T.Frac{p, n, d}, p, n, 1n+d):
  ({==}, ({==}, {==}))

def plus_credit(a: T.Rat, b: T.Rat) ->
    {credit(A.plus(a, b)) == Nat.add(Nat.mul(credit(a), R.denominator(b)), Nat.mul(credit(b), R.denominator(a))) : Nat}:
  T.Frac{p, n, +d} = a
  T.Frac{u, v, +e} = b
  %N.add_comm(d, 1n) : {credit(A.plus(T.Frac{p, n, d}, T.Frac{u, v, e})) == Nat.add(Nat.mul(p, 1n+e), Nat.mul(u, _)) : Nat}
  %N.add_comm(e, 1n) : {credit(A.plus(T.Frac{p, n, d}, T.Frac{u, v, e})) == Nat.add(Nat.mul(p, _), Nat.mul(u, Nat.add(d, 1n))) : Nat}
  {==}

def plus_debit(a: T.Rat, b: T.Rat) ->
    {debit(A.plus(a, b)) == Nat.add(Nat.mul(debit(a), R.denominator(b)), Nat.mul(debit(b), R.denominator(a))) : Nat}:
  T.Frac{p, n, +d} = a
  T.Frac{u, v, +e} = b
  %N.add_comm(d, 1n) : {debit(A.plus(T.Frac{p, n, d}, T.Frac{u, v, e})) == Nat.add(Nat.mul(n, 1n+e), Nat.mul(v, _)) : Nat}
  %N.add_comm(e, 1n) : {debit(A.plus(T.Frac{p, n, d}, T.Frac{u, v, e})) == Nat.add(Nat.mul(n, _), Nat.mul(v, Nat.add(d, 1n))) : Nat}
  {==}

def plus_den(a: T.Rat, b: T.Rat) ->
    {R.denominator(A.plus(a, b)) == Nat.mul(R.denominator(a), R.denominator(b)) : Nat}:
  T.Frac{_, _, +d} = a
  T.Frac{_, _, +e} = b
  %Equal.sym(Nat, Nat.add(d, 1n), 1n+d, N.add_comm(d, 1n)) : {1n+Nat.sub(Nat.mul(_, Nat.add(e, 1n)), 1n) == Nat.mul(1n+d, 1n+e) : Nat}
  %Equal.sym(Nat, Nat.add(e, 1n), 1n+e, N.add_comm(e, 1n)) : {1n+Nat.sub(Nat.mul(1n+d, _), 1n) == Nat.mul(1n+d, 1n+e) : Nat}
  G.product_den(d, e)

def times_den(a: T.Rat, b: T.Rat) ->
    {R.denominator(A.times(a, b)) == Nat.mul(R.denominator(a), R.denominator(b)) : Nat}:
  T.Frac{_, _, +d} = a
  T.Frac{_, _, +e} = b
  %Equal.sym(Nat, Nat.add(d, 1n), 1n+d, N.add_comm(d, 1n)) : {1n+Nat.sub(Nat.mul(_, Nat.add(e, 1n)), 1n) == Nat.mul(1n+d, 1n+e) : Nat}
  %Equal.sym(Nat, Nat.add(e, 1n), 1n+e, N.add_comm(e, 1n)) : {1n+Nat.sub(Nat.mul(1n+d, _), 1n) == Nat.mul(1n+d, 1n+e) : Nat}
  G.product_den(d, e)

def times_credit(a: T.Rat, b: T.Rat) ->
    {credit(A.times(a, b)) == Nat.add(Nat.mul(credit(a), credit(b)), Nat.mul(debit(a), debit(b))) : Nat}:
  T.Frac{_, _, _} = a
  T.Frac{_, _, _} = b
  {==}

def times_debit(a: T.Rat, b: T.Rat) ->
    {debit(A.times(a, b)) == Nat.add(Nat.mul(credit(a), debit(b)), Nat.mul(debit(a), credit(b))) : Nat}:
  T.Frac{_, _, _} = a
  T.Frac{_, _, _} = b
  {==}

def neg_credit(a: T.Rat) -> {credit(A.negative(a)) == debit(a) : Nat}:
  T.Frac{_, _, _} = a
  {==}

def neg_debit(a: T.Rat) -> {debit(A.negative(a)) == credit(a) : Nat}:
  T.Frac{_, _, _} = a
  {==}

def neg_den(a: T.Rat) -> {R.denominator(A.negative(a)) == R.denominator(a) : Nat}:
  T.Frac{_, _, _} = a
  {==}

def exact_parts(+r: T.Rat) -> Parts(r, credit(r), debit(r), R.denominator(r)):
  ({==}, ({==}, {==}))

def add_parts(+a: T.Rat, +b: T.Rat) ->
    Parts(A.plus(a, b), Nat.add(Nat.mul(credit(a), R.denominator(b)), Nat.mul(credit(b), R.denominator(a))),
      Nat.add(Nat.mul(debit(a), R.denominator(b)), Nat.mul(debit(b), R.denominator(a))),
      Nat.mul(R.denominator(a), R.denominator(b))):
  (plus_credit(a, b), (plus_debit(a, b), plus_den(a, b)))

def mul_parts(+a: T.Rat, +b: T.Rat) ->
    Parts(A.times(a, b), Nat.add(Nat.mul(credit(a), credit(b)), Nat.mul(debit(a), debit(b))),
      Nat.add(Nat.mul(credit(a), debit(b)), Nat.mul(debit(a), credit(b))),
      Nat.mul(R.denominator(a), R.denominator(b))):
  (times_credit(a, b), (times_debit(a, b), times_den(a, b)))

def negative_parts(+a: T.Rat) -> Parts(A.negative(a), debit(a), credit(a), R.denominator(a)):
  (neg_credit(a), (neg_debit(a), neg_den(a)))

def Transport(r: T.Rat) -> Type:
  {R.numerator(r) == R.SpecNum{credit(r), debit(r)} : R.SpecNumerator}

def numerator_parts(r: T.Rat) -> Transport(r):
  T.Frac{_, _, _} = r
  {==}

def cross_once(+a: T.Rat, +b: T.Rat) ->
    {R.cleared_pair(a, b) ==
      R.CrossSums{Nat.add(Nat.mul(R.denominator(b), credit(a)), Nat.mul(R.denominator(a), debit(b))),
        Nat.add(Nat.mul(R.denominator(b), debit(a)), Nat.mul(R.denominator(a), credit(b)))} : R.SpecCrossSums}:
  %Equal.sym(R.SpecNumerator, R.numerator(a), R.SpecNum{credit(a), debit(a)}, numerator_parts(a)) :
    {R.cross_sums(R.scale(_, R.denominator(b)), R.scale(R.numerator(b), R.denominator(a))) ==
       R.CrossSums{Nat.add(Nat.mul(R.denominator(b), credit(a)), Nat.mul(R.denominator(a), debit(b))),
        Nat.add(Nat.mul(R.denominator(b), debit(a)), Nat.mul(R.denominator(a), credit(b)))} : R.SpecCrossSums}
  %Equal.sym(R.SpecNumerator, R.numerator(b), R.SpecNum{credit(b), debit(b)}, numerator_parts(b)) :
    {R.cross_sums(R.scale(R.SpecNum{credit(a), debit(a)}, R.denominator(b)), R.scale(_, R.denominator(a))) ==
       R.CrossSums{Nat.add(Nat.mul(R.denominator(b), credit(a)), Nat.mul(R.denominator(a), debit(b))),
        Nat.add(Nat.mul(R.denominator(b), debit(a)), Nat.mul(R.denominator(a), credit(b)))} : R.SpecCrossSums}
  {==}

def same_by_cross(+a: T.Rat, +b: T.Rat,
    eq: {Nat.add(Nat.mul(R.denominator(b), credit(a)), Nat.mul(R.denominator(a), debit(b))) ==
         Nat.add(Nat.mul(R.denominator(b), debit(a)), Nat.mul(R.denominator(a), credit(b))) : Nat}) -> R.Same(a, b):
  %Equal.sym(R.SpecCrossSums, R.cleared_pair(a, b),
    R.CrossSums{Nat.add(Nat.mul(R.denominator(b), credit(a)), Nat.mul(R.denominator(a), debit(b))),
      Nat.add(Nat.mul(R.denominator(b), debit(a)), Nat.mul(R.denominator(a), credit(b)))}, cross_once(a, b)) :
    R.balanced(_)
  eq

def apply_parts(+r: T.Rat, -p: Nat, -n: Nat, -d: Nat, all: Parts(r, p, n, d),
    -F: Nat -> Nat -> Nat -> Type, base: F(credit(r), debit(r), R.denominator(r))) -> F(p, n, d):
  (cp, (cn, cd)) = all
  %cp : F(_, n, d)
  %cn : F(credit(r), _, d)
  %cd : F(credit(r), debit(r), _)
  base

def plus_via(+a: T.Rat, +b: T.Rat, -p: Nat, -n: Nat, -d: Nat, -u: Nat, -v: Nat, -e: Nat,
    sa: Parts(a, p, n, d), sb: Parts(b, u, v, e)) ->
    Parts(A.plus(a, b), Nat.add(Nat.mul(p, e), Nat.mul(u, d)), Nat.add(Nat.mul(n, e), Nat.mul(v, d)), Nat.mul(d, e)):
  apply_parts(b, u, v, e, sb,
    r => s => f => Parts(A.plus(a, b), Nat.add(Nat.mul(p, f), Nat.mul(r, d)),
      Nat.add(Nat.mul(n, f), Nat.mul(s, d)), Nat.mul(d, f)),
    apply_parts(a, p, n, d, sa,
      r => s => f => Parts(A.plus(a, b), Nat.add(Nat.mul(r, R.denominator(b)), Nat.mul(credit(b), f)),
         Nat.add(Nat.mul(s, R.denominator(b)), Nat.mul(debit(b), f)), Nat.mul(f, R.denominator(b))),
      add_parts(a, b)))

def times_via(+a: T.Rat, +b: T.Rat, -p: Nat, -n: Nat, -d: Nat, -u: Nat, -v: Nat, -e: Nat,
    sa: Parts(a, p, n, d), sb: Parts(b, u, v, e)) ->
    Parts(A.times(a, b), Nat.add(Nat.mul(p, u), Nat.mul(n, v)), Nat.add(Nat.mul(p, v), Nat.mul(n, u)), Nat.mul(d, e)):
  apply_parts(b, u, v, e, sb,
    r => s => f => Parts(A.times(a, b), Nat.add(Nat.mul(p, r), Nat.mul(n, s)),
      Nat.add(Nat.mul(p, s), Nat.mul(n, r)), Nat.mul(d, f)),
    apply_parts(a, p, n, d, sa,
      r => s => f => Parts(A.times(a, b), Nat.add(Nat.mul(r, credit(b)), Nat.mul(s, debit(b))),
         Nat.add(Nat.mul(r, debit(b)), Nat.mul(s, credit(b))), Nat.mul(f, R.denominator(b))),
      mul_parts(a, b)))

def neg_via(+a: T.Rat, -p: Nat, -n: Nat, -d: Nat, sa: Parts(a, p, n, d)) ->
    Parts(A.negative(a), n, p, d):
  apply_parts(a, p, n, d, sa, r => s => f => Parts(A.negative(a), s, r, f), negative_parts(a))

def minus_via(+a: T.Rat, +b: T.Rat, -p: Nat, -n: Nat, -d: Nat, -u: Nat, -v: Nat, -e: Nat,
    sa: Parts(a, p, n, d), sb: Parts(b, u, v, e)) ->
    Parts(A.minus(a, b), Nat.add(Nat.mul(p, e), Nat.mul(v, d)), Nat.add(Nat.mul(n, e), Nat.mul(u, d)), Nat.mul(d, e)):
  plus_via(a, A.negative(b), p, n, d, v, u, e, sa, neg_via(b, u, v, e, sb))

def ArithmeticBalance(p: Nat, n: Nat, d: Nat, u: Nat, v: Nat, e: Nat) -> Type:
  {Nat.add(Nat.mul(e, p), Nat.mul(d, v)) == Nat.add(Nat.mul(e, n), Nat.mul(d, u)) : Nat}

def same_via(+a: T.Rat, +b: T.Rat, +p: Nat, +n: Nat, +d: Nat, +u: Nat, +v: Nat, +e: Nat,
    sa: Parts(a, p, n, d), sb: Parts(b, u, v, e),
    equation: ArithmeticBalance(p, n, d, u, v, e)) -> R.Same(a, b):
  (cp, (cn, cd)) = sa
  (bp, (bn, bd)) = sb
  same_by_cross(a, b,
    %Equal.sym(Nat, credit(a), p, cp) : ArithmeticBalance(_, debit(a), R.denominator(a), credit(b), debit(b), R.denominator(b))
    %Equal.sym(Nat, debit(a), n, cn) : ArithmeticBalance(p, _, R.denominator(a), credit(b), debit(b), R.denominator(b))
    %Equal.sym(Nat, R.denominator(a), d, cd) : ArithmeticBalance(p, n, _, credit(b), debit(b), R.denominator(b))
    %Equal.sym(Nat, credit(b), u, bp) : ArithmeticBalance(p, n, d, _, debit(b), R.denominator(b))
    %Equal.sym(Nat, debit(b), v, bn) : ArithmeticBalance(p, n, d, u, _, R.denominator(b))
    %Equal.sym(Nat, R.denominator(b), e, bd) : ArithmeticBalance(p, n, d, u, v, _)
    equation)
