import Base
import ./proof_support_nat.bend as N

def move_left(+a: Nat, +b: Nat, +c: Nat, +d: Nat) ->
    {Nat.add(Nat.add(a, b), Nat.add(c, d)) == Nat.add(Nat.add(a, c), Nat.add(b, d)) : Nat}:
  %Equal.sym(Nat, Nat.add(Nat.add(a, c), Nat.add(b, d)), Nat.add(a, Nat.add(c, Nat.add(b, d))),
      N.add_assoc(a, c, Nat.add(b, d))) : {Nat.add(Nat.add(a, b), Nat.add(c, d)) == _ : Nat}
  %N.swap_first(b, c, d) : {Nat.add(Nat.add(a, b), Nat.add(c, d)) == Nat.add(a, _) : Nat}
  N.add_assoc(a, b, Nat.add(c, d))

def center_prefix(+a: Nat, +b: Nat, +c: Nat, +d: Nat) ->
    {Nat.add(Nat.add(a, b), Nat.add(c, d)) == Nat.add(Nat.add(b, c), Nat.add(a, d)) : Nat}:
  %N.add_comm(b, a) : {Nat.add(_, Nat.add(c, d)) == Nat.add(Nat.add(b, c), Nat.add(a, d)) : Nat}
  move_left(b, a, c, d)

def transport_gap(-a: Nat, -b: Nat, -c: Nat, -d: Nat, left: {a == c : Nat},
    right: {b == d : Nat}, pass: N.Gap(a, b)) -> N.Gap(c, d):
  %left : N.Gap(_, d)
  %right : N.Gap(a, _)
  pass

def join_gap_equations(+a: Nat, -b: Nat, +c: Nat, -d: Nat, +g: Nat, +h: Nat,
    left: {Nat.add(a, g) == b : Nat}, right: {Nat.add(c, h) == d : Nat}) ->
    {Nat.add(Nat.add(a, c), Nat.add(g, h)) == Nat.add(b, d) : Nat}:
  %left : {Nat.add(Nat.add(a, c), Nat.add(g, h)) == Nat.add(_, d) : Nat}
  %right : {Nat.add(Nat.add(a, c), Nat.add(g, h)) == Nat.add(Nat.add(a, g), _) : Nat}
  move_left(a, c, g, h)

def sum_gap_right(+a: Nat, -b: Nat, +c: Nat, -d: Nat, +g: Nat,
    left: {Nat.add(a, g) == b : Nat}, right: N.Gap(c, d)) -> N.Gap(Nat.add(a, c), Nat.add(b, d)):
  (+h, e) = right
  (Nat.add(g, h), join_gap_equations(a, b, c, d, g, h, left, e))

def gap_sum(a: Nat, -b: Nat, c: Nat, -d: Nat, ab: N.Gap(a, b), cd: N.Gap(c, d)) ->
    N.Gap(Nat.add(a, c), Nat.add(b, d)):
  (g, equation) = ab
  sum_gap_right(a, b, c, d, g, equation, cd)

def pred(n: Nat) -> Nat:
  match n:
    case 0n:
      0n
    case 1n+p:
      p

def cancel_prefix_eq(p: Nat, -a: Nat, -b: Nat,
    proof: {Nat.add(p, a) == Nat.add(p, b) : Nat}) -> {a == b : Nat}:
  match p:
    case 0n:
      proof
    case 1n+q:
      cancel_prefix_eq(q, a, b,
        Equal.cong(Nat, Nat, f => pred(f), 1n+Nat.add(q, a), 1n+Nat.add(q, b), proof))

def move_prefix(+p: Nat, +a: Nat, -b: Nat, -g: Nat,
    proof: {Nat.add(Nat.add(p, a), g) == Nat.add(p, b) : Nat}) ->
    {Nat.add(p, Nat.add(a, g)) == Nat.add(p, b) : Nat}:
  %N.add_assoc(p, a, g) : {_ == Nat.add(p, b) : Nat}
  proof

def gap_cancel_prefix(+p: Nat, +a: Nat, -b: Nat,
    proof: N.Gap(Nat.add(p, a), Nat.add(p, b))) -> N.Gap(a, b):
  (+g, equation) = proof
  (g, cancel_prefix_eq(p, Nat.add(a, g), b, move_prefix(p, a, b, g, equation)))

def prefixed_rhs(+a: Nat, +b: Nat, +c: Nat, +d: Nat) ->
    {Nat.add(Nat.add(a, b), Nat.add(c, d)) == Nat.add(Nat.add(c, b), Nat.add(a, d)) : Nat}:
  %N.add_comm(b, c) : {Nat.add(Nat.add(a, b), Nat.add(c, d)) == Nat.add(_, Nat.add(a, d)) : Nat}
  center_prefix(a, b, c, d)

def signed_gap_trans(+a: Nat, +an: Nat, +b: Nat, +bn: Nat, +c: Nat, +cn: Nat,
    ab: N.Gap(Nat.add(a, bn), Nat.add(an, b)), bc: N.Gap(Nat.add(b, cn), Nat.add(bn, c))) ->
    N.Gap(Nat.add(a, cn), Nat.add(an, c)):
  gap_cancel_prefix(Nat.add(bn, b), Nat.add(a, cn), Nat.add(an, c),
    transport_gap(Nat.add(Nat.add(a, bn), Nat.add(b, cn)), Nat.add(Nat.add(an, b), Nat.add(bn, c)),
      Nat.add(Nat.add(bn, b), Nat.add(a, cn)), Nat.add(Nat.add(bn, b), Nat.add(an, c)),
      center_prefix(a, bn, b, cn),
      prefixed_rhs(an, b, bn, c),
      gap_sum(Nat.add(a, bn), Nat.add(an, b), Nat.add(b, cn), Nat.add(bn, c), ab, bc)))

def cancel_cmp(p: Nat, -a: Nat, -b: Nat) ->
    {Nat.cmp(Nat.add(p, a), Nat.add(p, b)) == Nat.cmp(a, b) : Cmp}:
  match p:
    case 0n:
      {==}
    case 1n+q:
      cancel_cmp(q, a, b)

def cmp_scale(a: Nat, b: Nat, +f: Nat) ->
    {Nat.cmp(Nat.mul(a, 1n+f), Nat.mul(b, 1n+f)) == Nat.cmp(a, b) : Cmp}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      Equal.trans(Cmp, Nat.cmp(Nat.add(1n+f, Nat.mul(p, 1n+f)), Nat.add(1n+f, Nat.mul(q, 1n+f))),
        Nat.cmp(Nat.mul(p, 1n+f), Nat.mul(q, 1n+f)), Nat.cmp(p, q),
        cancel_cmp(1n+f, Nat.mul(p, 1n+f), Nat.mul(q, 1n+f)), cmp_scale(p, q, f))

def cmp_scale_left(+a: Nat, +b: Nat, +f: Nat) ->
    {Nat.cmp(Nat.mul(1n+f, a), Nat.mul(1n+f, b)) == Nat.cmp(a, b) : Cmp}:
  %N.mul_comm(a, 1n+f) : {Nat.cmp(_, Nat.mul(1n+f, b)) == Nat.cmp(a, b) : Cmp}
  %N.mul_comm(b, 1n+f) : {Nat.cmp(Nat.mul(a, 1n+f), _) == Nat.cmp(a, b) : Cmp}
  cmp_scale(a, b, f)

def cmp_le_scale(+a: Nat, +b: Nat, +f: Nat) ->
    {Nat.is_le(Nat.mul(1n+f, a), Nat.mul(1n+f, b)) == Nat.is_le(a, b) : Bool}:
  Equal.cong(Cmp, Bool, c => Cmp.is_le(c), Nat.cmp(Nat.mul(1n+f, a), Nat.mul(1n+f, b)),
    Nat.cmp(a, b), cmp_scale_left(a, b, f))

def gap_scale(+a: Nat, +b: Nat, +f: Nat, proof: N.Gap(a, b)) ->
    N.Gap(Nat.mul(1n+f, a), Nat.mul(1n+f, b)):
  N.le_sound(Nat.mul(1n+f, a), Nat.mul(1n+f, b),
    Equal.trans(Bool, Nat.is_le(Nat.mul(1n+f, a), Nat.mul(1n+f, b)), Nat.is_le(a, b), True{},
      cmp_le_scale(a, b, f), N.le_complete(a, b, proof)))

def gap_descale(+a: Nat, +b: Nat, +f: Nat, proof: N.Gap(Nat.mul(1n+f, a), Nat.mul(1n+f, b))) ->
    N.Gap(a, b):
  N.le_sound(a, b,
    Equal.trans(Bool, Nat.is_le(a, b), Nat.is_le(Nat.mul(1n+f, a), Nat.mul(1n+f, b)), True{},
      Equal.sym(Bool, Nat.is_le(Nat.mul(1n+f, a), Nat.mul(1n+f, b)), Nat.is_le(a, b), cmp_le_scale(a, b, f)),
      N.le_complete(Nat.mul(1n+f, a), Nat.mul(1n+f, b), proof)))
