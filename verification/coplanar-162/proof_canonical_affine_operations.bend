import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_rational_reference.bend as R
import ./proof_canonical_rational_parts.bend as F
import ./proof_canonical_affine_balance.bend as Q

# Connect checked natural algebra to the actual archived exact operations.

def affine_from_start(+a: T.Rat, +b: T.Rat, +t: T.Rat) -> R.Same(S.blend(t, a, b), A.plus(a, A.times(t, A.minus(b, a)))):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  +bp = F.credit(b)
  +bn = F.debit(b)
  +bd = R.denominator(b)
  +tp = F.credit(t)
  +tn = F.debit(t)
  +td = R.denominator(t)
  F.same_via(A.plus(A.times(A.minus(A.nat(1n), t), a), A.times(t, b)), A.plus(a, A.times(t, A.minus(b, a))),
    Nat.add(Nat.mul(Nat.add(Nat.mul(Nat.add(Nat.mul(1n, td), Nat.mul(tn, 1n)), ap), Nat.mul(Nat.add(Nat.mul(0n, td), Nat.mul(tp, 1n)), an)), Nat.mul(td, bd)), Nat.mul(Nat.add(Nat.mul(tp, bp), Nat.mul(tn, bn)), Nat.mul(Nat.mul(1n, td), ad))), Nat.add(Nat.mul(Nat.add(Nat.mul(Nat.add(Nat.mul(1n, td), Nat.mul(tn, 1n)), an), Nat.mul(Nat.add(Nat.mul(0n, td), Nat.mul(tp, 1n)), ap)), Nat.mul(td, bd)), Nat.mul(Nat.add(Nat.mul(tp, bn), Nat.mul(tn, bp)), Nat.mul(Nat.mul(1n, td), ad))), Nat.mul(Nat.mul(Nat.mul(1n, td), ad), Nat.mul(td, bd)), Nat.add(Nat.mul(ap, Nat.mul(td, Nat.mul(bd, ad))), Nat.mul(Nat.add(Nat.mul(tp, Nat.add(Nat.mul(bp, ad), Nat.mul(an, bd))), Nat.mul(tn, Nat.add(Nat.mul(bn, ad), Nat.mul(ap, bd)))), ad)), Nat.add(Nat.mul(an, Nat.mul(td, Nat.mul(bd, ad))), Nat.mul(Nat.add(Nat.mul(tp, Nat.add(Nat.mul(bn, ad), Nat.mul(ap, bd))), Nat.mul(tn, Nat.add(Nat.mul(bp, ad), Nat.mul(an, bd)))), ad)), Nat.mul(ad, Nat.mul(td, Nat.mul(bd, ad))),
    F.plus_via(A.times(A.minus(A.nat(1n), t), a), A.times(t, b), Nat.add(Nat.mul(Nat.add(Nat.mul(1n, td), Nat.mul(tn, 1n)), ap), Nat.mul(Nat.add(Nat.mul(0n, td), Nat.mul(tp, 1n)), an)), Nat.add(Nat.mul(Nat.add(Nat.mul(1n, td), Nat.mul(tn, 1n)), an), Nat.mul(Nat.add(Nat.mul(0n, td), Nat.mul(tp, 1n)), ap)), Nat.mul(Nat.mul(1n, td), ad), Nat.add(Nat.mul(tp, bp), Nat.mul(tn, bn)), Nat.add(Nat.mul(tp, bn), Nat.mul(tn, bp)), Nat.mul(td, bd), F.times_via(A.minus(A.nat(1n), t), a, Nat.add(Nat.mul(1n, td), Nat.mul(tn, 1n)), Nat.add(Nat.mul(0n, td), Nat.mul(tp, 1n)), Nat.mul(1n, td), ap, an, ad, F.minus_via(A.nat(1n), t, 1n, 0n, 1n, tp, tn, td, F.literal_parts(1n, 0n, 0n), F.exact_parts(t)), F.exact_parts(a)), F.times_via(t, b, tp, tn, td, bp, bn, bd, F.exact_parts(t), F.exact_parts(b))),
    F.plus_via(a, A.times(t, A.minus(b, a)), ap, an, ad, Nat.add(Nat.mul(tp, Nat.add(Nat.mul(bp, ad), Nat.mul(an, bd))), Nat.mul(tn, Nat.add(Nat.mul(bn, ad), Nat.mul(ap, bd)))), Nat.add(Nat.mul(tp, Nat.add(Nat.mul(bn, ad), Nat.mul(ap, bd))), Nat.mul(tn, Nat.add(Nat.mul(bp, ad), Nat.mul(an, bd)))), Nat.mul(td, Nat.mul(bd, ad)), F.exact_parts(a), F.times_via(t, A.minus(b, a), tp, tn, td, Nat.add(Nat.mul(bp, ad), Nat.mul(an, bd)), Nat.add(Nat.mul(bn, ad), Nat.mul(ap, bd)), Nat.mul(bd, ad), F.exact_parts(t), F.minus_via(b, a, bp, bn, bd, ap, an, ad, F.exact_parts(b), F.exact_parts(a)))),
    Q.blend_balance(ap, an, ad, bp, bn, bd, tp, tn, td))

def add_sub_restore(+a: T.Rat, +x: T.Rat) -> R.Same(A.plus(a, A.minus(x, a)), x):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  +xp = F.credit(x)
  +xn = F.debit(x)
  +xd = R.denominator(x)
  F.same_via(A.plus(a, A.minus(x, a)), x,
    Nat.add(Nat.mul(ap, Nat.mul(xd, ad)), Nat.mul(Nat.add(Nat.mul(xp, ad), Nat.mul(an, xd)), ad)), Nat.add(Nat.mul(an, Nat.mul(xd, ad)), Nat.mul(Nat.add(Nat.mul(xn, ad), Nat.mul(ap, xd)), ad)), Nat.mul(ad, Nat.mul(xd, ad)), xp, xn, xd,
    F.plus_via(a, A.minus(x, a), ap, an, ad, Nat.add(Nat.mul(xp, ad), Nat.mul(an, xd)), Nat.add(Nat.mul(xn, ad), Nat.mul(ap, xd)), Nat.mul(xd, ad), F.exact_parts(a), F.minus_via(x, a, xp, xn, xd, ap, an, ad, F.exact_parts(x), F.exact_parts(a))),
    F.exact_parts(x),
    Q.add_sub_restore_balance(ap, an, ad, xp, xn, xd))

def sub_sub_restore(+a: T.Rat, +x: T.Rat) -> R.Same(A.minus(a, A.minus(a, x)), x):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  +xp = F.credit(x)
  +xn = F.debit(x)
  +xd = R.denominator(x)
  F.same_via(A.minus(a, A.minus(a, x)), x,
    Nat.add(Nat.mul(ap, Nat.mul(ad, xd)), Nat.mul(Nat.add(Nat.mul(an, xd), Nat.mul(xp, ad)), ad)), Nat.add(Nat.mul(an, Nat.mul(ad, xd)), Nat.mul(Nat.add(Nat.mul(ap, xd), Nat.mul(xn, ad)), ad)), Nat.mul(ad, Nat.mul(ad, xd)), xp, xn, xd,
    F.minus_via(a, A.minus(a, x), ap, an, ad, Nat.add(Nat.mul(ap, xd), Nat.mul(xn, ad)), Nat.add(Nat.mul(an, xd), Nat.mul(xp, ad)), Nat.mul(ad, xd), F.exact_parts(a), F.minus_via(a, x, ap, an, ad, xp, xn, xd, F.exact_parts(a), F.exact_parts(x))),
    F.exact_parts(x),
    Q.sub_sub_restore_balance(ap, an, ad, xp, xn, xd))

def times_flip(+a: T.Rat, +b: T.Rat) -> R.Same(A.times(a, b), A.times(b, a)):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  +bp = F.credit(b)
  +bn = F.debit(b)
  +bd = R.denominator(b)
  F.same_via(A.times(a, b), A.times(b, a),
    Nat.add(Nat.mul(ap, bp), Nat.mul(an, bn)), Nat.add(Nat.mul(ap, bn), Nat.mul(an, bp)), Nat.mul(ad, bd), Nat.add(Nat.mul(bp, ap), Nat.mul(bn, an)), Nat.add(Nat.mul(bp, an), Nat.mul(bn, ap)), Nat.mul(bd, ad),
    F.times_via(a, b, ap, an, ad, bp, bn, bd, F.exact_parts(a), F.exact_parts(b)),
    F.times_via(b, a, bp, bn, bd, ap, an, ad, F.exact_parts(b), F.exact_parts(a)),
    Q.times_flip_balance(ap, an, ad, bp, bn, bd))

def product_of_negative(+t: T.Rat, +k: T.Rat) -> R.Same(A.times(t, A.negative(k)), A.negative(A.times(t, k))):
  +tp = F.credit(t)
  +tn = F.debit(t)
  +td = R.denominator(t)
  +kp = F.credit(k)
  +kn = F.debit(k)
  +kd = R.denominator(k)
  F.same_via(A.times(t, A.negative(k)), A.negative(A.times(t, k)),
    Nat.add(Nat.mul(tp, kn), Nat.mul(tn, kp)), Nat.add(Nat.mul(tp, kp), Nat.mul(tn, kn)), Nat.mul(td, kd), Nat.add(Nat.mul(tp, kn), Nat.mul(tn, kp)), Nat.add(Nat.mul(tp, kp), Nat.mul(tn, kn)), Nat.mul(td, kd),
    F.times_via(t, A.negative(k), tp, tn, td, kn, kp, kd, F.exact_parts(t), F.neg_via(k, kp, kn, kd, F.exact_parts(k))),
    F.neg_via(A.times(t, k), Nat.add(Nat.mul(tp, kp), Nat.mul(tn, kn)), Nat.add(Nat.mul(tp, kn), Nat.mul(tn, kp)), Nat.mul(td, kd), F.times_via(t, k, tp, tn, td, kp, kn, kd, F.exact_parts(t), F.exact_parts(k))),
    Q.product_of_negative_balance(tp, tn, td, kp, kn, kd))

def reverse_difference(+a: T.Rat, +b: T.Rat) -> R.Same(A.minus(a, b), A.negative(A.minus(b, a))):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  +bp = F.credit(b)
  +bn = F.debit(b)
  +bd = R.denominator(b)
  F.same_via(A.minus(a, b), A.negative(A.minus(b, a)),
    Nat.add(Nat.mul(ap, bd), Nat.mul(bn, ad)), Nat.add(Nat.mul(an, bd), Nat.mul(bp, ad)), Nat.mul(ad, bd), Nat.add(Nat.mul(bn, ad), Nat.mul(ap, bd)), Nat.add(Nat.mul(bp, ad), Nat.mul(an, bd)), Nat.mul(bd, ad),
    F.minus_via(a, b, ap, an, ad, bp, bn, bd, F.exact_parts(a), F.exact_parts(b)),
    F.neg_via(A.minus(b, a), Nat.add(Nat.mul(bp, ad), Nat.mul(an, bd)), Nat.add(Nat.mul(bn, ad), Nat.mul(ap, bd)), Nat.mul(bd, ad), F.minus_via(b, a, bp, bn, bd, ap, an, ad, F.exact_parts(b), F.exact_parts(a))),
    Q.reverse_difference_balance(ap, an, ad, bp, bn, bd))

def zero_product(+t: T.Rat) -> R.Same(A.times(t, A.nat(0n)), A.nat(0n)):
  +tp = F.credit(t)
  +tn = F.debit(t)
  +td = R.denominator(t)
  F.same_via(A.times(t, A.nat(0n)), A.nat(0n),
    Nat.add(Nat.mul(tp, 0n), Nat.mul(tn, 0n)), Nat.add(Nat.mul(tp, 0n), Nat.mul(tn, 0n)), Nat.mul(td, 1n), 0n, 0n, 1n,
    F.times_via(t, A.nat(0n), tp, tn, td, 0n, 0n, 1n, F.exact_parts(t), F.literal_parts(0n, 0n, 0n)),
    F.literal_parts(0n, 0n, 0n),
    Q.zero_product_balance(tp, tn, td))

def add_zero_exact(+a: T.Rat) -> R.Same(A.plus(a, A.nat(0n)), a):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  F.same_via(A.plus(a, A.nat(0n)), a,
    Nat.add(Nat.mul(ap, 1n), Nat.mul(0n, ad)), Nat.add(Nat.mul(an, 1n), Nat.mul(0n, ad)), Nat.mul(ad, 1n), ap, an, ad,
    F.plus_via(a, A.nat(0n), ap, an, ad, 0n, 0n, 1n, F.exact_parts(a), F.literal_parts(0n, 0n, 0n)),
    F.exact_parts(a),
    Q.add_zero_exact_balance(ap, an, ad))

def subtract_self(+a: T.Rat) -> R.Same(A.minus(a, a), A.nat(0n)):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  F.same_via(A.minus(a, a), A.nat(0n),
    Nat.add(Nat.mul(ap, ad), Nat.mul(an, ad)), Nat.add(Nat.mul(an, ad), Nat.mul(ap, ad)), Nat.mul(ad, ad), 0n, 0n, 1n,
    F.minus_via(a, a, ap, an, ad, ap, an, ad, F.exact_parts(a), F.exact_parts(a)),
    F.literal_parts(0n, 0n, 0n),
    Q.subtract_self_balance(ap, an, ad))

def add_difference(+a: T.Rat, +b: T.Rat, +k: T.Rat) -> R.Same(A.minus(A.plus(a, k), A.plus(b, k)), A.minus(a, b)):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  +bp = F.credit(b)
  +bn = F.debit(b)
  +bd = R.denominator(b)
  +kp = F.credit(k)
  +kn = F.debit(k)
  +kd = R.denominator(k)
  F.same_via(A.minus(A.plus(a, k), A.plus(b, k)), A.minus(a, b),
    Nat.add(Nat.mul(Nat.add(Nat.mul(ap, kd), Nat.mul(kp, ad)), Nat.mul(bd, kd)), Nat.mul(Nat.add(Nat.mul(bn, kd), Nat.mul(kn, bd)), Nat.mul(ad, kd))), Nat.add(Nat.mul(Nat.add(Nat.mul(an, kd), Nat.mul(kn, ad)), Nat.mul(bd, kd)), Nat.mul(Nat.add(Nat.mul(bp, kd), Nat.mul(kp, bd)), Nat.mul(ad, kd))), Nat.mul(Nat.mul(ad, kd), Nat.mul(bd, kd)), Nat.add(Nat.mul(ap, bd), Nat.mul(bn, ad)), Nat.add(Nat.mul(an, bd), Nat.mul(bp, ad)), Nat.mul(ad, bd),
    F.minus_via(A.plus(a, k), A.plus(b, k), Nat.add(Nat.mul(ap, kd), Nat.mul(kp, ad)), Nat.add(Nat.mul(an, kd), Nat.mul(kn, ad)), Nat.mul(ad, kd), Nat.add(Nat.mul(bp, kd), Nat.mul(kp, bd)), Nat.add(Nat.mul(bn, kd), Nat.mul(kn, bd)), Nat.mul(bd, kd), F.plus_via(a, k, ap, an, ad, kp, kn, kd, F.exact_parts(a), F.exact_parts(k)), F.plus_via(b, k, bp, bn, bd, kp, kn, kd, F.exact_parts(b), F.exact_parts(k))),
    F.minus_via(a, b, ap, an, ad, bp, bn, bd, F.exact_parts(a), F.exact_parts(b)),
    Q.add_difference_balance(ap, an, ad, bp, bn, bd, kp, kn, kd))

def minus_add_cancel(+a: T.Rat, +k: T.Rat) -> R.Same(A.minus(A.plus(a, k), k), a):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  +kp = F.credit(k)
  +kn = F.debit(k)
  +kd = R.denominator(k)
  F.same_via(A.minus(A.plus(a, k), k), a,
    Nat.add(Nat.mul(Nat.add(Nat.mul(ap, kd), Nat.mul(kp, ad)), kd), Nat.mul(kn, Nat.mul(ad, kd))), Nat.add(Nat.mul(Nat.add(Nat.mul(an, kd), Nat.mul(kn, ad)), kd), Nat.mul(kp, Nat.mul(ad, kd))), Nat.mul(Nat.mul(ad, kd), kd), ap, an, ad,
    F.minus_via(A.plus(a, k), k, Nat.add(Nat.mul(ap, kd), Nat.mul(kp, ad)), Nat.add(Nat.mul(an, kd), Nat.mul(kn, ad)), Nat.mul(ad, kd), kp, kn, kd, F.plus_via(a, k, ap, an, ad, kp, kn, kd, F.exact_parts(a), F.exact_parts(k)), F.exact_parts(k)),
    F.exact_parts(a),
    Q.minus_add_cancel_balance(ap, an, ad, kp, kn, kd))

def minus_regroup(+a: T.Rat, +b: T.Rat, +k: T.Rat) -> R.Same(A.minus(a, A.plus(b, k)), A.minus(A.minus(a, b), k)):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  +bp = F.credit(b)
  +bn = F.debit(b)
  +bd = R.denominator(b)
  +kp = F.credit(k)
  +kn = F.debit(k)
  +kd = R.denominator(k)
  F.same_via(A.minus(a, A.plus(b, k)), A.minus(A.minus(a, b), k),
    Nat.add(Nat.mul(ap, Nat.mul(bd, kd)), Nat.mul(Nat.add(Nat.mul(bn, kd), Nat.mul(kn, bd)), ad)), Nat.add(Nat.mul(an, Nat.mul(bd, kd)), Nat.mul(Nat.add(Nat.mul(bp, kd), Nat.mul(kp, bd)), ad)), Nat.mul(ad, Nat.mul(bd, kd)), Nat.add(Nat.mul(Nat.add(Nat.mul(ap, bd), Nat.mul(bn, ad)), kd), Nat.mul(kn, Nat.mul(ad, bd))), Nat.add(Nat.mul(Nat.add(Nat.mul(an, bd), Nat.mul(bp, ad)), kd), Nat.mul(kp, Nat.mul(ad, bd))), Nat.mul(Nat.mul(ad, bd), kd),
    F.minus_via(a, A.plus(b, k), ap, an, ad, Nat.add(Nat.mul(bp, kd), Nat.mul(kp, bd)), Nat.add(Nat.mul(bn, kd), Nat.mul(kn, bd)), Nat.mul(bd, kd), F.exact_parts(a), F.plus_via(b, k, bp, bn, bd, kp, kn, kd, F.exact_parts(b), F.exact_parts(k))),
    F.minus_via(A.minus(a, b), k, Nat.add(Nat.mul(ap, bd), Nat.mul(bn, ad)), Nat.add(Nat.mul(an, bd), Nat.mul(bp, ad)), Nat.mul(ad, bd), kp, kn, kd, F.minus_via(a, b, ap, an, ad, bp, bn, bd, F.exact_parts(a), F.exact_parts(b)), F.exact_parts(k)),
    Q.minus_regroup_balance(ap, an, ad, bp, bn, bd, kp, kn, kd))

def one_minus_zero(+a: T.Rat) -> R.Same(A.minus(A.nat(1n), a), A.minus(A.nat(1n), a)):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  F.same_via(A.minus(A.nat(1n), a), A.minus(A.nat(1n), a),
    Nat.add(Nat.mul(1n, ad), Nat.mul(an, 1n)), Nat.add(Nat.mul(0n, ad), Nat.mul(ap, 1n)), Nat.mul(1n, ad), Nat.add(Nat.mul(1n, ad), Nat.mul(an, 1n)), Nat.add(Nat.mul(0n, ad), Nat.mul(ap, 1n)), Nat.mul(1n, ad),
    F.minus_via(A.nat(1n), a, 1n, 0n, 1n, ap, an, ad, F.literal_parts(1n, 0n, 0n), F.exact_parts(a)),
    F.minus_via(A.nat(1n), a, 1n, 0n, 1n, ap, an, ad, F.literal_parts(1n, 0n, 0n), F.exact_parts(a)),
    Q.one_minus_zero_balance(ap, an, ad))
