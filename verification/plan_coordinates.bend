import Base
import ./connections.bend as C
import ./plan_spec.bend as S
import ./plan_arithmetic.bend as A

# Translate doubled X and Z by one. Even codes now lie on edges, odd codes at centers.
def raised(z: S.Z) -> C.Int:
  S.Z{p, n} = z
  A.cancel(1n+p, n)

def pulse(b: Bool, n: Nat) -> Nat:
  match b:
    case False{}:
      Nat.double(n)
    case True{}:
      1n+Nat.double(n)

def code(x: C.Int, odd: Bool) -> C.Int:
  match x:
    case C.Pos{n}:
      C.Pos{pulse(odd, n)}
    case C.Neg{n}:
      C.Neg{pulse(Bool.not(odd), n)}

def pulse_succ(b: Bool, -n: Nat) -> {pulse(b, 1n+n) == 2n+pulse(b, n) : Nat}:
  match b:
    case False{}:
      {==}
    case True{}:
      {==}

def low(b: Bool, -c: Bool, -n: Nat) -> {Nat.is_eq(pulse(b, 0n), 2n+pulse(c, n)) == False{} : Bool}:
  match b:
    case False{}:
      {==}
    case True{}:
      {==}

def bits(b: Bool, c: Bool) -> {Nat.is_eq(pulse(b, 0n), pulse(c, 0n)) == C.Bool.same(b, c) : Bool}:
  match b c:
    case False{} False{}:
      {==}
    case False{} True{}:
      {==}
    case True{} False{}:
      {==}
    case True{} True{}:
      {==}

def pulse_eq(+n: Nat, +m: Nat, +b: Bool, +c: Bool) ->
    {Nat.is_eq(pulse(b, n), pulse(c, m)) == Bool.and(Nat.is_eq(n, m), C.Bool.same(b, c)) : Bool}:
  match n m:
    case 0n 0n:
      bits(b, c)
    case 0n 1n+q:
      %Equal.sym(Nat, pulse(c, 1n+q), 2n+pulse(c, q), pulse_succ(c, q)) :
        {Nat.is_eq(pulse(b, 0n), _) == False{} : Bool}
      low(b, c, q)
    case 1n+p 0n:
      %Equal.sym(Nat, pulse(b, 1n+p), 2n+pulse(b, p), pulse_succ(b, p)) :
        {Nat.is_eq(_, pulse(c, 0n)) == False{} : Bool}
      Equal.trans(Bool, Nat.is_eq(2n+pulse(b, p), pulse(c, 0n)),
        Nat.is_eq(pulse(c, 0n), 2n+pulse(b, p)), False{}, A.symmetric(2n+pulse(b, p), pulse(c, 0n)), low(c, b, p))
    case 1n+p 1n+q:
      -rhs = Bool.and(Nat.is_eq(p, q), C.Bool.same(b, c))
      %Equal.sym(Nat, pulse(b, 1n+p), 2n+pulse(b, p), pulse_succ(b, p)) :
        {Nat.is_eq(_, pulse(c, 1n+q)) == rhs : Bool}
      %Equal.sym(Nat, pulse(c, 1n+q), 2n+pulse(c, q), pulse_succ(c, q)) :
        {Nat.is_eq(2n+pulse(b, p), _) == rhs : Bool}
      pulse_eq(p, q, b, c)

def flipped(b: Bool, c: Bool) -> {C.Bool.same(Bool.not(b), Bool.not(c)) == C.Bool.same(b, c) : Bool}:
  match b c:
    case False{} False{}:
      {==}
    case False{} True{}:
      {==}
    case True{} False{}:
      {==}
    case True{} True{}:
      {==}

def same_magnitude(+n: Nat, +m: Nat, +b: Bool, +c: Bool) ->
    {Nat.is_eq(C.gap(pulse(b, n), pulse(c, m)), 0n) ==
      Bool.and(Nat.is_eq(C.gap(n, m), 0n), C.Bool.same(b, c)) : Bool}:
  -lhs = Nat.is_eq(C.gap(pulse(b, n), pulse(c, m)), 0n)
  %Equal.sym(Bool, Nat.is_eq(C.gap(n, m), 0n), Nat.is_eq(n, m), A.gap_zero(n, m)) :
    {lhs == Bool.and(_, C.Bool.same(b, c)) : Bool}
  %pulse_eq(n, m, b, c) : {lhs == _ : Bool}
  A.gap_zero(pulse(b, n), pulse(c, m))

def code_eq(x: C.Int, y: C.Int, +b: Bool, +c: Bool) ->
    {C.Int.same(code(x, b), code(y, c)) == Bool.and(C.Int.same(x, y), C.Bool.same(b, c)) : Bool}:
  match x y:
    case C.Pos{n} C.Pos{m}:
      same_magnitude(n, m, b, c)
    case C.Neg{n} C.Neg{m}:
      %flipped(b, c) : {C.Int.same(code(C.Neg{n}, b), code(C.Neg{m}, c)) ==
        Bool.and(C.Int.same(C.Neg{n}, C.Neg{m}), _) : Bool}
      same_magnitude(n, m, Bool.not(b), Bool.not(c))
    case C.Pos{n} C.Neg{m}:
      {==}
    case C.Neg{n} C.Pos{m}:
      {==}

def twice(+n: Nat) -> {Nat.add(n, n) == Nat.double(n) : Nat}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      %twice(p) : {1n+Nat.add(p, 1n+p) == 2n+_ : Nat}
      %A.succ(p, p) : {1n+Nat.add(p, 1n+p) == 1n+_ : Nat}
      {==}

def square(x: C.Int) -> S.Z:
  match x:
    case C.Pos{n}:
      S.Z{Nat.double(n), 0n}
    case C.Neg{n}:
      S.Z{0n, 2n+Nat.double(n)}

def doubled(x: C.Int) -> {S.plus(S.signed(x), S.signed(x)) == square(x) : S.Z}:
  match x:
    case C.Pos{n}:
      %twice(n) : {S.Z{Nat.add(n, n), 0n} == S.Z{_, 0n} : S.Z}
      {==}
    case C.Neg{n}:
      %twice(1n+n) : {S.Z{0n, Nat.add(1n+n, 1n+n)} == S.Z{0n, _} : S.Z}
      {==}

def lower(a: S.Z) -> S.Z:
  S.Z{p, n} = a
  S.Z{p, 1n+n}

def upper(a: S.Z) -> S.Z:
  S.Z{p, n} = a
  S.Z{1n+p, n}

def inc(+n: Nat) -> {Nat.add(n, 1n) == 1n+n : Nat}:
  %A.zero(n) : {Nat.add(n, 1n) == 1n+_ : Nat}
  A.succ(n, 0n)

def minus_one(a: S.Z) -> {S.plus(a, S.Z{0n, 1n}) == lower(a) : S.Z}:
  match a:
    case S.Z{p, n}:
      %A.zero(p) : {S.Z{Nat.add(p, 0n), Nat.add(n, 1n)} == S.Z{_, 1n+n} : S.Z}
      %inc(n) : {S.Z{Nat.add(p, 0n), Nat.add(n, 1n)} == S.Z{Nat.add(p, 0n), _} : S.Z}
      {==}

def plus_one(a: S.Z) -> {S.plus(a, S.Z{1n, 0n}) == upper(a) : S.Z}:
  match a:
    case S.Z{p, n}:
      %inc(p) : {S.Z{Nat.add(p, 1n), Nat.add(n, 0n)} == S.Z{_, n} : S.Z}
      %A.zero(n) : {S.Z{Nat.add(p, 1n), Nat.add(n, 0n)} == S.Z{Nat.add(p, 1n), _} : S.Z}
      {==}

def center(x: C.Int) -> {raised(square(x)) == code(x, True{}) : C.Int}:
  match x:
    case C.Pos{n}:
      {==}
    case C.Neg{n}:
      {==}

def lower_edge(x: C.Int) -> {raised(lower(square(x))) == code(x, False{}) : C.Int}:
  match x:
    case C.Pos{n}:
      A.normal(C.Pos{Nat.double(n)})
    case C.Neg{n}:
      {==}

def upper_edge(x: C.Int) -> {raised(upper(square(x))) == code(C.Int.succ(x), False{}) : C.Int}:
  match x:
    case C.Pos{n}:
      {==}
    case C.Neg{0n}:
      {==}
    case C.Neg{1n+n}:
      {==}

def mix(x: C.Int, y: C.Int) -> C.Int:
  raised(S.plus(S.signed(x), S.signed(y)))

def center_mix(+x: C.Int) -> {mix(x, x) == code(x, True{}) : C.Int}:
  %center(x) : {mix(x, x) == _ : C.Int}
  %doubled(x) : {mix(x, x) == raised(_) : C.Int}
  {==}

def forward(x: C.Int) -> {mix(x, C.Int.succ(x)) == code(C.Int.succ(x), False{}) : C.Int}:
  match x:
    case C.Pos{+n}:
      -lhs = mix(C.Pos{n}, C.Pos{1n+n})
      %twice(n) : {lhs == C.Pos{2n+_} : C.Int}
      %A.succ(n, n) : {lhs == A.cancel(1n+_, 0n) : C.Int}
      {==}
    case C.Neg{0n}:
      {==}
    case C.Neg{1n+n}:
      -lhs = mix(C.Neg{1n+n}, C.Neg{n})
      %twice(1n+n) : {lhs == A.cancel(1n, 1n+_) : C.Int}
      {==}

def reverse_z(a: S.Z, b: S.Z) -> {S.plus(a, b) == S.plus(b, a) : S.Z}:
  match a b:
    case S.Z{p, n} S.Z{q, m}:
      -lhs = S.plus(S.Z{p, n}, S.Z{q, m})
      %A.commute(p, q) : {lhs == S.Z{_, Nat.add(m, n)} : S.Z}
      %A.commute(n, m) : {lhs == S.Z{Nat.add(p, q), _} : S.Z}
      {==}

def reverse(x: C.Int, y: C.Int) -> {mix(x, y) == mix(y, x) : C.Int}:
  Equal.cong(S.Z, C.Int, raised, S.plus(S.signed(x), S.signed(y)),
    S.plus(S.signed(y), S.signed(x)), reverse_z(S.signed(x), S.signed(y)))

def succ_pred(x: C.Int) -> {C.Int.succ(C.Int.pred(x)) == x : C.Int}:
  match x:
    case C.Pos{0n}:
      {==}
    case C.Pos{1n+n}:
      {==}
    case C.Neg{n}:
      {==}

def backward(+x: C.Int) -> {mix(x, C.Int.pred(x)) == code(x, False{}) : C.Int}:
  -p = C.Int.pred(x)
  %succ_pred(x) : {mix(x, p) == code(_, False{}) : C.Int}
  %forward(C.Int.pred(x)) : {mix(x, p) == _ : C.Int}
  %Equal.sym(C.Int, C.Int.succ(p), x, succ_pred(x)) : {mix(x, p) == mix(p, _) : C.Int}
  reverse(x, C.Int.pred(x))
