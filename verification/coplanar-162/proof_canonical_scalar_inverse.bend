import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as O
import ./proof_support_product_order.bend as M
import ./proof_canonical_centres.bend as C
import ./proof_canonical_rational_parts.bend as F
import ./proof_canonical_affine_operations.bend as G
import ./proof_canonical_inverse_operations.bend as Q
import ./proof_canonical_inverse_balance.bend as H

def order_twice(+a: T.Rat, +b: T.Rat, truth: Pair({A.le(a, b) == True{} : Bool}, {A.le(a, b) == True{} : Bool})) ->
    Pair(R.AtMost(a, b), R.AtMost(a, b)):
  (h, t) = truth
  (P.le_sound(a, b, h), P.le_sound(a, b, t))

def copy_order(+a: T.Rat, +b: T.Rat, order: R.AtMost(a, b)) -> Pair(R.AtMost(a, b), R.AtMost(a, b)):
  order_twice(a, b, C.copies_true(A.le(a, b), P.le_complete(a, b, order)))

def product_eqs(+a: T.Rat, +b: T.Rat, +k: T.Rat, relations: Pair(R.AtMost(a, b), R.AtMost(b, a)),
    factor: Pair(R.AtMost(A.nat(0n), k), R.AtMost(A.nat(0n), k))) -> R.Same(A.times(a, k), A.times(b, k)):
  (ab, ba) = relations
  (first, last) = factor
  O.le_antisym(A.times(a, k), A.times(b, k), M.multiplied_order(a, b, k, ab, first),
    M.multiplied_order(b, a, k, ba, last))

def scale_equality(+a: T.Rat, +b: T.Rat, +k: T.Rat, same: R.Same(a, b), pos: R.AtMost(A.nat(0n), k)) ->
    R.Same(A.times(a, k), A.times(b, k)):
  product_eqs(a, b, k, O.same_orders(a, b, same), copy_order(A.nat(0n), k, pos))

def commuted_scale_equality(+a: T.Rat, +b: T.Rat, +k: T.Rat, same: R.Same(a, b), pos: R.AtMost(A.nat(0n), k)) ->
    R.Same(A.times(k, a), A.times(k, b)):
  O.same_trans(A.times(k, a), A.times(a, k), A.times(k, b),
    G.times_flip(k, a), O.same_trans(A.times(a, k), A.times(b, k), A.times(k, b),
      scale_equality(a, b, k, same, pos), G.times_flip(b, k)))

def exact_positive(+p: Nat, +d: Nat) -> R.AtMost(A.nat(0n), T.Frac{p, 0n, d}):
  %Equal.sym(Nat, Nat.add(Nat.mul(d, 0n), 0n), Nat.mul(d, 0n), N.add_zero(Nat.mul(d, 0n))) :
    N.Gap(_, Nat.add(Nat.mul(d, 0n), Nat.add(p, 0n)))
  %Equal.sym(Nat, Nat.mul(d, 0n), 0n, N.mul_zero(d)) : N.Gap(_, Nat.add(_, Nat.add(p, 0n)))
  %Equal.sym(Nat, Nat.add(p, 0n), p, N.add_zero(p)) : N.Gap(0n, _)
  (p, {==})

def reciprocal(+g: Nat, +d: Nat) -> R.Same(A.times(T.Frac{1n+g, 0n, d}, T.Frac{1n+d, 0n, g}), A.nat(1n)):
  +p: Nat = 1n+g
  +q: Nat = 1n+d
  +f: T.Rat = T.Frac{p, 0n, d}
  +r: T.Rat = T.Frac{q, 0n, g}
  F.same_via(A.times(f, r), A.nat(1n),
    Nat.add(Nat.mul(p, q), Nat.mul(0n, 0n)), Nat.add(Nat.mul(p, 0n), Nat.mul(0n, q)), Nat.mul(q, p),
    1n, 0n, 1n, F.times_via(f, r, p, 0n, q, q, 0n, p, F.literal_parts(p, 0n, d), F.literal_parts(q, 0n, g)),
    F.literal_parts(1n, 0n, 0n), H.reciprocal_balance(p, q))

def normalize_credit(+p: Nat, +n: Nat, +d: Nat, +g: Nat, normalized: {Nat.add(n, g) == p : Nat}) ->
    R.Same(T.Frac{p, n, d}, T.Frac{g, 0n, d}):
  %normalized : R.Same(T.Frac{_, n, d}, T.Frac{g, 0n, d})
  F.same_via(T.Frac{Nat.add(n, g), n, d}, T.Frac{g, 0n, d}, Nat.add(n, g), n, 1n+d, g, 0n, 1n+d,
    F.literal_parts(Nat.add(n, g), n, d), F.literal_parts(g, 0n, d), H.sign_balance(n, g, 1n+d))

def Inverse(-r: T.Rat) -> Type:
  Exists(T.Rat, inv => Pair(R.AtMost(A.nat(0n), inv), R.Same(A.times(r, inv), A.nat(1n))))

def inverted(+p: Nat, +n: Nat, +d: Nat, +g: Nat, normalized: {Nat.add(n, 1n+g) == p : Nat}) ->
    Inverse(T.Frac{p, n, d}):
  +v: T.Rat = T.Frac{p, n, d}
  +simple: T.Rat = T.Frac{1n+g, 0n, d}
  +factor: T.Rat = T.Frac{1n+d, 0n, g}
  (factor,
    (exact_positive(1n+d, g),
     O.same_trans(A.times(v, factor), A.times(simple, factor), A.nat(1n),
       scale_equality(v, simple, factor, normalize_credit(p, n, d, 1n+g, normalized), exact_positive(1n+d, g)),
       reciprocal(g, d))))

def zero_frac(d: Nat) -> R.Same(T.Frac{0n, 0n, d}, A.nat(0n)):
  {==}

def zero_contradiction(+p: Nat, +n: Nat, +d: Nat, normalized: {Nat.add(n, 0n) == p : Nat},
    differs: {A.eq(T.Frac{p, n, d}, A.nat(0n)) == False{} : Bool}) -> Empty:
  +v: T.Rat = T.Frac{p, n, d}
  N.false_not_true(Equal.trans(Bool, False{}, A.eq(v, A.nat(0n)), True{},
    Equal.sym(Bool, A.eq(v, A.nat(0n)), False{}, differs), P.eq_complete(v, A.nat(0n),
      O.same_trans(v, T.Frac{0n, 0n, d}, A.nat(0n), normalize_credit(p, n, d, 0n, normalized), zero_frac(d)))))

def positive_piece(g: Nat, +p: Nat, +n: Nat, +d: Nat, normalized: {Nat.add(n, g) == p : Nat},
    differs: {A.eq(T.Frac{p, n, d}, A.nat(0n)) == False{} : Bool}) -> Inverse(T.Frac{p, n, d}):
  match g:
    case 0n:
      Empty.absurd(Inverse(T.Frac{p, n, d}), zero_contradiction(p, n, d, normalized, differs))
    case 1n+q:
      inverted(p, n, d, q, normalized)

def positive_gap(+p: Nat, +n: Nat, +d: Nat, nonneg: N.Gap(n, p),
    differs: {A.eq(T.Frac{p, n, d}, A.nat(0n)) == False{} : Bool}) -> Inverse(T.Frac{p, n, d}):
  (g, found) = nonneg
  positive_piece(g, p, n, d, found, differs)

def actual_inverse(r: T.Rat, nonneg: R.AtMost(A.nat(0n), r),
    differs: {A.eq(r, A.nat(0n)) == False{} : Bool}) -> Inverse(r):
  T.Frac{+p, +n, +d} = r
  positive_gap(p, n, d, M.nonnegative_fields(p, n, d, nonneg), differs)


def product_cancel(+x: T.Rat, +r: T.Rat, +inv: T.Rat, x0: R.AtMost(A.nat(0n), x),
    exact: R.Same(A.times(r, inv), A.nat(1n))) -> R.Same(A.times(A.times(x, inv), r), x):
  +result = A.times(A.times(x, inv), r)
  +target = A.times(x, A.times(inv, r))
  O.same_trans(result, target, x, Q.product_assoc_exact(x, inv, r),
    O.same_trans(target, A.times(x, A.nat(1n)), x,
      commuted_scale_equality(A.times(inv, r), A.nat(1n), x,
        O.same_trans(A.times(inv, r), A.times(r, inv), A.nat(1n), G.times_flip(inv, r), exact), x0),
      Q.product_one_exact(x)))
