import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_rational_adequacy.bend as Q
import ./proof_support_nat.bend as N
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as O
import ./proof_support_ops.bend as G
import ./proof_support_point.bend as X

def impossible_false(yes: {True{} == False{} : Bool}) -> Empty:
  N.false_not_true(Equal.sym(Bool, True{}, False{}, yes))

def reverse_nat_false(a: Nat, b: Nat, no: {Nat.is_le(a, b) == False{} : Bool}) ->
    {Nat.is_le(b, a) == True{} : Bool}:
  match a b:
    case 0n 0n:
      Empty.absurd({True{} == True{} : Bool}, impossible_false(no))
    case 0n 1n+q:
      Empty.absurd({False{} == True{} : Bool}, impossible_false(no))
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      reverse_nat_false(p, q, no)

def reverse_cross_false(c: R.SpecCrossSums, no: {Cmp.is_le(P.cmp_cross(c)) == False{} : Bool}) ->
    R.nonnegative_gap(O.flip_cross(c)):
  R.CrossSums{+l, +r} = c
  N.le_sound(r, l, reverse_nat_false(l, r, no))

def reverse_false(+a: T.Rat, +b: T.Rat, no: {A.le(a, b) == False{} : Bool}) -> R.AtMost(b, a):
  %Equal.sym(R.SpecCrossSums, R.cleared_pair(b, a), O.flip_cross(R.cleared_pair(a, b)), O.flip_pair(a, b)) :
    R.nonnegative_gap(_)
  reverse_cross_false(R.cleared_pair(a, b),
    Equal.trans(Bool, Cmp.is_le(P.cmp_cross(R.cleared_pair(a, b))), A.le(a, b), False{},
      Equal.sym(Bool, A.le(a, b), Cmp.is_le(P.cmp_cross(R.cleared_pair(a, b))), P.le_bridge(a, b)), no))

def duplicate_gap(-l: Nat, -r: Nat, pass: N.Gap(l, r)) -> Pair(N.Gap(l, r), N.Gap(l, r)):
  (+g, eq) = pass
  %eq : Pair(N.Gap(l, _), N.Gap(l, _))
  ((g, {==}), (g, {==}))

def duplicate_cross(c: R.SpecCrossSums, pass: R.nonnegative_gap(c)) ->
    Pair(R.nonnegative_gap(c), R.nonnegative_gap(c)):
  R.CrossSums{l, r} = c
  duplicate_gap(l, r, pass)

def first_is_smaller(+a: T.Rat, +b: T.Rat, order: Pair(R.AtMost(a, b), R.AtMost(a, b))) ->
    Pair(R.Minimum(a, b, a), R.Maximum(a, b, b)):
  (min, max) = order
  ((O.le_refl(a), (min, Inl{P.same_refl(a)})),
   (max, (O.le_refl(b), Inr{P.same_refl(b)})))

def second_is_smaller(+a: T.Rat, +b: T.Rat, order: Pair(R.AtMost(b, a), R.AtMost(b, a))) ->
    Pair(R.Minimum(a, b, b), R.Maximum(a, b, a)):
  (min, max) = order
  ((min, (O.le_refl(b), Inr{P.same_refl(b)})),
   (O.le_refl(a), (max, Inl{P.same_refl(a)})))

def chosen_extrema(+a: T.Rat, +b: T.Rat, choose: Bool, reason: {A.le(a, b) == choose : Bool}) ->
    Pair(R.Minimum(a, b, Bool.pick(T.Rat, choose, a, b)), R.Maximum(a, b, Bool.pick(T.Rat, choose, b, a))):
  match choose:
    case True{}:
      first_is_smaller(a, b, duplicate_cross(R.cleared_pair(a, b), P.le_sound(a, b, reason)))
    case False{}:
      second_is_smaller(a, b, duplicate_cross(R.cleared_pair(b, a), reverse_false(a, b, reason)))

def extrema(+a: T.Rat, +b: T.Rat) -> Q.Extrema(a, b):
  chosen_extrema(a, b, A.le(a, b), {==})

def arithmetic_adequacy() -> Q.ArithmeticAdequacy():
  (n => P.natural_embedding(n),
    (z => P.signed_embedding(z),
      (a => P.exact_negation(a),
        (a => b => P.comparison(a, b),
          (a => b => G.operations(a, b),
            (a => b => extrema(a, b), a => b => X.point_equality(a, b)))))))
