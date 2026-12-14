import Base
import ./arithmetic.bend as A
import ./contact.bend as M
import ./entry.bend as E
import ./midpoint.bend as I

# k includes the lower expansion. The upper expansion is always positive.
def cut(p: Nat, q: Nat, lo: Nat, k: Nat, a: Nat) -> Maybe<&2, Nat>:
  M.axis(p, q, lo, 0n, k, 1n+a)

def left(p: Nat, e: Nat, ok: Bool, g: Nat) ->
    {E.choose(ok && Nat.is_lt(p, e), g) ==
      E.choose(ok && Nat.is_lt(p, e), Nat.max(g, Nat.sub(p, e))) : Maybe<&2, Nat>}:
  match p e ok:
    case 0n _ _:
      %A.max_zero(g) : {E.choose(ok && Nat.is_lt(0n, e), _) ==
        E.choose(ok && Nat.is_lt(0n, e), Nat.max(g, 0n)) : Maybe<&2, Nat>}
      {==}
    case 1n+_ 0n False{}:
      {==}
    case 1n+_ 0n True{}:
      {==}
    case 1n+x 1n+y _:
      left(x, y, ok, g)

def right(l: Nat, b: Nat, ok: Bool, -g: Nat) ->
    {E.choose(ok && Nat.is_lt(l, b), g) ==
      E.choose(Nat.is_lt(l, b) && ok, Nat.max(Nat.sub(l, b), g)) : Maybe<&2, Nat>}:
  match l b ok:
    case 0n 0n False{}:
      {==}
    case 0n 0n True{}:
      {==}
    case 0n 1n+_ False{}:
      {==}
    case 0n 1n+_ True{}:
      {==}
    case 1n+_ 0n False{}:
      {==}
    case 1n+_ 0n True{}:
      {==}
    case 1n+x 1n+y _:
      right(x, y, ok, g)

def pad(l: Nat, b: Nat, -ok: Bool) ->
    {E.choose(Nat.is_lt(l, b) && ok, 0n) ==
      E.choose(Nat.is_lt(l, b) && ok, Nat.sub(l, b)) : Maybe<&2, Nat>}:
  match l b:
    case 0n _:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+x 1n+y:
      pad(x, y, ok)

def sorted(-p: Nat, -q: Nat, -lo: Nat, -k: Nat, -a: Nat, -x: Nat, -y: Nat,
    min: {Nat.min(p, q) == x : Nat}, max: {Nat.max(p, q) == y : Nat}) ->
    {E.choose(I.meets(x, y, lo, k, a), Nat.max(Nat.sub(lo, Nat.add(p, 1n+a)), Nat.sub(p, Nat.add(lo, k)))) ==
      cut(p, q, lo, k, a) : Maybe<&2, Nat>}:
  -gap = Nat.max(Nat.sub(lo, Nat.add(p, 1n+a)), Nat.sub(p, Nat.add(lo, k)))
  %min : {E.choose(I.meets(_, y, lo, k, a), gap) == cut(p, q, lo, k, a) : Maybe<&2, Nat>}
  %max : {E.choose(I.meets(Nat.min(p, q), _, lo, k, a), gap) == cut(p, q, lo, k, a) : Maybe<&2, Nat>}
  {==}

def rising(+p: Nat, +q: Nat, +lo: Nat, +k: Nat, +a: Nat,
    min: {Nat.min(p, q) == p : Nat}, max: {Nat.max(p, q) == q : Nat}) ->
    {E.choose(I.meets(p, q, lo, k, a), Nat.sub(lo, Nat.add(p, 1n+a))) ==
      cut(p, q, lo, k, a) : Maybe<&2, Nat>}:
  +g = Nat.sub(lo, Nat.add(p, 1n+a))
  +e = Nat.add(lo, k)
  %sorted(p, q, lo, k, a, p, q, min, max) : {E.choose(I.meets(p, q, lo, k, a), g) == _ : Maybe<&2, Nat>}
  left(p, e, Nat.is_lt(lo, Nat.add(q, 1n+a)), g)

def falling(+p: Nat, +q: Nat, +lo: Nat, +k: Nat, +a: Nat,
    min: {Nat.min(p, q) == q : Nat}, max: {Nat.max(p, q) == p : Nat}) ->
    {E.choose(Nat.is_lt(q, Nat.add(lo, k)) && Nat.is_lt(lo, Nat.add(p, 1n+a)), Nat.sub(p, Nat.add(lo, k))) ==
      cut(p, q, lo, k, a) : Maybe<&2, Nat>}:
  +g = Nat.sub(p, Nat.add(lo, k))
  +e = Nat.add(lo, k)
  %sorted(p, q, lo, k, a, q, p, min, max) :
    {E.choose(Nat.is_lt(q, e) && Nat.is_lt(lo, Nat.add(p, 1n+a)), g) == _ : Maybe<&2, Nat>}
  right(lo, Nat.add(p, 1n+a), Nat.is_lt(q, e), g)

def still(+p: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {E.choose(I.meets(p, p, lo, k, a), 0n) == cut(p, p, lo, k, a) : Maybe<&2, Nat>}:
  %rising(p, p, lo, k, a, A.min_self(p), A.max_self(p)) :
    {E.choose(I.meets(p, p, lo, k, a), 0n) == _ : Maybe<&2, Nat>}
  pad(lo, Nat.add(p, 1n+a), Nat.is_lt(p, Nat.add(lo, k)))

def from_left(+p: Nat, +d: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {E.choose(Nat.is_lt(lo, Nat.add(Nat.add(p, 1n+a), d)) && Nat.is_lt(p, Nat.add(lo, k)),
      Nat.sub(lo, Nat.add(p, 1n+a))) == cut(p, Nat.add(p, d), lo, k, a) : Maybe<&2, Nat>}:
  -ok = Nat.is_lt(p, Nat.add(lo, k))
  -gap = Nat.sub(lo, Nat.add(p, 1n+a))
  %A.swap(p, d, 1n+a) :
    {E.choose(Nat.is_lt(lo, _) && ok, gap) == cut(p, Nat.add(p, d), lo, k, a) : Maybe<&2, Nat>}
  rising(p, Nat.add(p, d), lo, k, a, A.min_left(p, d), A.max_left(p, d))

def cover(+p: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {(Nat.is_lt(lo, 1n+Nat.add(p, 1n+a)) || Nat.is_lt(p, Nat.add(lo, k))) == True{} : Bool}:
  %A.succ(p, 1n+a) : {(Nat.is_lt(lo, _) || Nat.is_lt(p, Nat.add(lo, k))) == True{} : Bool}
  E.cover(p, lo, k, 1n+a)

# Moving up: entry is lo - (p + above). Moving down: entry is p - end.
# The other deficit vanishes whenever the whole interval meets the solid.
def up(+p: Nat, +d: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {E.tick(I.meets(p, 1n+p, lo, k, a), d, cut(1n+p, 1n+Nat.add(p, d), lo, k, a)) ==
      cut(p, 1n+Nat.add(p, d), lo, k, a) : Maybe<&2, Nat>}:
  +b = Nat.add(p, 1n+a)
  +e = Nat.add(lo, k)
  -near = I.meets(p, 1n+p, lo, k, a)
  -lhs = E.tick(near, d, cut(1n+p, 1n+Nat.add(p, d), lo, k, a))
  %A.succ(p, d) : {lhs == cut(p, _, lo, k, a) : Maybe<&2, Nat>}
  %from_left(p, 1n+d, lo, k, a) : {lhs == _ : Maybe<&2, Nat>}
  %Equal.sym(Nat, Nat.add(b, 1n+d), 1n+Nat.add(b, d), A.succ(b, d)) :
    {lhs == E.choose(Nat.is_lt(lo, _) && Nat.is_lt(p, e), Nat.sub(lo, b)) : Maybe<&2, Nat>}
  %from_left(1n+p, d, lo, k, a) : {E.tick(near, d, _) ==
    E.choose(Nat.is_lt(lo, 1n+Nat.add(b, d)) && Nat.is_lt(p, e), Nat.sub(lo, b)) : Maybe<&2, Nat>}
  E.travel(lo, b, d, Nat.is_lt(p, e), Nat.is_lt(1n+p, e),
    E.shrink_left(p, e), cover(p, lo, k, a), E.cover(1n+p, lo, k, a))

def from_right(+q: Nat, +d: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {E.choose(Nat.is_lt(q, Nat.add(lo, k)) && Nat.is_lt(lo, Nat.add(1n+Nat.add(q, d), 1n+a)),
      Nat.sub(1n+Nat.add(q, d), Nat.add(lo, k))) == cut(1n+Nat.add(q, d), q, lo, k, a) : Maybe<&2, Nat>}:
  +e = Nat.add(lo, k)
  %A.succ(q, d) : {E.choose(Nat.is_lt(q, e) && Nat.is_lt(lo, Nat.add(_, 1n+a)), Nat.sub(_, e)) ==
    cut(_, q, lo, k, a) : Maybe<&2, Nat>}
  falling(Nat.add(q, 1n+d), q, lo, k, a, A.min_right(q, 1n+d), A.max_right(q, 1n+d))

def swap(x: Bool, y: Bool) -> {(x && y) == (y && x) : Bool}:
  match x y:
    case False{} False{}:
      {==}
    case False{} True{}:
      {==}
    case True{} False{}:
      {==}
    case True{} True{}:
      {==}

def down(+q: Nat, +d: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {E.tick(I.meets(Nat.add(q, d), 1n+Nat.add(q, d), lo, k, a), d,
      cut(Nat.add(q, d), q, lo, k, a)) == cut(1n+Nat.add(q, d), q, lo, k, a) : Maybe<&2, Nat>}:
  +p = Nat.add(q, d)
  +e = Nat.add(lo, k)
  +b = Nat.add(p, 1n+a)
  +gate = Nat.is_lt(lo, 1n+b)
  +next = Nat.is_lt(lo, b)
  +near = Nat.is_lt(p, e)
  -rhs = E.choose(Nat.is_lt(q, e) && gate, Nat.sub(1n+p, e))
  %from_right(q, d, lo, k, a) : {E.tick(gate && near, d, cut(p, q, lo, k, a)) == _ : Maybe<&2, Nat>}
  %falling(p, q, lo, k, a, A.min_right(q, d), A.max_right(q, d)) :
    {E.tick(gate && near, d, _) == rhs : Maybe<&2, Nat>}
  %swap(near, gate) : {E.tick(_, d, E.choose(Nat.is_lt(q, e) && next, Nat.sub(p, e))) == rhs : Maybe<&2, Nat>}
  %A.drop(q, e, d) : {E.tick(near && gate, d, E.choose(_ && next, Nat.sub(p, e))) ==
    E.choose(_ && gate, Nat.sub(1n+p, e)) : Maybe<&2, Nat>}
  E.travel(1n+p, e, d, gate, next, E.shrink_right(lo, b),
    E.reverse(gate, near, cover(p, lo, k, a)), E.reverse(next, near, E.cover(p, lo, k, a)))
