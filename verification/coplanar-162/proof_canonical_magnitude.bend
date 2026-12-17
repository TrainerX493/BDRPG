import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_interval.bend as I
import ./proof_support_nat.bend as N
import ./proof_support_order_nat.bend as H
import ./proof_canonical_classify.bend as C
import ./proof_canonical_orientation.bend as Z
import ./proof_canonical_integer.bend as K

def eq_flip(c: Cmp) -> {Cmp.is_eq(c) == Cmp.is_eq(Z.reverse_cmp(c)) : Bool}:
  match c:
    case LT{}:
      {==}
    case EQ{}:
      {==}
    case GT{}:
      {==}

def nat_eq_flip(+a: Nat, +b: Nat) -> {Nat.is_eq(a, b) == Nat.is_eq(b, a) : Bool}:
  %Z.nat_reverse(a, b) : {Nat.is_eq(a, b) == Cmp.is_eq(_) : Bool}
  eq_flip(Nat.cmp(a, b))

def or_false(a: Bool) -> {a || False{} == a : Bool}:
  match a:
    case True{}:
      {==}
    case False{}:
      {==}

def pos_zero(+base: Nat, +g: Nat) -> {A.eq(K.pos(base, g), A.nat(0n)) == Nat.is_eq(g, 0n) : Bool}:
  Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(K.pos(base, g), A.nat(0n)),
    Nat.cmp(g, 0n), K.pos_cmp_nat(base, g, 0n))

def neg_zero(+base: Nat, +g: Nat) -> {A.eq(K.neg(base, g), A.nat(0n)) == Nat.is_eq(g, 0n) : Bool}:
  %nat_eq_flip(0n, g) : {A.eq(K.neg(base, g), A.nat(0n)) == _ : Bool}
  %N.add_zero(g) : {A.eq(K.neg(base, g), A.nat(0n)) == Nat.is_eq(0n, _) : Bool}
  Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(K.neg(base, g), A.nat(0n)), Nat.cmp(0n, Nat.add(g, 0n)),
    K.neg_cmp_nat(base, g, 0n))

def pos_step(+base: Nat, +g: Nat) -> {I.one_step(K.pos(base, g)) == Nat.is_eq(g, 1n) : Bool}:
  %Equal.sym(Cmp, A.cmp(K.pos(base, g), A.nat(1n)), Nat.cmp(g, 1n), K.pos_cmp_nat(base, g, 1n)) :
    {Cmp.is_eq(_) || A.eq(K.pos(base, g), A.negative(A.nat(1n))) == Nat.is_eq(g, 1n) : Bool}
  %Equal.sym(Cmp, A.cmp(K.pos(base, g), A.negative(A.nat(1n))), Nat.cmp(Nat.add(g, 1n), 0n),
      K.pos_cmp_neg_nat(base, g, 1n)) :
    {Nat.is_eq(g, 1n) || Cmp.is_eq(_) == Nat.is_eq(g, 1n) : Bool}
  %C.increment(g) : {Nat.is_eq(g, 1n) || Nat.is_eq(_, 0n) == Nat.is_eq(g, 1n) : Bool}
  or_false(Nat.is_eq(g, 1n))

def neg_step(+base: Nat, +g: Nat) -> {I.one_step(K.neg(base, g)) == Nat.is_eq(g, 1n) : Bool}:
  %Equal.sym(Cmp, A.cmp(K.neg(base, g), A.nat(1n)), Nat.cmp(0n, Nat.add(g, 1n)), K.neg_cmp_nat(base, g, 1n)) :
    {Cmp.is_eq(_) || A.eq(K.neg(base, g), A.negative(A.nat(1n))) == Nat.is_eq(g, 1n) : Bool}
  %Equal.sym(Cmp, A.cmp(K.neg(base, g), A.negative(A.nat(1n))), Nat.cmp(1n, g),
      K.neg_cmp_neg_nat(base, g, 1n)) :
    {Nat.is_eq(0n, Nat.add(g, 1n)) || Cmp.is_eq(_) == Nat.is_eq(g, 1n) : Bool}
  %C.increment(g) : {Nat.is_eq(0n, _) || Nat.is_eq(1n, g) == Nat.is_eq(g, 1n) : Bool}
  nat_eq_flip(1n, g)

def cmp_pos_neg(+base: Nat, +g: Nat) -> {A.cmp(K.pos(base, g), K.neg(base, g)) == Nat.cmp(Nat.add(g, g), 0n) : Cmp}:
  %Equal.sym(Cmp, A.cmp(K.pos(base, g), K.neg(base, g)),
      Nat.cmp(Nat.add(Nat.add(base, g), Nat.add(base, g)), Nat.add(base, base)),
      K.compare(Nat.add(base, g), base, base, Nat.add(base, g))) :
    {_ == Nat.cmp(Nat.add(g, g), 0n) : Cmp}
  %Equal.sym(Nat, Nat.add(Nat.add(base, g), Nat.add(base, g)), Nat.add(Nat.add(base, base), Nat.add(g, g)),
      H.move_left(base, g, base, g)) :
    {Nat.cmp(_, Nat.add(base, base)) == Nat.cmp(Nat.add(g, g), 0n) : Cmp}
  %N.add_zero(Nat.add(base, base)) :
    {Nat.cmp(Nat.add(Nat.add(base, base), Nat.add(g, g)), _) == Nat.cmp(Nat.add(g, g), 0n) : Cmp}
  H.cancel_cmp(Nat.add(base, base), Nat.add(g, g), 0n)

def same_choice(flag: Bool, +r: T.Rat) -> {Bool.pick(T.Rat, flag, r, r) == r : T.Rat}:
  match flag:
    case True{}:
      {==}
    case False{}:
      {==}

def zero_max_right(+base: Nat) ->
    {A.maximum(K.pos(base, 0n), K.neg(base, 0n)) == K.pos(base, 0n) : T.Rat}:
  %Equal.sym(Nat, Nat.add(base, 0n), base, N.add_zero(base)) :
    {A.maximum(K.pos(base, 0n), K.integral(base, _)) == K.pos(base, 0n) : T.Rat}
  %Equal.sym(Nat, Nat.add(base, 0n), base, N.add_zero(base)) :
    {A.maximum(K.integral(_, base), K.integral(base, base)) == K.integral(_, base) : T.Rat}
  same_choice(A.le(K.integral(base, base), K.integral(base, base)), K.integral(base, base))

def zero_max_left(+base: Nat) ->
    {A.maximum(K.neg(base, 0n), K.pos(base, 0n)) == K.pos(base, 0n) : T.Rat}:
  %Equal.sym(Nat, Nat.add(base, 0n), base, N.add_zero(base)) :
    {A.maximum(K.integral(base, _), K.pos(base, 0n)) == K.pos(base, 0n) : T.Rat}
  %Equal.sym(Nat, Nat.add(base, 0n), base, N.add_zero(base)) :
    {A.maximum(K.integral(base, base), K.integral(_, base)) == K.integral(_, base) : T.Rat}
  same_choice(A.le(K.integral(base, base), K.integral(base, base)), K.integral(base, base))

def max_pos_first(+base: Nat, +g: Nat) ->
    {A.maximum(K.pos(base, g), K.neg(base, g)) == K.pos(base, g) : T.Rat}:
  match g:
    case 0n:
      zero_max_right(base)
    case 1n+h:
      %Equal.sym(Cmp, A.cmp(K.pos(base, 1n+h), K.neg(base, 1n+h)), GT{}, cmp_pos_neg(base, 1n+h)) :
        {Bool.pick(T.Rat, Cmp.is_le(_), K.neg(base, 1n+h), K.pos(base, 1n+h)) == K.pos(base, 1n+h) : T.Rat}
      {==}

def max_pos_last(+base: Nat, +g: Nat) ->
    {A.maximum(K.neg(base, g), K.pos(base, g)) == K.pos(base, g) : T.Rat}:
  match g:
    case 0n:
      zero_max_left(base)
    case 1n+h:
      %Z.rat_reverse(K.pos(base, 1n+h), K.neg(base, 1n+h)) :
        {Bool.pick(T.Rat, Cmp.is_le(_), K.pos(base, 1n+h), K.neg(base, 1n+h)) == K.pos(base, 1n+h) : T.Rat}
      %Equal.sym(Cmp, A.cmp(K.pos(base, 1n+h), K.neg(base, 1n+h)), GT{}, cmp_pos_neg(base, 1n+h)) :
        {Bool.pick(T.Rat, Cmp.is_le(Z.reverse_cmp(_)), K.pos(base, 1n+h), K.neg(base, 1n+h)) == K.pos(base, 1n+h) : T.Rat}
      {==}
