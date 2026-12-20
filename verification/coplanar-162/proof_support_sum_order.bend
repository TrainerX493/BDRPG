import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_order.bend as O
import ./proof_support_ops.bend as G
import ./proof_support_num_order.bend as K

def rotate_four(+a: Nat, +b: Nat, +c: Nat, +d: Nat) ->
    {Nat.mul(Nat.mul(a, b), Nat.mul(c, d)) == Nat.mul(Nat.mul(d, b), Nat.mul(a, c)) : Nat}:
  %N.mul_comm(b, a) : {Nat.mul(_, Nat.mul(c, d)) == Nat.mul(Nat.mul(d, b), Nat.mul(a, c)) : Nat}
  %N.mul_comm(b, d) : {Nat.mul(Nat.mul(b, a), Nat.mul(c, d)) == Nat.mul(_, Nat.mul(a, c)) : Nat}
  %Equal.sym(Nat, Nat.mul(Nat.mul(b, d), Nat.mul(a, c)), Nat.mul(b, Nat.mul(d, Nat.mul(a, c))),
      M.mul_assoc(b, d, Nat.mul(a, c))) : {Nat.mul(Nat.mul(b, a), Nat.mul(c, d)) == _ : Nat}
  %N.mul_comm(Nat.mul(a, c), d) :
    {Nat.mul(Nat.mul(b, a), Nat.mul(c, d)) == Nat.mul(b, _) : Nat}
  %Equal.sym(Nat, Nat.mul(Nat.mul(a, c), d), Nat.mul(a, Nat.mul(c, d)), M.mul_assoc(a, c, d)) :
    {Nat.mul(Nat.mul(b, a), Nat.mul(c, d)) == Nat.mul(b, _) : Nat}
  M.mul_assoc(b, a, Nat.mul(c, d))

def rotate_other(+a: Nat, +b: Nat, +c: Nat, +d: Nat) ->
    {Nat.mul(Nat.mul(a, b), Nat.mul(c, d)) == Nat.mul(Nat.mul(d, a), Nat.mul(b, c)) : Nat}:
  %N.mul_comm(b, a) : {Nat.mul(_, Nat.mul(c, d)) == Nat.mul(Nat.mul(d, a), Nat.mul(b, c)) : Nat}
  rotate_four(b, a, c, d)

def field(+d: Nat, +e: Nat, +f: Nat, +g: Nat, +a: Nat, +b: Nat) ->
    {Nat.mul(Nat.mul(e, g), Nat.add(Nat.mul(a, f), Nat.mul(b, d))) ==
     Nat.add(Nat.mul(Nat.mul(f, g), Nat.mul(e, a)), Nat.mul(Nat.mul(d, e), Nat.mul(g, b))) : Nat}:
  %Equal.sym(Nat, Nat.mul(Nat.mul(e, g), Nat.add(Nat.mul(a, f), Nat.mul(b, d))),
      Nat.add(Nat.mul(Nat.mul(e, g), Nat.mul(a, f)), Nat.mul(Nat.mul(e, g), Nat.mul(b, d))),
      M.mul_distrib_right(Nat.mul(e, g), Nat.mul(a, f), Nat.mul(b, d))) :
    {_ == Nat.add(Nat.mul(Nat.mul(f, g), Nat.mul(e, a)), Nat.mul(Nat.mul(d, e), Nat.mul(g, b))) : Nat}
  %rotate_four(e, g, a, f) :
    {Nat.add(Nat.mul(Nat.mul(e, g), Nat.mul(a, f)), Nat.mul(Nat.mul(e, g), Nat.mul(b, d))) ==
      Nat.add(_, Nat.mul(Nat.mul(d, e), Nat.mul(g, b))) : Nat}
  %rotate_other(e, g, b, d) :
    {Nat.add(Nat.mul(Nat.mul(e, g), Nat.mul(a, f)), Nat.mul(Nat.mul(e, g), Nat.mul(b, d))) ==
      Nat.add(Nat.mul(Nat.mul(e, g), Nat.mul(a, f)), _) : Nat}
  {==}

def derived_side(a: T.Rat, k: T.Rat, b: T.Rat, l: T.Rat) -> R.SpecNumerator:
  R.scale(R.numerator(A.plus(a, k)), R.denominator(A.plus(b, l)))

def modeled_side(+a: T.Rat, +k: T.Rat, +b: T.Rat, +l: T.Rat) -> R.SpecNumerator:
  R.sum(
    R.scale(R.scale(R.numerator(a), R.denominator(b)), Nat.mul(R.denominator(k), R.denominator(l))),
    R.scale(R.scale(R.numerator(k), R.denominator(l)), Nat.mul(R.denominator(a), R.denominator(b))))

def modeled_side_scaled(+a: T.Rat, +k: T.Rat, +b: T.Rat, +l: T.Rat, +s: Nat, +t: Nat) -> R.SpecNumerator:
  R.sum(R.scale(R.scale(R.numerator(a), R.denominator(b)), s),
    R.scale(R.scale(R.numerator(k), R.denominator(l)), t))

def normalize_side(+a: T.Rat, +k: T.Rat, +b: T.Rat, +l: T.Rat) ->
    {derived_side(a, k, b, l) == modeled_side(a, k, b, l) : R.SpecNumerator}:
  T.Frac{+ap, +an, +da} = a
  T.Frac{+kp, +kn, +dk} = k
  T.Frac{_, _, +db} = b
  T.Frac{_, _, +dl} = l
  %Equal.sym(T.Rat, A.plus(a, k), G.add_shape(a, k, 1n+da, 1n+dk), G.add_shape_exact(a, k)) :
    {R.scale(R.numerator(_), R.denominator(A.plus(b, l))) == modeled_side(a, k, b, l) : R.SpecNumerator}
  %Equal.sym(T.Rat, A.plus(b, l), G.add_shape(b, l, 1n+db, 1n+dl), G.add_shape_exact(b, l)) :
    {R.scale(R.numerator(G.add_shape(a, k, 1n+da, 1n+dk)), R.denominator(_)) == modeled_side(a, k, b, l) : R.SpecNumerator}
  %Equal.sym(Nat, 1n+Nat.sub(Nat.mul(1n+db, 1n+dl), 1n), Nat.mul(1n+db, 1n+dl), G.product_den(db, dl)) :
    {R.scale(R.numerator(G.add_shape(a, k, 1n+da, 1n+dk)), _) == modeled_side(a, k, b, l) : R.SpecNumerator}
  +d: Nat = 1n+da
  +e: Nat = 1n+db
  +f: Nat = 1n+dk
  +g: Nat = 1n+dl
  O.numerator_eq(Nat.mul(Nat.mul(e, g), Nat.add(Nat.mul(ap, f), Nat.mul(kp, d))),
    Nat.mul(Nat.mul(e, g), Nat.add(Nat.mul(an, f), Nat.mul(kn, d))),
    Nat.add(Nat.mul(Nat.mul(f, g), Nat.mul(e, ap)), Nat.mul(Nat.mul(d, e), Nat.mul(g, kp))),
    Nat.add(Nat.mul(Nat.mul(f, g), Nat.mul(e, an)), Nat.mul(Nat.mul(d, e), Nat.mul(g, kn))),
    field(d, e, f, g, ap, kp), field(d, e, f, g, an, kn))

def added_order(+a: T.Rat, +b: T.Rat, +k: T.Rat, +l: T.Rat, ab: R.AtMost(a, b), kl: R.AtMost(k, l)) ->
    R.AtMost(A.plus(a, k), A.plus(b, l)):
  %Equal.sym(R.SpecNumerator, derived_side(a, k, b, l), modeled_side(a, k, b, l), normalize_side(a, k, b, l)) :
    K.NumLE(_, derived_side(b, l, a, k))
  %Equal.sym(R.SpecNumerator, derived_side(b, l, a, k), modeled_side(b, l, a, k), normalize_side(b, l, a, k)) :
    K.NumLE(modeled_side(a, k, b, l), _)
  +da = R.denominator(a)
  +db = R.denominator(b)
  +dk = R.denominator(k)
  +dl = R.denominator(l)
  %N.mul_comm(dk, dl) : K.NumLE(modeled_side(a, k, b, l), modeled_side_scaled(b, l, a, k, _, Nat.mul(db, da)))
  %N.mul_comm(da, db) : K.NumLE(modeled_side(a, k, b, l), modeled_side_scaled(b, l, a, k, Nat.mul(dk, dl), _))
  K.sum_order(
    R.scale(R.scale(R.numerator(a), db), Nat.mul(dk, dl)),
    R.scale(R.scale(R.numerator(b), da), Nat.mul(dk, dl)),
    R.scale(R.scale(R.numerator(k), dl), Nat.mul(da, db)),
    R.scale(R.scale(R.numerator(l), dk), Nat.mul(da, db)),
    K.scale_order(R.scale(R.numerator(a), db), R.scale(R.numerator(b), da), Nat.mul(dk, dl), ab),
    K.scale_order(R.scale(R.numerator(k), dl), R.scale(R.numerator(l), dk), Nat.mul(da, db), kl))

def equal_from_orders(+a: T.Rat, +b: T.Rat, +k: T.Rat, +l: T.Rat,
    ab_pair: Pair(R.AtMost(a, b), R.AtMost(b, a)), kl_pair: Pair(R.AtMost(k, l), R.AtMost(l, k))) ->
    R.Same(A.plus(a, k), A.plus(b, l)):
  (ab, ba) = ab_pair
  (kl, lk) = kl_pair
  O.le_antisym(A.plus(a, k), A.plus(b, l), added_order(a, b, k, l, ab, kl), added_order(b, a, l, k, ba, lk))

def added_equal(+a: T.Rat, +b: T.Rat, +k: T.Rat, +l: T.Rat, ab: R.Same(a, b), kl: R.Same(k, l)) ->
    R.Same(A.plus(a, k), A.plus(b, l)):
  equal_from_orders(a, b, k, l, O.same_orders(a, b, ab), O.same_orders(k, l, kl))
