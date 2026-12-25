import Base
import ../highest-support-162/subject.bend as S
import ../highest-support-162/order.bend as O
import ./subject.bend as M
import ./statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B

# The model's comparison with the step limit, as plain order between two heights.

def none_left(a: Nat, b: Nat, ab: L.AtMost(a, b)) -> {Nat.sub(a, b) == 0n : Nat}:
  match a b:
    case 0n _:
      {==}
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, O.false_not_true(ab))
    case 1n+p 1n+q:
      none_left(p, q, ab)

def max_right(+a: Nat, +b: Nat, ab: L.AtMost(a, b)) -> {Nat.max(a, b) == b : Nat}:
  match a b:
    case 0n _:
      {==}
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, O.false_not_true(ab))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, h => 1n+h, Nat.max(p, q), q, max_right(p, q, ab))

def max_zero(a: Nat) -> {Nat.max(a, 0n) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+_:
      {==}

# The rise from `low` to `top` is over the limit.
def Over(+low: Nat, +top: Nat, +limit: Nat) -> Type:
  L.AtMost(1n+Nat.add(low, limit), top)

def over_from(+low: Nat, +top: Nat, +limit: Nat, le: L.AtMost(low, top), lt: B.Yes(Nat.is_lt(limit, Nat.sub(top, low)))) -> Over(low, top, limit):
  %N.gap(low, top, le) : L.AtMost(1n+Nat.add(low, limit), _)
  %G.add_succ(low, limit) : L.AtMost(_, Nat.add(low, Nat.sub(top, low)))
  O.add_left(low, 1n+limit, Nat.sub(top, low), N.lt_le(limit, Nat.sub(top, low), lt))

def over_to(+low: Nat, +top: Nat, +limit: Nat, le: L.AtMost(low, top), over: Over(low, top, limit)) -> B.Yes(Nat.is_lt(limit, Nat.sub(top, low))):
  N.le_lt(limit, Nat.sub(top, low), N.cancel(low, 1n+limit, Nat.sub(top, low),
    %Equal.sym(Nat, Nat.add(low, Nat.sub(top, low)), top, N.gap(low, top, le)) : L.AtMost(Nat.add(low, 1n+limit), _)
    %Equal.sym(Nat, Nat.add(low, 1n+limit), 1n+Nat.add(low, limit), G.add_succ(low, limit)) : L.AtMost(_, top)
      over))

# Going up from `low` to `top`, or down from `top` to `low`.
def up(+low: Nat, +top: Nat, le: L.AtMost(low, top)) -> {Nat.max(Nat.sub(low, top), Nat.sub(top, low)) == Nat.sub(top, low) : Nat}:
  %Equal.sym(Nat, Nat.sub(low, top), 0n, none_left(low, top, le)) : {Nat.max(_, Nat.sub(top, low)) == Nat.sub(top, low) : Nat}
  {==}

def down(+low: Nat, +top: Nat, le: L.AtMost(low, top)) -> {Nat.max(Nat.sub(top, low), Nat.sub(low, top)) == Nat.sub(top, low) : Nat}:
  %Equal.sym(Nat, Nat.sub(low, top), 0n, none_left(low, top, le)) : {Nat.max(Nat.sub(top, low), _) == Nat.sub(top, low) : Nat}
  max_zero(Nat.sub(top, low))

def exactly_over(+low: Nat, +top: Nat, +limit: Nat, le: Pair(L.AtMost(low, top), L.AtMost(low, top))) ->
    L.Exactly(B.Yes(Nat.is_lt(limit, Nat.sub(top, low))), Over(low, top, limit)):
  (one, other) = le
  (lt => over_from(low, top, limit, one, lt), over => over_to(low, top, limit, other, over))

def up_is(+low: Nat, +top: Nat, +limit: Nat, le: Pair(L.AtMost(low, top), L.AtMost(low, top))) ->
    L.Exactly(B.Yes(M.too_high(Some{low}, Some{top}, limit)), Over(low, top, limit)):
  (one, other) = le
  %Equal.sym(Nat, Nat.max(Nat.sub(low, top), Nat.sub(top, low)), Nat.sub(top, low), up(low, top, one)) :
    L.Exactly(B.Yes(Nat.is_lt(limit, _)), Over(low, top, limit))
  exactly_over(low, top, limit, N.two(Bool, Nat.is_le(low, top), True{}, other))

def down_is(+low: Nat, +top: Nat, +limit: Nat, le: Pair(L.AtMost(low, top), L.AtMost(low, top))) ->
    L.Exactly(B.Yes(M.too_high(Some{top}, Some{low}, limit)), Over(low, top, limit)):
  (one, other) = le
  %Equal.sym(Nat, Nat.max(Nat.sub(top, low), Nat.sub(low, top)), Nat.sub(top, low), down(low, top, one)) :
    L.Exactly(B.Yes(Nat.is_lt(limit, _)), Over(low, top, limit))
  exactly_over(low, top, limit, N.two(Bool, Nat.is_le(low, top), True{}, other))

# Over the limit to the higher of the two is over the limit to the other one.
def over_max(+low: Nat, +high: Nat, +top: Nat, +limit: Nat, pick: Or({top == low : Nat}, {top == high : Nat}), over: Over(low, top, limit)) -> Over(low, high, limit):
  match pick:
    case Inl{e}:
      Empty.absurd(Over(low, high, limit), N.not_less(low, O.trans(1n+low, 1n+Nat.add(low, limit), low, O.le_add(low, limit),
        %e : L.AtMost(1n+Nat.add(low, limit), _)
          over)))
    case Inr{e}:
      %e : L.AtMost(1n+Nat.add(low, limit), _)
      over
