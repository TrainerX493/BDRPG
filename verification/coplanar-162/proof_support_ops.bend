import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_rational_adequacy.bend as Q
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_order.bend as O

def balance_self(n: R.SpecNumerator) -> R.balanced(R.cross_sums(n, n)):
  R.SpecNum{p, q} = n
  N.add_comm(p, q)

def addition_components(+p: Nat, +n: Nat, +u: Nat, +v: Nat, +da: Nat, +db: Nat, +dc: Nat) ->
    {R.sum(R.scale(R.SpecNum{p, n}, Nat.mul(db, dc)), R.scale(R.SpecNum{u, v}, Nat.mul(da, dc))) ==
     R.scale(R.SpecNum{Nat.add(Nat.mul(p, db), Nat.mul(u, da)), Nat.add(Nat.mul(n, db), Nat.mul(v, da))}, dc) :
     R.SpecNumerator}:
  O.numerator_eq(Nat.add(Nat.mul(Nat.mul(db, dc), p), Nat.mul(Nat.mul(da, dc), u)),
    Nat.add(Nat.mul(Nat.mul(db, dc), n), Nat.mul(Nat.mul(da, dc), v)),
    Nat.mul(dc, Nat.add(Nat.mul(p, db), Nat.mul(u, da))), Nat.mul(dc, Nat.add(Nat.mul(n, db), Nat.mul(v, da))),
    M.reweight_pair(p, u, da, db, dc), M.reweight_pair(n, v, da, db, dc))

def add_shape(a: T.Rat, b: T.Rat, +da: Nat, +db: Nat) -> T.Rat:
  T.Frac{p, n, _} = a
  T.Frac{u, v, _} = b
  T.Frac{Nat.add(Nat.mul(p, db), Nat.mul(u, da)), Nat.add(Nat.mul(n, db), Nat.mul(v, da)),
    Nat.sub(Nat.mul(da, db), 1n)}

def add_shape_exact(+a: T.Rat, +b: T.Rat) ->
    {A.plus(a, b) == add_shape(a, b, R.denominator(a), R.denominator(b)) : T.Rat}:
  T.Frac{_, _, +d} = a
  T.Frac{_, _, +e} = b
  %N.add_comm(d, 1n) : {A.plus(a, b) == add_shape(a, b, _, 1n+e) : T.Rat}
  %N.add_comm(e, 1n) : {A.plus(a, b) == add_shape(a, b, Nat.add(d, 1n), _) : T.Rat}
  {==}

def sub_zero(a: Nat) -> {Nat.sub(a, 0n) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+_:
      {==}

def product_den(+a: Nat, +b: Nat) ->
    {1n+Nat.sub(Nat.mul(1n+a, 1n+b), 1n) == Nat.mul(1n+a, 1n+b) : Nat}:
  Equal.cong(Nat, Nat, x => 1n+x, Nat.sub(Nat.add(b, Nat.mul(a, 1n+b)), 0n),
    Nat.add(b, Nat.mul(a, 1n+b)), sub_zero(Nat.add(b, Nat.mul(a, 1n+b))))

def add_reference(+a: T.Rat, +b: T.Rat) -> R.Addition(a, b, add_shape(a, b, R.denominator(a), R.denominator(b))):
  T.Frac{+p, +n, +d} = a
  T.Frac{+u, +v, +e} = b
  +da: Nat = 1n+d
  +db: Nat = 1n+e
  +dc = Nat.mul(da, db)
  +out = R.scale(R.SpecNum{Nat.add(Nat.mul(p, db), Nat.mul(u, da)),
      Nat.add(Nat.mul(n, db), Nat.mul(v, da))}, dc)
  %Equal.sym(Nat, 1n+Nat.sub(dc, 1n), dc, product_den(d, e)) :
    R.balanced(R.cross_sums(R.sum(R.scale(R.SpecNum{p, n}, Nat.mul(db, _)), R.scale(R.SpecNum{u, v}, Nat.mul(da, _))), out))
  %Equal.sym(R.SpecNumerator, R.sum(R.scale(R.SpecNum{p, n}, Nat.mul(db, dc)), R.scale(R.SpecNum{u, v}, Nat.mul(da, dc))),
      out, addition_components(p, n, u, v, da, db, dc)) : R.balanced(R.cross_sums(_, out))
  balance_self(out)

def exact_addition(+a: T.Rat, +b: T.Rat) -> R.Addition(a, b, A.plus(a, b)):
  %Equal.sym(T.Rat, A.plus(a, b), add_shape(a, b, R.denominator(a), R.denominator(b)), add_shape_exact(a, b)) :
    R.Addition(a, b, _)
  add_reference(a, b)

def exact_subtraction(a: T.Rat, +b: T.Rat) -> R.Subtraction(a, b, A.minus(a, b)):
  T.Frac{_, _, _} = b
  exact_addition(a, A.negative(b))

def stamp(n: R.SpecNumerator, d: Nat) -> T.Rat:
  R.SpecNum{p, q} = n
  T.Frac{p, q, d}

def mul_shape(a: T.Rat, b: T.Rat, da: Nat, db: Nat) -> T.Rat:
  stamp(R.product(R.numerator(a), R.numerator(b)), Nat.sub(Nat.mul(da, db), 1n))

def mul_shape_exact(+a: T.Rat, +b: T.Rat) ->
    {A.times(a, b) == mul_shape(a, b, R.denominator(a), R.denominator(b)) : T.Rat}:
  T.Frac{_, _, +d} = a
  T.Frac{_, _, +e} = b
  %N.add_comm(d, 1n) : {A.times(a, b) == mul_shape(a, b, _, 1n+e) : T.Rat}
  %N.add_comm(e, 1n) : {A.times(a, b) == mul_shape(a, b, Nat.add(d, 1n), _) : T.Rat}
  {==}

def mul_reference(+a: T.Rat, +b: T.Rat) -> R.Multiplication(a, b, mul_shape(a, b, R.denominator(a), R.denominator(b))):
  T.Frac{_, _, +d} = a
  T.Frac{_, _, +e} = b
  +dc = Nat.mul(1n+d, 1n+e)
  +prod = R.product(R.numerator(a), R.numerator(b))
  %Equal.sym(Nat, 1n+Nat.sub(dc, 1n), dc, product_den(d, e)) :
    R.balanced(R.cross_sums(R.scale(prod, _), R.scale(prod, dc)))
  balance_self(R.scale(prod, dc))

def exact_multiplication(+a: T.Rat, +b: T.Rat) -> R.Multiplication(a, b, A.times(a, b)):
  %Equal.sym(T.Rat, A.times(a, b), mul_shape(a, b, R.denominator(a), R.denominator(b)), mul_shape_exact(a, b)) :
    R.Multiplication(a, b, _)
  mul_reference(a, b)

def operations(+a: T.Rat, +b: T.Rat) -> Q.Operation(a, b):
  (exact_addition(a, b), (exact_subtraction(a, b), exact_multiplication(a, b)))
