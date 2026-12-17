import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as H
import ./proof_support_sum_order.bend as J
import ./proof_support_product_order.bend as M
import ./proof_canonical_scan.bend as V
import ./proof_canonical_orientation.bend as Z
import ./proof_canonical_affine_operations.bend as G
import ./proof_canonical_inverse_operations.bend as Q
import ./proof_canonical_scalar_inverse.bend as D

def le_substitute(+a: T.Rat, +b: T.Rat, +x: T.Rat, +y: T.Rat,
    left: R.Same(x, a), right: R.Same(b, y), original: R.AtMost(a, b)) -> R.AtMost(x, y):
  H.le_trans(x, a, y, Z.same_at_most(x, a, left), H.le_trans(a, b, y, original, Z.same_at_most(b, y, right)))

def crossed_negative(a: T.Rat, b: T.Rat) ->
    {R.cleared_pair(A.negative(b), A.negative(a)) == R.cleared_pair(a, b) : R.SpecCrossSums}:
  T.Frac{p, n, +d} = a
  T.Frac{u, v, +e} = b
  +au = Nat.mul(1n+e, p)
  +ad = Nat.mul(1n+e, n)
  +bu = Nat.mul(1n+d, u)
  +bd = Nat.mul(1n+d, v)
  H.cross_eq(Nat.add(bd, au), Nat.add(bu, ad), Nat.add(au, bd), Nat.add(ad, bu), N.add_comm(bd, au), N.add_comm(bu, ad))

def neg_order(+a: T.Rat, +b: T.Rat, le: R.AtMost(a, b)) -> R.AtMost(A.negative(b), A.negative(a)):
  %Equal.sym(R.SpecCrossSums, R.cleared_pair(A.negative(b), A.negative(a)), R.cleared_pair(a, b), crossed_negative(a, b)) :
     R.nonnegative_gap(_)
  le

def neg_same(+a: T.Rat, +b: T.Rat, eq: R.Same(a, b)) -> R.Same(A.negative(a), A.negative(b)):
  %Equal.sym(R.SpecCrossSums, R.cleared_pair(A.negative(a), A.negative(b)), R.cleared_pair(b, a), crossed_negative(b, a)) :
     R.balanced(_)
  H.same_sym(a, b, eq)

def add_keep_left(+a: T.Rat, +x: T.Rat, +y: T.Rat, pass: R.AtMost(x, y)) -> R.AtMost(A.plus(a, x), A.plus(a, y)):
  J.added_order(a, a, x, y, H.le_refl(a), pass)

def add_keep_right(+a: T.Rat, +x: T.Rat, +y: T.Rat, pass: R.AtMost(x, y)) -> R.AtMost(A.plus(x, a), A.plus(y, a)):
  J.added_order(x, y, a, a, pass, H.le_refl(a))

def minus_same(+a: T.Rat, +x: T.Rat, +y: T.Rat, pass: R.Same(x, y)) -> R.Same(A.minus(a, x), A.minus(a, y)):
  J.added_equal(a, a, A.negative(x), A.negative(y), P.same_refl(a), neg_same(x, y, pass))

def Offset(up: Bool, a: T.Rat, x: T.Rat) -> T.Rat:
  match up:
    case True{}:
      A.minus(x, a)
    case False{}:
      A.minus(a, x)

def Rate(up: Bool, a: T.Rat, x: T.Rat, inv: T.Rat) -> T.Rat:
  A.times(Offset(up, a, x), inv)

def offset_order(up: Bool, +a: T.Rat, +x: T.Rat, +y: T.Rat, before: V.Direction(x, y, up)) ->
    R.AtMost(Offset(up, a, x), Offset(up, a, y)):
  match up:
    case True{}:
      add_keep_right(A.negative(a), x, y, before)
    case False{}:
      add_keep_left(a, A.negative(x), A.negative(y), neg_order(y, x, before))

def offset_same(up: Bool, +a: T.Rat, +x: T.Rat, +y: T.Rat, same: R.Same(x, y)) ->
    R.Same(Offset(up, a, x), Offset(up, a, y)):
  match up:
    case True{}:
      J.added_equal(x, y, A.negative(a), A.negative(a), same, P.same_refl(A.negative(a)))
    case False{}:
      minus_same(a, x, y, same)

def offset_origin(+up: Bool, +a: T.Rat) -> R.Same(Offset(up, a, a), A.nat(0n)):
  match up:
    case True{}:
      G.subtract_self(a)
    case False{}:
      G.subtract_self(a)

def offset_nonneg(+up: Bool, +a: T.Rat, +x: T.Rat, after_start: V.Direction(a, x, up)) ->
    R.AtMost(A.nat(0n), Offset(up, a, x)):
  le_substitute(Offset(up, a, a), Offset(up, a, x), A.nat(0n), Offset(up, a, x),
    H.same_sym(Offset(up, a, a), A.nat(0n), offset_origin(up, a)), P.same_refl(Offset(up, a, x)),
    offset_order(up, a, a, x, after_start))

def zero_on_left(+k: T.Rat) -> R.Same(A.times(A.nat(0n), k), A.nat(0n)):
  H.same_trans(A.times(A.nat(0n), k), A.times(k, A.nat(0n)), A.nat(0n),
    G.times_flip(A.nat(0n), k), G.zero_product(k))

def nonnegative_product(+x: T.Rat, +y: T.Rat, x0: R.AtMost(A.nat(0n), x), y0: R.AtMost(A.nat(0n), y)) ->
    R.AtMost(A.nat(0n), A.times(x, y)):
  le_substitute(A.times(A.nat(0n), y), A.times(x, y), A.nat(0n), A.times(x, y),
    H.same_sym(A.times(A.nat(0n), y), A.nat(0n), zero_on_left(y)), P.same_refl(A.times(x, y)),
    M.multiplied_order(A.nat(0n), x, y, x0, y0))

def rate_monotone(+up: Bool, +a: T.Rat, +x: T.Rat, +y: T.Rat, +inv: T.Rat,
    before: V.Direction(x, y, up), inv0: R.AtMost(A.nat(0n), inv)) -> R.AtMost(Rate(up, a, x, inv), Rate(up, a, y, inv)):
  M.multiplied_order(Offset(up, a, x), Offset(up, a, y), inv, offset_order(up, a, x, y, before), inv0)

def rate_from_zero(+up: Bool, +a: T.Rat, +x: T.Rat, +inv: T.Rat,
    ordered: V.Direction(a, x, up), inv0: R.AtMost(A.nat(0n), inv)) -> R.AtMost(A.nat(0n), Rate(up, a, x, inv)):
  nonnegative_product(Offset(up, a, x), inv, offset_nonneg(up, a, x, ordered), inv0)

def rate_at_most_one(+up: Bool, +a: T.Rat, +x: T.Rat, +b: T.Rat, +inv: T.Rat,
    before_end: V.Direction(x, b, up), inv0: R.AtMost(A.nat(0n), inv),
    exact: R.Same(Rate(up, a, b, inv), A.nat(1n))) -> R.AtMost(Rate(up, a, x, inv), A.nat(1n)):
  H.le_trans(Rate(up, a, x, inv), Rate(up, a, b, inv), A.nat(1n),
    rate_monotone(up, a, x, b, inv, before_end, inv0), Z.same_at_most(Rate(up, a, b, inv), A.nat(1n), exact))

def rate_initial(+up: Bool, +a: T.Rat, +inv: T.Rat, inv0: R.AtMost(A.nat(0n), inv)) ->
    R.Same(Rate(up, a, a, inv), A.nat(0n)):
  H.same_trans(Rate(up, a, a, inv), A.times(A.nat(0n), inv), A.nat(0n),
    D.scale_equality(Offset(up, a, a), A.nat(0n), inv, offset_origin(up, a), inv0), zero_on_left(inv))

def rate_same(+up: Bool, +a: T.Rat, +x: T.Rat, +y: T.Rat, +inv: T.Rat,
    same: R.Same(x, y), inv0: R.AtMost(A.nat(0n), inv)) -> R.Same(Rate(up, a, x, inv), Rate(up, a, y, inv)):
  D.scale_equality(Offset(up, a, x), Offset(up, a, y), inv, offset_same(up, a, x, y, same), inv0)

def linear_recover(up: Bool, +a: T.Rat, +b: T.Rat, +x: T.Rat, +t: T.Rat,
    product: R.Same(A.times(t, Offset(up, a, b)), Offset(up, a, x))) -> R.Same(S.blend(t, a, b), x):
  match up:
    case True{}:
      +delta = A.minus(b, a)
      +amount = A.minus(x, a)
      H.same_trans(S.blend(t, a, b), A.plus(a, A.times(t, delta)), x, G.affine_from_start(a, b, t),
        H.same_trans(A.plus(a, A.times(t, delta)), A.plus(a, amount), x,
          J.added_equal(a, a, A.times(t, delta), amount, P.same_refl(a), product),
          G.add_sub_restore(a, x)))
    case False{}:
      +delta = A.minus(a, b)
      +amount = A.minus(a, x)
      H.same_trans(S.blend(t, a, b), A.minus(a, A.times(t, delta)), x, Q.affine_from_end_minus(a, b, t),
        H.same_trans(A.minus(a, A.times(t, delta)), A.minus(a, amount), x,
          minus_same(a, A.times(t, delta), amount, product), G.sub_sub_restore(a, x)))

def rate_recovers(+up: Bool, +a: T.Rat, +b: T.Rat, +x: T.Rat, +inv: T.Rat,
    after_start: V.Direction(a, x, up),
    exact: R.Same(Rate(up, a, b, inv), A.nat(1n))) -> R.Same(S.blend(Rate(up, a, x, inv), a, b), x):
  linear_recover(up, a, b, x, Rate(up, a, x, inv),
    D.product_cancel(Offset(up, a, x), Offset(up, a, b), inv, offset_nonneg(up, a, x, after_start), exact))

def blend_up(+a: T.Rat, +b: T.Rat, +t: T.Rat, +u: T.Rat, span: R.AtMost(A.nat(0n), A.minus(b, a)),
    ordered: R.AtMost(t, u)) -> R.AtMost(S.blend(t, a, b), S.blend(u, a, b)):
  +d = A.minus(b, a)
  le_substitute(A.plus(a, A.times(t, d)), A.plus(a, A.times(u, d)), S.blend(t, a, b), S.blend(u, a, b),
    G.affine_from_start(a, b, t), H.same_sym(S.blend(u, a, b), A.plus(a, A.times(u, d)), G.affine_from_start(a, b, u)),
    add_keep_left(a, A.times(t, d), A.times(u, d), M.multiplied_order(t, u, d, ordered, span)))

def blend_down(+a: T.Rat, +b: T.Rat, +t: T.Rat, +u: T.Rat, span: R.AtMost(A.nat(0n), A.minus(a, b)),
    ordered: R.AtMost(t, u)) -> R.AtMost(S.blend(u, a, b), S.blend(t, a, b)):
  +d = A.minus(a, b)
  le_substitute(A.minus(a, A.times(u, d)), A.minus(a, A.times(t, d)), S.blend(u, a, b), S.blend(t, a, b),
    Q.affine_from_end_minus(a, b, u), H.same_sym(S.blend(t, a, b), A.minus(a, A.times(t, d)), Q.affine_from_end_minus(a, b, t)),
    add_keep_left(a, A.negative(A.times(u, d)), A.negative(A.times(t, d)),
      neg_order(A.times(t, d), A.times(u, d), M.multiplied_order(t, u, d, ordered, span))))

def blend_oriented(up: Bool, +a: T.Rat, +b: T.Rat, +t: T.Rat, +u: T.Rat,
    direction: V.Direction(a, b, up), ordered: R.AtMost(t, u)) -> V.Direction(S.blend(t, a, b), S.blend(u, a, b), up):
  match up:
    case True{}:
      blend_up(a, b, t, u, offset_nonneg(True{}, a, b, direction), ordered)
    case False{}:
      blend_down(a, b, t, u, offset_nonneg(False{}, a, b, direction), ordered)
