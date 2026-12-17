import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_order_nat.bend as O
import ./proof_support_primitives.bend as P

def numerator_eq(-p: Nat, -n: Nat, -q: Nat, -m: Nat, credit: {p == q : Nat}, debit: {n == m : Nat}) ->
    {R.SpecNum{p, n} == R.SpecNum{q, m} : R.SpecNumerator}:
  %credit : {R.SpecNum{p, n} == R.SpecNum{_, m} : R.SpecNumerator}
  %debit : {R.SpecNum{p, n} == R.SpecNum{p, _} : R.SpecNumerator}
  {==}

def cross_eq(-a: Nat, -b: Nat, -x: Nat, -y: Nat, l: {a == x : Nat}, r: {b == y : Nat}) ->
    {R.CrossSums{a, b} == R.CrossSums{x, y} : R.SpecCrossSums}:
  %l : {R.CrossSums{a, b} == R.CrossSums{_, y} : R.SpecCrossSums}
  %r : {R.CrossSums{a, b} == R.CrossSums{a, _} : R.SpecCrossSums}
  {==}

def scale_cross(c: R.SpecCrossSums, +d: Nat) -> R.SpecCrossSums:
  R.CrossSums{l, r} = c
  R.CrossSums{Nat.mul(d, l), Nat.mul(d, r)}

def scale_twice_nat(+n: Nat, +d: Nat, +f: Nat) ->
    {Nat.mul(Nat.mul(d, f), n) == Nat.mul(f, Nat.mul(d, n)) : Nat}:
  %N.mul_comm(f, d) : {Nat.mul(_, n) == Nat.mul(f, Nat.mul(d, n)) : Nat}
  M.mul_assoc(f, d, n)

def scale_twice(n: R.SpecNumerator, +d: Nat, +f: Nat) ->
    {R.scale(n, Nat.mul(d, f)) == R.scale(R.scale(n, d), f) : R.SpecNumerator}:
  R.SpecNum{p, q} = n
  numerator_eq(Nat.mul(Nat.mul(d, f), p), Nat.mul(Nat.mul(d, f), q),
    Nat.mul(f, Nat.mul(d, p)), Nat.mul(f, Nat.mul(d, q)),
    scale_twice_nat(p, d, f), scale_twice_nat(q, d, f))

def move_scale(a: R.SpecNumerator, b: R.SpecNumerator, +f: Nat) ->
    {R.cross_sums(R.scale(a, f), R.scale(b, f)) == scale_cross(R.cross_sums(a, b), f) : R.SpecCrossSums}:
  R.SpecNum{ap, an} = a
  R.SpecNum{bp, bn} = b
  cross_eq(Nat.add(Nat.mul(f, ap), Nat.mul(f, bn)), Nat.add(Nat.mul(f, an), Nat.mul(f, bp)),
    Nat.mul(f, Nat.add(ap, bn)), Nat.mul(f, Nat.add(an, bp)),
    Equal.sym(Nat, Nat.mul(f, Nat.add(ap, bn)), Nat.add(Nat.mul(f, ap), Nat.mul(f, bn)), M.mul_distrib_right(f, ap, bn)),
    Equal.sym(Nat, Nat.mul(f, Nat.add(an, bp)), Nat.add(Nat.mul(f, an), Nat.mul(f, bp)), M.mul_distrib_right(f, an, bp)))

# Numerator of a over the common denominator da*db*dc; no cancellation here.
def widen(a: T.Rat, b: T.Rat, c: T.Rat) -> R.SpecNumerator:
  R.scale(R.numerator(a), Nat.mul(R.denominator(b), R.denominator(c)))

def widen_swap(+a: T.Rat, +b: T.Rat, +c: T.Rat) ->
    {widen(a, b, c) == widen(a, c, b) : R.SpecNumerator}:
  Equal.cong(Nat, R.SpecNumerator, k => R.scale(R.numerator(a), k),
    Nat.mul(R.denominator(b), R.denominator(c)), Nat.mul(R.denominator(c), R.denominator(b)),
    N.mul_comm(R.denominator(b), R.denominator(c)))

def wide_cross(+a: T.Rat, +b: T.Rat, +c: T.Rat) ->
    {R.cross_sums(widen(a, b, c), widen(b, a, c)) ==
     scale_cross(R.cleared_pair(a, b), R.denominator(c)) : R.SpecCrossSums}:
  %Equal.sym(R.SpecNumerator, widen(a, b, c), R.scale(R.scale(R.numerator(a), R.denominator(b)), R.denominator(c)),
      scale_twice(R.numerator(a), R.denominator(b), R.denominator(c))) :
    {R.cross_sums(_, widen(b, a, c)) == scale_cross(R.cleared_pair(a, b), R.denominator(c)) : R.SpecCrossSums}
  %Equal.sym(R.SpecNumerator, widen(b, a, c), R.scale(R.scale(R.numerator(b), R.denominator(a)), R.denominator(c)),
      scale_twice(R.numerator(b), R.denominator(a), R.denominator(c))) :
    {R.cross_sums(R.scale(R.scale(R.numerator(a), R.denominator(b)), R.denominator(c)), _) ==
       scale_cross(R.cleared_pair(a, b), R.denominator(c)) : R.SpecCrossSums}
  move_scale(R.scale(R.numerator(a), R.denominator(b)), R.scale(R.numerator(b), R.denominator(a)), R.denominator(c))

def scale_cross_gap(c: R.SpecCrossSums, f: Nat, pass: R.nonnegative_gap(c)) ->
    R.nonnegative_gap(scale_cross(c, 1n+f)):
  R.CrossSums{l, r} = c
  O.gap_scale(l, r, f, pass)

def descale_cross_gap(c: R.SpecCrossSums, f: Nat, pass: R.nonnegative_gap(scale_cross(c, 1n+f))) ->
    R.nonnegative_gap(c):
  R.CrossSums{l, r} = c
  O.gap_descale(l, r, f, pass)

def widen_le(+a: T.Rat, +b: T.Rat, +c: T.Rat, pass: R.AtMost(a, b)) ->
    R.nonnegative_gap(R.cross_sums(widen(a, b, c), widen(b, a, c))):
  T.Frac{_, _, +f} = c
  %Equal.sym(R.SpecCrossSums, R.cross_sums(widen(a, b, c), widen(b, a, c)), scale_cross(R.cleared_pair(a, b), 1n+f),
      wide_cross(a, b, c)) : R.nonnegative_gap(_)
  scale_cross_gap(R.cleared_pair(a, b), f, pass)

def wider_given(+a: T.Rat, +b: T.Rat, +c: T.Rat,
    pass: R.nonnegative_gap(R.cross_sums(widen(a, b, c), widen(b, a, c)))) ->
    R.nonnegative_gap(scale_cross(R.cleared_pair(a, b), R.denominator(c))):
  %wide_cross(a, b, c) : R.nonnegative_gap(_)
  pass

def unwind_le(+a: T.Rat, +b: T.Rat, +c: T.Rat, pass: R.nonnegative_gap(R.cross_sums(widen(a, b, c), widen(b, a, c)))) ->
    R.AtMost(a, b):
  T.Frac{_, _, +f} = c
  descale_cross_gap(R.cleared_pair(a, b), f, wider_given(a, b, c, pass))

def chain_numerators(a: R.SpecNumerator, b: R.SpecNumerator, c: R.SpecNumerator,
    ab: R.nonnegative_gap(R.cross_sums(a, b)), bc: R.nonnegative_gap(R.cross_sums(b, c))) ->
    R.nonnegative_gap(R.cross_sums(a, c)):
  R.SpecNum{ap, an} = a
  R.SpecNum{bp, bn} = b
  R.SpecNum{cp, cn} = c
  O.signed_gap_trans(ap, an, bp, bn, cp, cn, ab, bc)

def middle_result(+a: T.Rat, +b: T.Rat, +c: T.Rat, bc: R.AtMost(b, c)) ->
    R.nonnegative_gap(R.cross_sums(widen(b, a, c), widen(c, a, b))):
  %widen_swap(b, c, a) : R.nonnegative_gap(R.cross_sums(_, widen(c, a, b)))
  %widen_swap(c, b, a) : R.nonnegative_gap(R.cross_sums(widen(b, c, a), _))
  widen_le(b, c, a, bc)

def final_wide(+a: T.Rat, +b: T.Rat, +c: T.Rat, ab: R.AtMost(a, b), bc: R.AtMost(b, c)) ->
    R.nonnegative_gap(R.cross_sums(widen(a, c, b), widen(c, a, b))):
  %widen_swap(a, b, c) : R.nonnegative_gap(R.cross_sums(_, widen(c, a, b)))
  chain_numerators(widen(a, b, c), widen(b, a, c), widen(c, a, b), widen_le(a, b, c, ab), middle_result(a, b, c, bc))

def le_trans(+a: T.Rat, +b: T.Rat, +c: T.Rat, ab: R.AtMost(a, b), bc: R.AtMost(b, c)) -> R.AtMost(a, c):
  unwind_le(a, c, b, final_wide(a, b, c, ab, bc))

def flip_cross(c: R.SpecCrossSums) -> R.SpecCrossSums:
  R.CrossSums{l, r} = c
  R.CrossSums{r, l}

def cross_flip(a: R.SpecNumerator, b: R.SpecNumerator) ->
    {R.cross_sums(b, a) == flip_cross(R.cross_sums(a, b)) : R.SpecCrossSums}:
  R.SpecNum{ap, an} = a
  R.SpecNum{bp, bn} = b
  cross_eq(Nat.add(bp, an), Nat.add(bn, ap), Nat.add(an, bp), Nat.add(ap, bn),
    N.add_comm(bp, an), N.add_comm(bn, ap))

def flip_pair(+a: T.Rat, +b: T.Rat) -> {R.cleared_pair(b, a) == flip_cross(R.cleared_pair(a, b)) : R.SpecCrossSums}:
  cross_flip(R.scale(R.numerator(a), R.denominator(b)), R.scale(R.numerator(b), R.denominator(a)))

def cross_same_gaps(c: R.SpecCrossSums, equals: R.balanced(c)) ->
    Pair(R.nonnegative_gap(c), R.nonnegative_gap(flip_cross(c))):
  R.CrossSums{+l, r} = c
  %equals : Pair(N.Gap(l, _), N.Gap(_, l))
  ((0n, N.add_zero(l)), (0n, N.add_zero(l)))

def same_orders(+a: T.Rat, +b: T.Rat, equals: R.Same(a, b)) -> Pair(R.AtMost(a, b), R.AtMost(b, a)):
  %Equal.sym(R.SpecCrossSums, R.cleared_pair(b, a), flip_cross(R.cleared_pair(a, b)), flip_pair(a, b)) :
    Pair(R.AtMost(a, b), R.nonnegative_gap(_))
  cross_same_gaps(R.cleared_pair(a, b), equals)

def nat_antisym(a: Nat, b: Nat, ab: {Nat.is_le(a, b) == True{} : Bool}, ba: {Nat.is_le(b, a) == True{} : Bool}) ->
    {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, N.false_not_true(ba))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, N.false_not_true(ab))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, x => 1n+x, p, q, nat_antisym(p, q, ab, ba))

def cross_antisym(c: R.SpecCrossSums, ab: R.nonnegative_gap(c), ba: R.nonnegative_gap(flip_cross(c))) -> R.balanced(c):
  R.CrossSums{+l, +r} = c
  nat_antisym(l, r, N.le_complete(l, r, ab), N.le_complete(r, l, ba))

def reverse_gap(+a: T.Rat, +b: T.Rat, ba: R.AtMost(b, a)) -> R.nonnegative_gap(flip_cross(R.cleared_pair(a, b))):
  %flip_pair(a, b) : R.nonnegative_gap(_)
  ba

def le_antisym(+a: T.Rat, +b: T.Rat, ab: R.AtMost(a, b), ba: R.AtMost(b, a)) -> R.Same(a, b):
  cross_antisym(R.cleared_pair(a, b), ab, reverse_gap(a, b, ba))

def same_chain(+a: T.Rat, +b: T.Rat, +c: T.Rat, r: Pair(R.AtMost(a, b), R.AtMost(b, a)),
    s: Pair(R.AtMost(b, c), R.AtMost(c, b))) -> R.Same(a, c):
  (ab, ba) = r
  (bc, cb) = s
  le_antisym(a, c, le_trans(a, b, c, ab, bc), le_trans(c, b, a, cb, ba))

def same_trans(+a: T.Rat, +b: T.Rat, +c: T.Rat, ab: R.Same(a, b), bc: R.Same(b, c)) -> R.Same(a, c):
  same_chain(a, b, c, same_orders(a, b, ab), same_orders(b, c, bc))

def antisym_reversed(+a: T.Rat, +b: T.Rat, pass: Pair(R.AtMost(a, b), R.AtMost(b, a))) -> R.Same(b, a):
  (ab, ba) = pass
  le_antisym(b, a, ba, ab)

def same_sym(+a: T.Rat, +b: T.Rat, eq: R.Same(a, b)) -> R.Same(b, a):
  antisym_reversed(a, b, same_orders(a, b, eq))

def le_refl(+a: T.Rat) -> R.AtMost(a, a):
  Pair.fst(R.AtMost(a, a), R.AtMost(a, a), same_orders(a, a, P.same_refl(a)))
