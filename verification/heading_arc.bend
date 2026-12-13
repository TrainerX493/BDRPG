import Base
import ./connections.bend as C
import ./heading_spec.bend as S
import ./heading_turns.bend as T

def le_refl(n: Nat) -> {Nat.is_le(n, n) == True{} : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      le_refl(p)

def weaken(n: Nat, m: Nat, ok: {Nat.is_le(n, m) == True{} : Bool}) ->
    {Nat.is_le(n, 1n+m) == True{} : Bool}:
  match n m:
    case 0n _:
      {==}
    case 1n+p 0n:
      Empty.absurd({Nat.is_le(p, 0n) == True{} : Bool}, T.absurd(ok))
    case 1n+p 1n+q:
      weaken(p, q, ok)

def sub_bound(+n: Nat, +k: Nat) -> {Nat.is_le(Nat.sub(n, k), n) == True{} : Bool}:
  match n k:
    case 0n _:
      {==}
    case 1n+p 0n:
      le_refl(p)
    case 1n+p 1n+q:
      weaken(Nat.sub(p, q), p, sub_bound(p, q))

def or_flip(a: Bool, b: Bool) -> {Bool.or(a, b) == Bool.or(b, a) : Bool}:
  match a b:
    case False{} False{}:
      {==}
    case False{} True{}:
      {==}
    case True{} False{}:
      {==}
    case True{} True{}:
      {==}

def le_min(a: Nat, b: Nat, +m: Nat) ->
    {Nat.is_le(Nat.min(a, b), m) == Bool.or(Nat.is_le(a, m), Nat.is_le(b, m)) : Bool}:
  match a b m:
    case 0n _ 0n:
      {==}
    case 0n _ 1n+q:
      {==}
    case 1n+u 0n 0n:
      {==}
    case 1n+u 0n 1n+q:
      or_flip(True{}, Nat.is_le(u, q))
    case 1n+u 1n+v 0n:
      {==}
    case 1n+u 1n+v 1n+q:
      le_min(u, v, q)

def close(+a: Nat, +b: Nat, +m: Nat) -> Bool:
  Nat.is_le(S.clockwise(b, a), m) || Nat.is_le(S.clockwise(a, b), m)

def within(+a: Nat, +b: Nat, m: Nat) -> Bool:
  Nat.is_le(C.arc(a, b), m)

def north(+p: Nat, +m: Nat, ok: {Nat.is_le(1n+p, 31n) == True{} : Bool}) ->
    {Nat.is_le(Nat.min(1n+p, Nat.sub(31n, p)), m) == close(1n+p, 0n, m) : Bool}:
  -lhs = Nat.is_le(Nat.min(1n+p, Nat.sub(31n, p)), m)
  +back = Nat.sub(31n, p)
  %Equal.sym(Nat, T.wrap(back), back, T.wrap_small(back, sub_bound(31n, p))) :
    {lhs == Bool.or(Nat.is_le(S.clockwise(0n, 1n+p), m), Nat.is_le(_, m)) : Bool}
  %Equal.sym(Nat, T.wrap(33n+p), 1n+p,
    Equal.trans(Nat, T.wrap(33n+p), T.wrap(1n+p), 1n+p, T.period(1n+p), T.wrap_small(1n+p, ok))) :
    {lhs == Bool.or(Nat.is_le(_, m), Nat.is_le(back, m)) : Bool}
  le_min(1n+p, back, m)

# Simultaneously decrement both headings. This leaves the gap and both directed arcs unchanged.
def agree(+a: Nat, +b: Nat, +m: Nat, ax: {Nat.is_le(a, 31n) == True{} : Bool},
    bx: {Nat.is_le(b, 31n) == True{} : Bool}) -> {within(a, b, m) == close(a, b, m) : Bool}:
  match a b:
    case 0n 0n:
      %Equal.sym(Bool, Nat.is_le(0n, m), True{}, T.zero_le(m)) : {_ == Bool.or(_, _) : Bool}
      {==}
    case 0n 1n+q:
      %or_flip(Nat.is_le(S.clockwise(0n, 1n+q), m), Nat.is_le(S.clockwise(1n+q, 0n), m)) :
        {within(0n, 1n+q, m) == _ : Bool}
      north(q, m, bx)
    case 1n+p 0n:
      %Equal.sym(Nat, Nat.add(1n+p, 0n), 1n+p, T.add_zero(1n+p)) :
        {Nat.is_le(Nat.min(_, Nat.sub(32n, _)), m) == close(1n+p, 0n, m) : Bool}
      north(p, m, ax)
    case 1n+p 1n+q:
      agree(p, q, m, weaken(p, 30n, ax), weaken(q, 30n, bx))
