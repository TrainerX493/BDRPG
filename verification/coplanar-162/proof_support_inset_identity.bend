import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_ops.bend as G
import ./proof_support_int_project.bend as Z
import ./proof_support_adequacy.bend as Q
import ./proof_support_width_shift.bend as W
import ./proof_support_blend_ends.bend as B
import ./proof_support_order.bend as O

def cmp_lt_le(c: Cmp, strict: {Cmp.is_lt(c) == True{} : Bool}) -> {Cmp.is_le(c) == True{} : Bool}:
  match c:
    case LT{}:
      {==}
    case EQ{}:
      {==}
    case GT{}:
      Empty.absurd({False{} == True{} : Bool}, N.false_not_true(strict))

def fits_nat_strict(+cp: Nat, +wp: Nat, yes: {Nat.is_lt(Nat.add(wp, 1n), Nat.add(cp, 1n)) == True{} : Bool}) ->
    {Nat.is_lt(wp, cp) == True{} : Bool}:
  %N.add_comm(wp, 1n) : {Nat.is_lt(_, 1n+cp) == True{} : Bool}
  %N.add_comm(cp, 1n) : {Nat.is_lt(Nat.add(wp, 1n), _) == True{} : Bool}
  yes

def fits_nat(+cp: Nat, +wp: Nat, yes: {Nat.is_lt(Nat.add(wp, 1n), Nat.add(cp, 1n)) == True{} : Bool}) ->
    {Nat.is_le(wp, cp) == True{} : Bool}:
  cmp_lt_le(Nat.cmp(wp, cp), fits_nat_strict(cp, wp, yes))

def subtract_then_add(+a: Nat, +b: Nat, le: {Nat.is_le(b, a) == True{} : Bool}) ->
    {Nat.add(Nat.sub(a, b), b) == a : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({1n+q == 0n : Nat}, N.false_not_true(le))
    case 1n+p 0n:
      N.add_zero(1n+p)
    case 1n+p 1n+q:
      %Equal.sym(Nat, Nat.add(Nat.sub(p, q), 1n+q), 1n+Nat.add(Nat.sub(p, q), q), N.add_succ(Nat.sub(p, q), q)) :
        {_ == 1n+p : Nat}
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(Nat.sub(p, q), q), p, subtract_then_add(p, q, le))

def pad_plus_width(+cp: Nat, +wp: Nat, yes: {Nat.is_lt(Nat.add(wp, 1n), Nat.add(cp, 1n)) == True{} : Bool}) ->
    {Nat.add(Nat.sub(cp, wp), Nat.add(wp, 1n)) == Nat.add(cp, 1n) : Nat}:
  %N.add_assoc(Nat.sub(cp, wp), wp, 1n) : {_ == Nat.add(cp, 1n) : Nat}
  Equal.cong(Nat, Nat, x => Nat.add(x, 1n), Nat.add(Nat.sub(cp, wp), wp), cp,
    subtract_then_add(cp, wp, fits_nat(cp, wp, yes)))

def replaced_debit(+p: Nat, +d: Nat, +pad: Nat, +w: Nat) ->
    {Nat.add(p, Nat.mul(d, Nat.add(pad, w))) == Nat.add(Nat.mul(d, w), Nat.add(p, Nat.mul(d, pad))) : Nat}:
  %Equal.sym(Nat, Nat.mul(d, Nat.add(pad, w)), Nat.add(Nat.mul(d, pad), Nat.mul(d, w)),
      M.mul_distrib_right(d, pad, w)) : {Nat.add(p, _) == Nat.add(Nat.mul(d, w), Nat.add(p, Nat.mul(d, pad))) : Nat}
  %N.add_comm(Nat.mul(d, pad), p) : {Nat.add(p, Nat.add(Nat.mul(d, pad), Nat.mul(d, w))) == Nat.add(Nat.mul(d, w), _) : Nat}
  B.swap_ends(p, Nat.mul(d, pad), Nat.mul(d, w))

def inset_lower_shape(+a: T.Rat, +pad: Nat, +w: Nat) ->
    {W.up(W.down(a, Nat.add(pad, w)), w) == B.shift(W.down(a, pad), Nat.mul(R.denominator(a), w)) : T.Rat}:
  T.Frac{+p, +n, +d} = a
  Z.frac_cong(Nat.add(p, Nat.mul(1n+d, w)), Nat.add(n, Nat.mul(1n+d, Nat.add(pad, w))),
    Nat.add(Nat.mul(1n+d, w), p), Nat.add(Nat.mul(1n+d, w), Nat.add(n, Nat.mul(1n+d, pad))), d,
    N.add_comm(p, Nat.mul(1n+d, w)), replaced_debit(n, 1n+d, pad, w))

def inset_upper_shape(+a: T.Rat, +pad: Nat, +w: Nat) ->
    {W.down(W.up(a, Nat.add(pad, w)), w) == B.shift(W.up(a, pad), Nat.mul(R.denominator(a), w)) : T.Rat}:
  T.Frac{+p, +n, +d} = a
  Z.frac_cong(Nat.add(p, Nat.mul(1n+d, Nat.add(pad, w))), Nat.add(n, Nat.mul(1n+d, w)),
    Nat.add(Nat.mul(1n+d, w), Nat.add(p, Nat.mul(1n+d, pad))), Nat.add(Nat.mul(1n+d, w), n), d,
    replaced_debit(p, 1n+d, pad, w), N.add_comm(n, Nat.mul(1n+d, w)))

def inset_lower(+a: T.Rat, +pad: Nat, +w: Nat, -cell: Nat, split: {Nat.add(pad, w) == cell : Nat}) ->
    R.Same(A.minus(a, A.nat(pad)), A.plus(A.minus(a, A.nat(cell)), A.nat(w))):
  %split : R.Same(A.minus(a, A.nat(pad)), A.plus(A.minus(a, A.nat(_)), A.nat(w)))
  %Equal.sym(T.Rat, A.minus(a, A.nat(pad)), W.down(a, pad), W.down_exact(a, pad)) :
    R.Same(_, A.plus(A.minus(a, A.nat(Nat.add(pad, w))), A.nat(w)))
  %Equal.sym(T.Rat, A.minus(a, A.nat(Nat.add(pad, w))), W.down(a, Nat.add(pad, w)), W.down_exact(a, Nat.add(pad, w))) :
    R.Same(W.down(a, pad), A.plus(_, A.nat(w)))
  %Equal.sym(T.Rat, A.plus(W.down(a, Nat.add(pad, w)), A.nat(w)), W.up(W.down(a, Nat.add(pad, w)), w),
      W.up_exact(W.down(a, Nat.add(pad, w)), w)) : R.Same(W.down(a, pad), _)
  %Equal.sym(T.Rat, W.up(W.down(a, Nat.add(pad, w)), w), B.shift(W.down(a, pad), Nat.mul(R.denominator(a), w)),
      inset_lower_shape(a, pad, w)) : R.Same(W.down(a, pad), _)
  B.shift_same(W.down(a, pad), Nat.mul(R.denominator(a), w))

def inset_upper(+a: T.Rat, +pad: Nat, +w: Nat, -cell: Nat, split: {Nat.add(pad, w) == cell : Nat}) ->
    R.Same(A.plus(a, A.nat(pad)), A.minus(A.plus(a, A.nat(cell)), A.nat(w))):
  %split : R.Same(A.plus(a, A.nat(pad)), A.minus(A.plus(a, A.nat(_)), A.nat(w)))
  %Equal.sym(T.Rat, A.plus(a, A.nat(pad)), W.up(a, pad), W.up_exact(a, pad)) :
    R.Same(_, A.minus(A.plus(a, A.nat(Nat.add(pad, w))), A.nat(w)))
  %Equal.sym(T.Rat, A.plus(a, A.nat(Nat.add(pad, w))), W.up(a, Nat.add(pad, w)), W.up_exact(a, Nat.add(pad, w))) :
    R.Same(W.up(a, pad), A.minus(_, A.nat(w)))
  %Equal.sym(T.Rat, A.minus(W.up(a, Nat.add(pad, w)), A.nat(w)), W.down(W.up(a, Nat.add(pad, w)), w),
      W.down_exact(W.up(a, Nat.add(pad, w)), w)) : R.Same(W.up(a, pad), _)
  %Equal.sym(T.Rat, W.down(W.up(a, Nat.add(pad, w)), w), B.shift(W.up(a, pad), Nat.mul(R.denominator(a), w)),
      inset_upper_shape(a, pad, w)) : R.Same(W.up(a, pad), _)
  B.shift_same(W.up(a, pad), Nat.mul(R.denominator(a), w))
