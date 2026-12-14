import Base
import ./arithmetic.bend as A

def choose(ok: Bool, d: Nat) -> Maybe<&2, Nat>:
  Bool.pick(Maybe<&2, Nat>, ok, Some{d}, None{})

def tick(hit: Bool, remaining: Nat, tail: Maybe<&2, Nat>) -> Maybe<&2, Nat>:
  match hit remaining tail:
    case True{} _ _:
      Some{0n}
    case False{} 0n _:
      None{}
    case False{} 1n+_ None{}:
      None{}
    case False{} 1n+_ Some{d}:
      Some{1n+d}

def now(ok: Bool, n: Nat) ->
    {tick(ok, n, choose(ok, 0n)) == choose(ok, 0n) : Maybe<&2, Nat>}:
  match ok n:
    case True{} _:
      {==}
    case False{} 0n:
      {==}
    case False{} 1n+_:
      {==}

def clipped(ok: Bool, n: Nat, next: Bool) ->
    {tick(ok, n, choose(next && ok, 0n)) == choose(ok, 0n) : Maybe<&2, Nat>}:
  match ok n next:
    case True{} _ _:
      {==}
    case False{} 0n _:
      {==}
    case False{} 1n+_ False{}:
      {==}
    case False{} 1n+_ True{}:
      {==}

def sub_zero(x: Nat) -> {Nat.sub(x, 0n) == x : Nat}:
  match x:
    case 0n:
      {==}
    case 1n+_:
      {==}

def shift(hit: Bool, -n: Nat, +x: Nat) ->
    {tick(False{}, 1n+n, choose(hit, Nat.sub(x, 0n))) == choose(hit, 1n+x) : Maybe<&2, Nat>}:
  match hit:
    case False{}:
      {==}
    case True{}:
      %sub_zero(x) : {Some{1n+Nat.sub(x, 0n)} == Some{1n+_} : Maybe<&2, Nat>}
      {==}

def miss(+x: Nat, n: Nat, +gate: Bool, +next: Bool,
    clear: {gate == True{} : Bool}, later: {next == True{} : Bool}) ->
    {tick(False{}, n, choose(Nat.is_lt(x, n) && next, Nat.sub(x, 0n))) ==
      choose(Nat.is_lt(x, n) && gate, 1n+x) : Maybe<&2, Nat>}:
  match n:
    case 0n:
      %Equal.sym(Bool, Nat.is_lt(x, 0n), False{}, A.lt_zero(x)) :
        {None{} == choose(_ && gate, 1n+x) : Maybe<&2, Nat>}
      {==}
    case 1n+k:
      -hit = Nat.is_lt(x, n)
      %Equal.trans(Bool, gate, True{}, next, clear, Equal.sym(Bool, next, True{}, later)) :
        {tick(False{}, n, choose(hit && _, Nat.sub(x, 0n))) == choose(hit && gate, 1n+x) : Maybe<&2, Nat>}
      shift(Nat.is_lt(x, n) && gate, k, x)

# a - b is the gap, n the number of units after this one. Before entry,
# the opposite face cannot clip either the current or the next unit.
def travel(+a: Nat, b: Nat, +n: Nat, +gate: Bool, +next: Bool,
    shrink: {(next && gate) == next : Bool},
    cover: {(Nat.is_lt(a, 1n+b) || gate) == True{} : Bool},
    progress: {(Nat.is_lt(a, 1n+b) || next) == True{} : Bool}) ->
    {tick(Nat.is_lt(a, 1n+b) && gate, n,
        choose(Nat.is_lt(a, 1n+Nat.add(b, n)) && next, Nat.sub(a, 1n+b))) ==
      choose(Nat.is_lt(a, 1n+Nat.add(b, n)) && gate, Nat.sub(a, b)) : Maybe<&2, Nat>}:
  match a b:
    case 0n _:
      %shrink : {tick(gate, n, choose(_, 0n)) == choose(gate, 0n) : Maybe<&2, Nat>}
      clipped(gate, n, next)
    case 1n+x 0n:
      %Equal.sym(Bool, Nat.is_lt(x, 0n), False{}, A.lt_zero(x)) :
        {tick(_ && gate, n, choose(Nat.is_lt(x, n) && next, Nat.sub(x, 0n))) ==
          choose(Nat.is_lt(x, n) && gate, 1n+x) : Maybe<&2, Nat>}
      miss(x, n, gate, next,
        (%A.lt_zero(x) : {(_ || gate) == True{} : Bool}; cover),
        (%A.lt_zero(x) : {(_ || next) == True{} : Bool}; progress))
    case 1n+x 1n+y:
      travel(x, y, n, gate, next, shrink, cover, progress)

def or_true(b: Bool) -> {(b || True{}) == True{} : Bool}:
  match b:
    case False{}:
      {==}
    case True{}:
      {==}

def cover(x: Nat, lo: Nat, -k: Nat, a: Nat) ->
    {(Nat.is_lt(lo, Nat.add(x, 1n+a)) || Nat.is_lt(x, Nat.add(lo, k))) == True{} : Bool}:
  match x lo:
    case 0n 0n:
      {==}
    case 0n 1n+l:
      or_true(Nat.is_lt(l, a))
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+l:
      cover(p, l, k, a)

def reverse(b: Bool, c: Bool, e: {(b || c) == True{} : Bool}) -> {(c || b) == True{} : Bool}:
  match b c:
    case False{} False{}:
      e
    case False{} True{}:
      {==}
    case True{} _:
      or_true(c)

def shrink_right(x: Nat, y: Nat) ->
    {(Nat.is_lt(x, y) && Nat.is_lt(x, 1n+y)) == Nat.is_lt(x, y) : Bool}:
  match x y:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      shrink_right(p, q)

def shrink_left(x: Nat, y: Nat) ->
    {(Nat.is_lt(1n+x, y) && Nat.is_lt(x, y)) == Nat.is_lt(1n+x, y) : Bool}:
  match x y:
    case 0n 0n:
      {==}
    case 0n 1n:
      {==}
    case 0n 2n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      shrink_left(p, q)
