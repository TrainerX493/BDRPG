import Base
import ./arithmetic.bend as A
import ./contact_spec.bend as S

def upper(hi: Nat, x: Nat) -> {Nat.sub(x, hi) == S.distance(Nat.min(hi, x), x) : Nat}:
  match hi x:
    case 0n _:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+h 1n+p:
      upper(h, p)

# The nearest-point distance is the larger of the left and right deficits.
def deficits(lo: Nat, x: Nat, span: Nat) ->
    {Nat.max(Nat.sub(lo, x), Nat.sub(x, Nat.add(lo, span))) ==
      S.distance(Nat.min(Nat.add(lo, span), Nat.max(lo, x)), x) : Nat}:
  match lo x:
    case 0n _:
      upper(span, x)
    case 1n+l 0n:
      %A.min_right(l, span) : {1n+_ == S.distance(1n+Nat.min(Nat.add(l, span), l), 0n) : Nat}
      {==}
    case 1n+l 1n+p:
      deficits(l, p, span)

def and_true(b: Bool) -> {(b && True{}) == b : Bool}:
  match b:
    case False{}:
      {==}
    case True{}:
      {==}

def max_lt(a: Nat, b: Nat, r: Nat) ->
    {(Nat.is_lt(a, r) && Nat.is_lt(b, r)) == Nat.is_lt(Nat.max(a, b), r) : Bool}:
  match a b r:
    case 0n 0n 0n:
      {==}
    case 0n 1n+_ 0n:
      {==}
    case 0n _ 1n+_:
      {==}
    case 1n+_ 0n 0n:
      {==}
    case 1n+p 0n 1n+k:
      and_true(Nat.is_lt(p, k))
    case 1n+_ 1n+_ 0n:
      {==}
    case 1n+p 1n+q 1n+k:
      max_lt(p, q, k)

def sub_lt(a: Nat, b: Nat, -r: Nat) ->
    {Nat.is_lt(a, Nat.add(b, 1n+r)) == Nat.is_lt(Nat.sub(a, b), 1n+r) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      sub_lt(p, q, r)

def within(+x: Nat, +r: Nat, +lo: Nat, +span: Nat) ->
    {(Nat.is_lt(Nat.double(lo), Nat.add(x, 1n+r)) &&
      Nat.is_lt(x, Nat.add(Nat.double(Nat.add(lo, span)), 1n+r))) == S.within(x, 1n+r, lo, span) : Bool}:
  +a = Nat.double(lo)
  +b = Nat.double(span)
  -bounds = Nat.is_lt(a, Nat.add(x, 1n+r)) && Nat.is_lt(x, Nat.add(Nat.double(Nat.add(lo, span)), 1n+r))
  %Equal.sym(Nat, Nat.double(Nat.add(lo, span)), Nat.add(a, b), A.distribute(lo, span)) :
    {bounds == Nat.is_lt(S.distance(Nat.min(_, Nat.max(a, x)), x), 1n+r) : Bool}
  %deficits(a, x, b) :
    {bounds == Nat.is_lt(_, 1n+r) : Bool}
  %max_lt(Nat.sub(a, x), Nat.sub(x, Nat.add(a, b)), 1n+r) :
    {bounds == _ : Bool}
  %sub_lt(a, x, r) :
    {bounds == (_ && Nat.is_lt(Nat.sub(x, Nat.add(a, b)), 1n+r)) : Bool}
  %sub_lt(x, Nat.add(a, b), r) :
    {bounds == (Nat.is_lt(a, Nat.add(x, 1n+r)) && _) : Bool}
  %A.distribute(lo, span) :
    {bounds == (Nat.is_lt(a, Nat.add(x, 1n+r)) && Nat.is_lt(x, Nat.add(_, 1n+r))) : Bool}
  {==}

# w is the sum of the two foot positions, k the span plus the lower offset.
def window(+w: Nat, +lo: Nat, k: Nat, a: Nat) -> Bool:
  Nat.is_lt(Nat.double(lo), Nat.add(w, Nat.double(1n+a))) && Nat.is_lt(w, Nat.double(Nat.add(lo, k)))

def horizontal(+w: Nat, +lo: Nat, +s: Nat, +a: Nat) ->
    {window(w, lo, Nat.add(s, 1n+a), a) == S.within(w, Nat.double(1n+a), lo, s) : Bool}:
  -lhs = window(w, lo, Nat.add(s, 1n+a), a)
  %within(w, 1n+Nat.double(a), lo, s) : {lhs == _ : Bool}
  -first = Nat.is_lt(Nat.double(lo), Nat.add(w, Nat.double(1n+a)))
  %A.distribute(Nat.add(lo, s), 1n+a) : {lhs == (first && Nat.is_lt(w, _)) : Bool}
  %A.assoc(lo, s, 1n+a) : {(first && Nat.is_lt(w, Nat.double(_))) ==
    (first && Nat.is_lt(w, Nat.double(Nat.add(Nat.add(lo, s), 1n+a)))) : Bool}
  {==}

def vertical(+w: Nat, +lo: Nat, +s: Nat, +h: Nat) ->
    {window(w, lo, Nat.add(s, 0n), h) == S.within(Nat.add(1n+h, w), 1n+h, lo, s) : Bool}:
  +r = {1n+h : Nat}
  +end = Nat.double(Nat.add(lo, s))
  -lhs = window(w, lo, Nat.add(s, 0n), h)
  %within(Nat.add(r, w), h, lo, s) : {lhs == _ : Bool}
  %A.commute(w, r) : {lhs == (Nat.is_lt(Nat.double(lo), Nat.add(_, r)) &&
    Nat.is_lt(Nat.add(r, w), Nat.add(end, r))) : Bool}
  -last = Nat.is_lt(Nat.add(r, w), Nat.add(end, r))
  %A.twice(r) : {(Nat.is_lt(Nat.double(lo), Nat.add(w, _)) &&
    Nat.is_lt(w, Nat.double(Nat.add(lo, Nat.add(s, 0n))))) ==
    (Nat.is_lt(Nat.double(lo), Nat.add(Nat.add(w, r), r)) && last) : Bool}
  -first = Nat.is_lt(Nat.double(lo), Nat.add(Nat.add(w, r), r))
  %A.assoc(w, r, r) : {(Nat.is_lt(Nat.double(lo), _) &&
    Nat.is_lt(w, Nat.double(Nat.add(lo, Nat.add(s, 0n))))) == (first && last) : Bool}
  %A.zero(s) : {(first && Nat.is_lt(w, Nat.double(Nat.add(lo, Nat.add(s, 0n))))) ==
    (first && Nat.is_lt(Nat.add(r, w), Nat.add(Nat.double(Nat.add(lo, _)), r))) : Bool}
  +top = Nat.double(Nat.add(lo, Nat.add(s, 0n)))
  %A.commute(r, top) : {(first && Nat.is_lt(w, top)) ==
    (first && Nat.is_lt(Nat.add(r, w), _)) : Bool}
  %A.cancel(r, w, top) : {(first && Cmp.is_lt(_)) ==
    (first && Nat.is_lt(Nat.add(r, w), Nat.add(r, top))) : Bool}
  {==}
