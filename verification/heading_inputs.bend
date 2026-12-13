import Base
import ./connections.bend as C
import ./heading_spec.bend as S

def below_zero(n: Nat) -> {Nat.is_lt(n, 0n) == False{} : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      {==}

def strict_bound(x: Nat, n: Nat) -> {Nat.is_lt(x, 1n+n) == Nat.is_le(x, n) : Bool}:
  match x n:
    case 0n 0n:
      {==}
    case 0n 1n+b:
      {==}
    case 1n+a 0n:
      below_zero(a)
    case 1n+a 1n+b:
      strict_bound(a, b)

def all_step(hit: Bool, -tail: Bool) -> {Bool.and(hit, tail) == List.all.if(u => tail, hit) : Bool}:
  match hit:
    case False{}:
      {==}
    case True{}:
      {==}

def validity(xs: List<&2, Nat>) ->
    {C.all_headings(xs) == List.all(~&2, ~Nat, ~S.on_compass, xs) : Bool}:
  match xs:
    case Nil{}:
      {==}
    case Con{+h, +t}:
      -lhs = Bool.and(C.heading_ok(h), C.all_headings(t))
      -rest = List.all(~&2, ~Nat, ~S.on_compass, t)
      %all_step(S.on_compass(h), rest) : {lhs == _ : Bool}
      %validity(t) : {lhs == Bool.and(S.on_compass(h), _) : Bool}
      %strict_bound(h, 31n) : {lhs == Bool.and(_, C.all_headings(t)) : Bool}
      {==}

def any_step(hit: Bool, -tail: Bool) -> {Bool.or(hit, tail) == List.any.if(u => tail, hit) : Bool}:
  match hit:
    case False{}:
      {==}
    case True{}:
      {==}

def offered(xs: List<&2, Nat>, +y: Nat) -> {C.member(xs, y) == S.offered(xs, y) : Bool}:
  match xs:
    case Nil{}:
      {==}
    case Con{+h, +t}:
      +hit = Nat.is_eq(h, y)
      -lhs = Bool.or(hit, C.member(t, y))
      %any_step(hit, S.offered(t, y)) : {lhs == _ : Bool}
      %offered(t, y) : {lhs == Bool.or(hit, _) : Bool}
      {==}

def reject(+h: Nat, +t: C.Int, +limit: Nat, +xs: List<&2, Nat>,
    bad: {C.all_headings(h <> xs) == False{} : Bool}) ->
    {C.request_heading(h, t, limit, xs) == S.heading_spec(h, t, limit, xs) : Maybe<&2, C.HeadingRequest>}:
  -r = Nat.mod(Nat.add(h, S.residue(t)), 32n)
  %validity(h <> xs) : {C.request_heading(h, t, limit, xs) == S.answer(_, r, limit, xs) : Maybe<&2, C.HeadingRequest>}
  %Equal.sym(Bool, C.all_headings(h <> xs), False{}, bad) :
    {C.request_heading.check(h, t, limit, xs, _) == S.answer(_, r, limit, xs) : Maybe<&2, C.HeadingRequest>}
  {==}
