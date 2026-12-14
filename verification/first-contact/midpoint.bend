import Base
import ./arithmetic.bend as A
import ./clamp.bend as C

def meets(p: Nat, q: Nat, +lo: Nat, k: Nat, a: Nat) -> Bool:
  Nat.is_lt(lo, Nat.add(q, 1n+a)) && Nat.is_lt(p, Nat.add(lo, k))

def even(x: Nat, y: Nat) ->
    {Nat.is_lt(x, y) == Nat.is_lt(Nat.double(x), Nat.double(y)) : Bool}:
  match x y:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      even(p, q)

def lower(x: Nat, y: Nat) ->
    {Nat.is_lt(x, 1n+y) == Nat.is_lt(Nat.double(x), 1n+Nat.double(y)) : Bool}:
  match x y:
    case 0n _:
      {==}
    case 1n+p 0n:
      A.lt_zero(p)
    case 1n+p 1n+q:
      lower(p, q)

def upper(x: Nat, y: Nat) ->
    {Nat.is_lt(x, y) == Nat.is_lt(1n+Nat.double(x), Nat.double(y)) : Bool}:
  match x y:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      upper(p, q)

def still(+p: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {meets(p, p, lo, k, a) == C.window(Nat.add(p, p), lo, k, a) : Bool}:
  +hi = Nat.add(p, 1n+a)
  -lhs = meets(p, p, lo, k, a)
  %Equal.sym(Nat, Nat.add(p, p), Nat.double(p), A.twice(p)) : {lhs == C.window(_, lo, k, a) : Bool}
  %A.distribute(p, 1n+a) : {lhs == (Nat.is_lt(Nat.double(lo), _) &&
    Nat.is_lt(Nat.double(p), Nat.double(Nat.add(lo, k)))) : Bool}
  %even(lo, hi) : {lhs == (_ && Nat.is_lt(Nat.double(p), Nat.double(Nat.add(lo, k)))) : Bool}
  %even(p, Nat.add(lo, k)) : {lhs == (Nat.is_lt(lo, hi) && _) : Bool}
  {==}

# Doubling makes a midpoint odd. Strict lower and upper tests then use
# opposite endpoints of this unit interval, even for a flat solid.
def unit(+p: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {meets(p, 1n+p, lo, k, a) == C.window(1n+Nat.double(p), lo, k, a) : Bool}:
  +hi = Nat.add(p, 1n+a)
  -lhs = meets(p, 1n+p, lo, k, a)
  %A.distribute(p, 1n+a) : {lhs == (Nat.is_lt(Nat.double(lo), 1n+_) &&
    Nat.is_lt(1n+Nat.double(p), Nat.double(Nat.add(lo, k)))) : Bool}
  %lower(lo, hi) : {lhs == (_ && Nat.is_lt(1n+Nat.double(p), Nat.double(Nat.add(lo, k)))) : Bool}
  %upper(p, Nat.add(lo, k)) : {lhs == (Nat.is_lt(lo, 1n+hi) && _) : Bool}
  {==}
