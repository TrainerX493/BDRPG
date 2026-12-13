import Base
import ./connections.bend as C
import ./plan_spec.bend as S

def zero(a: Nat) -> {Nat.add(a, 0n) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 0n), p, zero(p))

def succ(a: Nat, -b: Nat) -> {Nat.add(a, 1n+b) == 1n+Nat.add(a, b) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %succ(p, b) : {1n+Nat.add(p, 1n+b) == 1n+_ : Nat}
      {==}

def commute(a: Nat, +b: Nat) -> {Nat.add(a, b) == Nat.add(b, a) : Nat}:
  match a:
    case 0n:
      Equal.sym(Nat, Nat.add(b, 0n), b, zero(b))
    case 1n+p:
      %Equal.sym(Nat, Nat.add(b, 1n+p), 1n+Nat.add(b, p), succ(b, p)) :
        {1n+Nat.add(p, b) == _ : Nat}
      %commute(p, b) : {1n+Nat.add(p, b) == 1n+_ : Nat}
      {==}

def reflexive(a: Nat) -> {Nat.is_eq(a, a) == True{} : Bool}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      reflexive(p)

def symmetric(a: Nat, b: Nat) -> {Nat.is_eq(a, b) == Nat.is_eq(b, a) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      symmetric(p, q)

def impossible(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def absurd(e: {False{} == True{} : Bool}) -> Empty:
  %e : impossible(_)
  Unit{}

def equal(a: Nat, b: Nat, e: {Nat.is_eq(a, b) == True{} : Bool}) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, absurd(e))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, absurd(e))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, x => 1n+x, p, q, equal(p, q, e))

def gap_zero(a: Nat, b: Nat) -> {Nat.is_eq(C.gap(a, b), 0n) == Nat.is_eq(a, b) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      gap_zero(p, q)

def gap_sub(a: Nat, b: Nat) -> {C.gap(a, b) == Nat.max(Nat.sub(a, b), Nat.sub(b, a)) : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      zero(1n+p)
    case 1n+p 1n+q:
      gap_sub(p, q)

def gap_flip(a: Nat, b: Nat) -> {C.gap(a, b) == C.gap(b, a) : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Equal.sym(Nat, Nat.add(1n+q, 0n), 1n+q, zero(1n+q))
    case 1n+p 0n:
      zero(1n+p)
    case 1n+p 1n+q:
      gap_flip(p, q)

def positive(a: Nat, b: Nat) -> {Bool.not(Nat.is_le(a, b)) == Nat.is_gt(Nat.sub(a, b), 0n) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      positive(p, q)

# Cancel common units in a difference p - n before comparing canonical integers.
def cancel(p: Nat, n: Nat) -> C.Int:
  match p n:
    case 0n 0n:
      C.Pos{0n}
    case 0n 1n+j:
      C.Neg{j}
    case 1n+i 0n:
      C.Pos{1n+i}
    case 1n+i 1n+j:
      cancel(i, j)

def norm(z: S.Z) -> C.Int:
  S.Z{p, n} = z
  cancel(p, n)

def normal(x: C.Int) -> {norm(S.signed(x)) == x : C.Int}:
  match x:
    case C.Pos{0n}:
      {==}
    case C.Pos{1n+i}:
      {==}
    case C.Neg{i}:
      {==}

def left(p: Nat, n: Nat, +q: Nat, +m: Nat) ->
    {S.above(S.signed(cancel(p, n)), S.Z{q, m}) == S.above(S.Z{p, n}, S.Z{q, m}) : Nat}:
  match p n:
    case 0n 0n:
      {==}
    case 0n 1n+j:
      {==}
    case 1n+i 0n:
      {==}
    case 1n+i 1n+j:
      %Equal.sym(Nat, Nat.add(q, 1n+j), 1n+Nat.add(q, j), succ(q, j)) :
        {S.above(S.signed(cancel(i, j)), S.Z{q, m}) == Nat.sub(1n+Nat.add(i, m), _) : Nat}
      left(i, j, q, m)

def right(q: Nat, m: Nat, +p: Nat, +n: Nat) ->
    {S.above(S.Z{p, n}, S.signed(cancel(q, m))) == S.above(S.Z{p, n}, S.Z{q, m}) : Nat}:
  match q m:
    case 0n 0n:
      {==}
    case 0n 1n+j:
      {==}
    case 1n+i 0n:
      {==}
    case 1n+i 1n+j:
      %Equal.sym(Nat, Nat.add(p, 1n+j), 1n+Nat.add(p, j), succ(p, j)) :
        {S.above(S.Z{p, n}, S.signed(cancel(i, j))) == Nat.sub(_, 1n+Nat.add(i, n)) : Nat}
      right(i, j, p, n)

def right_z(a: S.Z, b: S.Z) -> {S.above(a, S.signed(norm(b))) == S.above(a, b) : Nat}:
  match a b:
    case S.Z{p, n} S.Z{q, m}:
      right(q, m, p, n)

def above(+a: S.Z, +b: S.Z) ->
    {S.above(S.signed(norm(a)), S.signed(norm(b))) == S.above(a, b) : Nat}:
  match a b:
    case S.Z{p, n} S.Z{q, m}:
      %left(p, n, q, m) : {S.above(S.signed(cancel(p, n)), S.signed(cancel(q, m))) == _ : Nat}
      right_z(S.signed(cancel(p, n)), S.Z{q, m})

def height(a: C.Int, b: C.Int) -> Nat:
  match a b:
    case C.Pos{m} C.Pos{n}:
      Nat.sub(m, n)
    case C.Neg{m} C.Neg{n}:
      Nat.sub(n, m)
    case C.Pos{m} C.Neg{n}:
      1n+Nat.add(m, n)
    case C.Neg{m} C.Pos{n}:
      0n

def height_signed(a: C.Int, b: C.Int) -> {height(a, b) == S.above(S.signed(a), S.signed(b)) : Nat}:
  match a b:
    case C.Pos{m} C.Pos{n}:
      %Equal.sym(Nat, Nat.add(m, 0n), m, zero(m)) : {Nat.sub(m, n) == Nat.sub(_, Nat.add(n, 0n)) : Nat}
      %Equal.sym(Nat, Nat.add(n, 0n), n, zero(n)) : {Nat.sub(m, n) == Nat.sub(m, _) : Nat}
      {==}
    case C.Neg{m} C.Neg{n}:
      {==}
    case C.Pos{m} C.Neg{n}:
      %Equal.sym(Nat, Nat.add(m, 1n+n), 1n+Nat.add(m, n), succ(m, n)) :
        {1n+Nat.add(m, n) == Nat.sub(_, 0n) : Nat}
      {==}
    case C.Neg{m} C.Pos{n}:
      {==}

def distance_int(a: C.Int, b: C.Int) -> {C.dist(a, b) == Nat.max(height(a, b), height(b, a)) : Nat}:
  match a b:
    case C.Pos{m} C.Pos{n}:
      gap_sub(m, n)
    case C.Neg{+m} C.Neg{+n}:
      Equal.trans(Nat, C.gap(m, n), C.gap(n, m), Nat.max(Nat.sub(n, m), Nat.sub(m, n)),
        gap_flip(m, n), gap_sub(n, m))
    case C.Pos{m} C.Neg{n}:
      {==}
    case C.Neg{m} C.Pos{n}:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(m, n), Nat.add(n, m), commute(m, n))

def signed(+a: C.Int, +b: C.Int) ->
    {C.dist(a, b) == S.distance(S.signed(a), S.signed(b)) : Nat}:
  %height_signed(a, b) : {C.dist(a, b) == Nat.max(_, S.above(S.signed(b), S.signed(a))) : Nat}
  %height_signed(b, a) : {C.dist(a, b) == Nat.max(height(a, b), _) : Nat}
  distance_int(a, b)

def distance(+a: S.Z, +b: S.Z) -> {C.dist(norm(a), norm(b)) == S.distance(a, b) : Nat}:
  %above(a, b) : {C.dist(norm(a), norm(b)) == Nat.max(_, S.above(b, a)) : Nat}
  %above(b, a) : {C.dist(norm(a), norm(b)) == Nat.max(S.above(S.signed(norm(a)), S.signed(norm(b))), _) : Nat}
  signed(norm(a), norm(b))

def same(a: S.Z, b: S.Z) -> {C.Int.same(norm(a), norm(b)) == S.same(a, b) : Bool}:
  Equal.cong(Nat, Bool, x => Nat.is_eq(x, 0n), C.dist(norm(a), norm(b)), S.distance(a, b), distance(a, b))

def same_signed(a: C.Int, b: C.Int) -> {C.Int.same(a, b) == S.same(S.signed(a), S.signed(b)) : Bool}:
  Equal.cong(Nat, Bool, x => Nat.is_eq(x, 0n), C.dist(a, b), S.distance(S.signed(a), S.signed(b)), signed(a, b))

def higher_int(a: C.Int, b: C.Int) ->
    {Bool.not(C.Int.is_le(a, b)) == Nat.is_gt(height(a, b), 0n) : Bool}:
  match a b:
    case C.Pos{m} C.Pos{n}:
      positive(m, n)
    case C.Neg{m} C.Neg{n}:
      positive(n, m)
    case C.Pos{m} C.Neg{n}:
      {==}
    case C.Neg{m} C.Pos{n}:
      {==}

def higher(+a: S.Z, +b: S.Z) ->
    {Bool.not(C.Int.is_le(norm(a), norm(b))) == Nat.is_gt(S.above(a, b), 0n) : Bool}:
  -lhs = Bool.not(C.Int.is_le(norm(a), norm(b)))
  %above(a, b) : {lhs == Nat.is_gt(_, 0n) : Bool}
  %height_signed(norm(a), norm(b)) : {lhs == Nat.is_gt(_, 0n) : Bool}
  higher_int(norm(a), norm(b))

def int_equal(a: C.Int, b: C.Int, e: {C.Int.same(a, b) == True{} : Bool}) -> {a == b : C.Int}:
  match a b:
    case C.Pos{+m} C.Pos{+n}:
      Equal.cong(Nat, C.Int, x => C.Pos{x}, m, n, equal(m, n,
        Equal.trans(Bool, Nat.is_eq(m, n), C.Int.same(C.Pos{m}, C.Pos{n}), True{},
          Equal.sym(Bool, Nat.is_eq(C.gap(m, n), 0n), Nat.is_eq(m, n), gap_zero(m, n)), e)))
    case C.Neg{+m} C.Neg{+n}:
      Equal.cong(Nat, C.Int, x => C.Neg{x}, m, n, equal(m, n,
        Equal.trans(Bool, Nat.is_eq(m, n), C.Int.same(C.Neg{m}, C.Neg{n}), True{},
          Equal.sym(Bool, Nat.is_eq(C.gap(m, n), 0n), Nat.is_eq(m, n), gap_zero(m, n)), e)))
    case C.Pos{m} C.Neg{n}:
      Empty.absurd({C.Pos{m} == C.Neg{n} : C.Int}, absurd(e))
    case C.Neg{m} C.Pos{n}:
      Empty.absurd({C.Neg{m} == C.Pos{n} : C.Int}, absurd(e))
