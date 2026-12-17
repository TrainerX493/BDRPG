import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_rational_reference.bend as R
import ./proof_canonical_rational_parts.bend as F
import ./proof_canonical_inverse_balance.bend as Q

# Connect checked natural algebra to the actual archived exact operations.

def product_assoc_exact(+x: T.Rat, +t: T.Rat, +k: T.Rat) -> R.Same(A.times(A.times(x, t), k), A.times(x, A.times(t, k))):
  +xp = F.credit(x)
  +xn = F.debit(x)
  +xd = R.denominator(x)
  +tp = F.credit(t)
  +tn = F.debit(t)
  +td = R.denominator(t)
  +kp = F.credit(k)
  +kn = F.debit(k)
  +kd = R.denominator(k)
  F.same_via(A.times(A.times(x, t), k), A.times(x, A.times(t, k)),
    Nat.add(Nat.mul(Nat.add(Nat.mul(xp, tp), Nat.mul(xn, tn)), kp), Nat.mul(Nat.add(Nat.mul(xp, tn), Nat.mul(xn, tp)), kn)), Nat.add(Nat.mul(Nat.add(Nat.mul(xp, tp), Nat.mul(xn, tn)), kn), Nat.mul(Nat.add(Nat.mul(xp, tn), Nat.mul(xn, tp)), kp)), Nat.mul(Nat.mul(xd, td), kd), Nat.add(Nat.mul(xp, Nat.add(Nat.mul(tp, kp), Nat.mul(tn, kn))), Nat.mul(xn, Nat.add(Nat.mul(tp, kn), Nat.mul(tn, kp)))), Nat.add(Nat.mul(xp, Nat.add(Nat.mul(tp, kn), Nat.mul(tn, kp))), Nat.mul(xn, Nat.add(Nat.mul(tp, kp), Nat.mul(tn, kn)))), Nat.mul(xd, Nat.mul(td, kd)),
    F.times_via(A.times(x, t), k, Nat.add(Nat.mul(xp, tp), Nat.mul(xn, tn)), Nat.add(Nat.mul(xp, tn), Nat.mul(xn, tp)), Nat.mul(xd, td), kp, kn, kd, F.times_via(x, t, xp, xn, xd, tp, tn, td, F.exact_parts(x), F.exact_parts(t)), F.exact_parts(k)),
    F.times_via(x, A.times(t, k), xp, xn, xd, Nat.add(Nat.mul(tp, kp), Nat.mul(tn, kn)), Nat.add(Nat.mul(tp, kn), Nat.mul(tn, kp)), Nat.mul(td, kd), F.exact_parts(x), F.times_via(t, k, tp, tn, td, kp, kn, kd, F.exact_parts(t), F.exact_parts(k))),
    Q.product_assoc_exact_balance(xp, xn, xd, tp, tn, td, kp, kn, kd))

def product_one_exact(+x: T.Rat) -> R.Same(A.times(x, A.nat(1n)), x):
  +xp = F.credit(x)
  +xn = F.debit(x)
  +xd = R.denominator(x)
  F.same_via(A.times(x, A.nat(1n)), x,
    Nat.add(Nat.mul(xp, 1n), Nat.mul(xn, 0n)), Nat.add(Nat.mul(xp, 0n), Nat.mul(xn, 1n)), Nat.mul(xd, 1n), xp, xn, xd,
    F.times_via(x, A.nat(1n), xp, xn, xd, 1n, 0n, 1n, F.exact_parts(x), F.literal_parts(1n, 0n, 0n)),
    F.exact_parts(x),
    Q.product_one_exact_balance(xp, xn, xd))

def affine_from_end_minus(+a: T.Rat, +x: T.Rat, +t: T.Rat) -> R.Same(S.blend(t, a, x), A.minus(a, A.times(t, A.minus(a, x)))):
  +ap = F.credit(a)
  +an = F.debit(a)
  +ad = R.denominator(a)
  +xp = F.credit(x)
  +xn = F.debit(x)
  +xd = R.denominator(x)
  +tp = F.credit(t)
  +tn = F.debit(t)
  +td = R.denominator(t)
  F.same_via(A.plus(A.times(A.minus(A.nat(1n), t), a), A.times(t, x)), A.minus(a, A.times(t, A.minus(a, x))),
    Nat.add(Nat.mul(Nat.add(Nat.mul(Nat.add(Nat.mul(1n, td), Nat.mul(tn, 1n)), ap), Nat.mul(Nat.add(Nat.mul(0n, td), Nat.mul(tp, 1n)), an)), Nat.mul(td, xd)), Nat.mul(Nat.add(Nat.mul(tp, xp), Nat.mul(tn, xn)), Nat.mul(Nat.mul(1n, td), ad))), Nat.add(Nat.mul(Nat.add(Nat.mul(Nat.add(Nat.mul(1n, td), Nat.mul(tn, 1n)), an), Nat.mul(Nat.add(Nat.mul(0n, td), Nat.mul(tp, 1n)), ap)), Nat.mul(td, xd)), Nat.mul(Nat.add(Nat.mul(tp, xn), Nat.mul(tn, xp)), Nat.mul(Nat.mul(1n, td), ad))), Nat.mul(Nat.mul(Nat.mul(1n, td), ad), Nat.mul(td, xd)), Nat.add(Nat.mul(ap, Nat.mul(td, Nat.mul(ad, xd))), Nat.mul(Nat.add(Nat.mul(tp, Nat.add(Nat.mul(an, xd), Nat.mul(xp, ad))), Nat.mul(tn, Nat.add(Nat.mul(ap, xd), Nat.mul(xn, ad)))), ad)), Nat.add(Nat.mul(an, Nat.mul(td, Nat.mul(ad, xd))), Nat.mul(Nat.add(Nat.mul(tp, Nat.add(Nat.mul(ap, xd), Nat.mul(xn, ad))), Nat.mul(tn, Nat.add(Nat.mul(an, xd), Nat.mul(xp, ad)))), ad)), Nat.mul(ad, Nat.mul(td, Nat.mul(ad, xd))),
    F.plus_via(A.times(A.minus(A.nat(1n), t), a), A.times(t, x), Nat.add(Nat.mul(Nat.add(Nat.mul(1n, td), Nat.mul(tn, 1n)), ap), Nat.mul(Nat.add(Nat.mul(0n, td), Nat.mul(tp, 1n)), an)), Nat.add(Nat.mul(Nat.add(Nat.mul(1n, td), Nat.mul(tn, 1n)), an), Nat.mul(Nat.add(Nat.mul(0n, td), Nat.mul(tp, 1n)), ap)), Nat.mul(Nat.mul(1n, td), ad), Nat.add(Nat.mul(tp, xp), Nat.mul(tn, xn)), Nat.add(Nat.mul(tp, xn), Nat.mul(tn, xp)), Nat.mul(td, xd), F.times_via(A.minus(A.nat(1n), t), a, Nat.add(Nat.mul(1n, td), Nat.mul(tn, 1n)), Nat.add(Nat.mul(0n, td), Nat.mul(tp, 1n)), Nat.mul(1n, td), ap, an, ad, F.minus_via(A.nat(1n), t, 1n, 0n, 1n, tp, tn, td, F.literal_parts(1n, 0n, 0n), F.exact_parts(t)), F.exact_parts(a)), F.times_via(t, x, tp, tn, td, xp, xn, xd, F.exact_parts(t), F.exact_parts(x))),
    F.minus_via(a, A.times(t, A.minus(a, x)), ap, an, ad, Nat.add(Nat.mul(tp, Nat.add(Nat.mul(ap, xd), Nat.mul(xn, ad))), Nat.mul(tn, Nat.add(Nat.mul(an, xd), Nat.mul(xp, ad)))), Nat.add(Nat.mul(tp, Nat.add(Nat.mul(an, xd), Nat.mul(xp, ad))), Nat.mul(tn, Nat.add(Nat.mul(ap, xd), Nat.mul(xn, ad)))), Nat.mul(td, Nat.mul(ad, xd)), F.exact_parts(a), F.times_via(t, A.minus(a, x), tp, tn, td, Nat.add(Nat.mul(ap, xd), Nat.mul(xn, ad)), Nat.add(Nat.mul(an, xd), Nat.mul(xp, ad)), Nat.mul(ad, xd), F.exact_parts(t), F.minus_via(a, x, ap, an, ad, xp, xn, xd, F.exact_parts(a), F.exact_parts(x)))),
    Q.affine_from_end_minus_balance(ap, an, ad, xp, xn, xd, tp, tn, td))
