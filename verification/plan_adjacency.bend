import Base
import ./connections.bend as C
import ./plan_spec.bend as S
import ./plan_arithmetic.bend as A

def or_false(a: Bool) -> {Bool.or(a, False{}) == a : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

def flip(a: Bool, b: Bool) -> {Bool.or(a, b) == Bool.or(b, a) : Bool}:
  match a b:
    case False{} False{}:
      {==}
    case False{} True{}:
      {==}
    case True{} False{}:
      {==}
    case True{} True{}:
      {==}

def unit(+a: Nat, +b: Nat) ->
    {Bool.or(Nat.is_eq(1n+a, b), Nat.is_eq(1n+b, a)) == Nat.is_eq(C.gap(a, b), 1n) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      %A.symmetric(0n, q) : {Bool.or(Nat.is_eq(0n, q), False{}) == _ : Bool}
      or_false(Nat.is_eq(0n, q))
    case 1n+p 0n:
      %Equal.sym(Nat, Nat.add(p, 0n), p, A.zero(p)) : {Nat.is_eq(0n, p) == Nat.is_eq(_, 0n) : Bool}
      A.symmetric(0n, p)
    case 1n+p 1n+q:
      unit(p, q)

def prev_plus(+n: Nat, +m: Nat) ->
    {C.Int.same(C.Int.pred(C.Pos{n}), C.Pos{m}) == Nat.is_eq(1n+m, n) : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      %A.symmetric(p, m) : {Nat.is_eq(C.gap(p, m), 0n) == _ : Bool}
      A.gap_zero(p, m)

def next_minus(+n: Nat, +m: Nat) ->
    {C.Int.same(C.Int.succ(C.Neg{n}), C.Neg{m}) == Nat.is_eq(1n+m, n) : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      %A.symmetric(p, m) : {Nat.is_eq(C.gap(p, m), 0n) == _ : Bool}
      A.gap_zero(p, m)

def step(+a: C.Int, +b: C.Int) -> Bool:
  Bool.or(C.Int.same(C.Int.succ(a), b), C.Int.same(C.Int.pred(a), b))

def one(a: C.Int, b: C.Int) -> {step(a, b) == Nat.is_eq(C.dist(a, b), 1n) : Bool}:
  match a b:
    case C.Pos{+n} C.Pos{+m}:
      -lhs = step(C.Pos{n}, C.Pos{m})
      %unit(n, m) : {lhs == _ : Bool}
      %prev_plus(n, m) : {lhs == Bool.or(Nat.is_eq(1n+n, m), _) : Bool}
      %A.gap_zero(1n+n, m) : {lhs == Bool.or(_, C.Int.same(C.Int.pred(C.Pos{n}), C.Pos{m})) : Bool}
      {==}
    case C.Neg{+n} C.Neg{+m}:
      -lhs = step(C.Neg{n}, C.Neg{m})
      %unit(n, m) : {lhs == _ : Bool}
      %flip(Nat.is_eq(1n+m, n), Nat.is_eq(1n+n, m)) : {lhs == _ : Bool}
      %next_minus(n, m) : {lhs == Bool.or(_, Nat.is_eq(1n+n, m)) : Bool}
      %A.gap_zero(1n+n, m) : {lhs == Bool.or(C.Int.same(C.Int.succ(C.Neg{n}), C.Neg{m}), _) : Bool}
      {==}
    case C.Pos{0n} C.Neg{0n}:
      {==}
    case C.Pos{0n} C.Neg{1n+q}:
      {==}
    case C.Pos{1n+p} C.Neg{_}:
      {==}
    case C.Neg{0n} C.Pos{0n}:
      {==}
    case C.Neg{0n} C.Pos{1n+q}:
      {==}
    case C.Neg{1n+p} C.Pos{_}:
      {==}

def manhattan(x: Nat, z: Nat) ->
    {Bool.or(Bool.and(Nat.is_eq(x, 0n), Nat.is_eq(z, 1n)), Bool.and(Nat.is_eq(z, 0n), Nat.is_eq(x, 1n))) ==
      Nat.is_eq(Nat.add(x, z), 1n) : Bool}:
  match x z:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      or_false(Nat.is_eq(q, 0n))
    case 1n+p 0n:
      %Equal.sym(Nat, Nat.add(p, 0n), p, A.zero(p)) : {Nat.is_eq(p, 0n) == Nat.is_eq(_, 0n) : Bool}
      {==}
    case 1n+p 1n+q:
      %Equal.sym(Nat, Nat.add(p, 1n+q), 1n+Nat.add(p, q), A.succ(p, q)) :
        {False{} == Nat.is_eq(_, 0n) : Bool}
      {==}

def found(side: Maybe<&2, C.Side>) -> Bool:
  Maybe.is_some(&2, C.Side, side)

def selected(sx: Bool, sz: Bool, e: Bool, w: Bool, s: Bool, n: Bool) ->
    {found(C.side_to.pick(sx, sz, e, w, s, n)) ==
      Bool.or(Bool.and(sx, Bool.or(s, n)), Bool.and(sz, Bool.or(e, w))) : Bool}:
  match sx sz e w s n:
    case True{} _ True{} True{} True{} True{}:
      {==}
    case True{} _ True{} True{} True{} False{}:
      {==}
    case True{} _ True{} False{} True{} True{}:
      {==}
    case True{} _ True{} False{} True{} False{}:
      {==}
    case True{} _ False{} True{} True{} True{}:
      {==}
    case True{} _ False{} True{} True{} False{}:
      {==}
    case True{} _ False{} False{} True{} True{}:
      {==}
    case True{} _ False{} False{} True{} False{}:
      {==}
    case True{} _ True{} True{} False{} True{}:
      {==}
    case True{} _ True{} False{} False{} True{}:
      {==}
    case True{} _ False{} True{} False{} True{}:
      {==}
    case True{} _ False{} False{} False{} True{}:
      {==}
    case True{} False{} True{} True{} False{} False{}:
      {==}
    case True{} False{} True{} False{} False{} False{}:
      {==}
    case True{} False{} False{} True{} False{} False{}:
      {==}
    case True{} False{} False{} False{} False{} False{}:
      {==}
    case True{} True{} True{} True{} False{} False{}:
      {==}
    case True{} True{} True{} False{} False{} False{}:
      {==}
    case True{} True{} False{} True{} False{} False{}:
      {==}
    case True{} True{} False{} False{} False{} False{}:
      {==}
    case False{} False{} _ _ _ _:
      {==}
    case False{} True{} True{} True{} _ _:
      {==}
    case False{} True{} True{} False{} _ _:
      {==}
    case False{} True{} False{} True{} _ _:
      {==}
    case False{} True{} False{} False{} _ _:
      {==}

def side(+x: C.Int, +z: C.Int, +u: C.Int, +v: C.Int) -> Maybe<&2, C.Side>:
  C.side_to.pick(C.Int.same(x, u), C.Int.same(z, v), C.Int.same(C.Int.succ(x), u),
    C.Int.same(C.Int.pred(x), u), C.Int.same(C.Int.succ(z), v), C.Int.same(C.Int.pred(z), v))

def cardinal(+x: C.Int, +z: C.Int, +u: C.Int, +v: C.Int) ->
    {found(side(x, z, u, v)) == Nat.is_eq(Nat.add(S.distance(S.signed(x), S.signed(u)),
      S.distance(S.signed(z), S.signed(v))), 1n) : Bool}:
  -lhs = found(side(x, z, u, v))
  %A.signed(x, u) : {lhs == Nat.is_eq(Nat.add(_, S.distance(S.signed(z), S.signed(v))), 1n) : Bool}
  %A.signed(z, v) : {lhs == Nat.is_eq(Nat.add(C.dist(x, u), _), 1n) : Bool}
  %manhattan(C.dist(x, u), C.dist(z, v)) : {lhs == _ : Bool}
  %one(z, v) : {lhs == Bool.or(Bool.and(C.Int.same(x, u), _),
    Bool.and(C.Int.same(z, v), Nat.is_eq(C.dist(x, u), 1n))) : Bool}
  %one(x, u) : {lhs == Bool.or(Bool.and(C.Int.same(x, u), step(z, v)), Bool.and(C.Int.same(z, v), _)) : Bool}
  selected(C.Int.same(x, u), C.Int.same(z, v), C.Int.same(C.Int.succ(x), u), C.Int.same(C.Int.pred(x), u),
    C.Int.same(C.Int.succ(z), v), C.Int.same(C.Int.pred(z), v))
