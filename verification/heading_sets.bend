import Base
import ./connections.bend as C
import ./heading_spec.bend as S
import ./heading_inputs.bend as I
import ./heading_turns.bend as T
import ./heading_arc.bend as A

def unpack(-a: Bool, -b: Bool, -R: Type, pair: {a == True{} : Bool} & {b == True{} : Bool},
    body: {a == True{} : Bool} -> {b == True{} : Bool} -> R) -> R:
  (x, y) = pair
  body(x, y)

def both(a: Bool, -b: Bool, yes: {Bool.and(a, b) == True{} : Bool}) ->
    {a == True{} : Bool} & {b == True{} : Bool}:
  match a:
    case False{}:
      Empty.absurd({False{} == True{} : Bool} & {b == True{} : Bool}, T.absurd(yes))
    case True{}:
      ({==}, yes)

def either(a: Bool, -b: Bool, -P: Type, yes: {Bool.or(a, b) == True{} : Bool},
    left: {a == True{} : Bool} -> P, right: {b == True{} : Bool} -> P) -> P:
  match a:
    case False{}:
      right(yes)
    case True{}:
      left({==})

def eq_refl(n: Nat) -> {Nat.is_eq(n, n) == True{} : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      eq_refl(p)

def eq_nat(x: Nat, y: Nat, hit: {Nat.is_eq(x, y) == True{} : Bool}) -> {x == y : Nat}:
  match x y:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, T.absurd(hit))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, T.absurd(hit))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, n => 1n+n, p, q, eq_nat(p, q, hit))

def at_head(h: Nat, y: Nat, ok: {C.heading_ok(h) == True{} : Bool},
    hit: {Nat.is_eq(h, y) == True{} : Bool}) -> {C.heading_ok(y) == True{} : Bool}:
  %eq_nat(h, y, hit) : {C.heading_ok(_) == True{} : Bool}
  ok

def member_valid(xs: List<&2, Nat>, +y: Nat, ok: {C.all_headings(xs) == True{} : Bool},
    hit: {C.member(xs, y) == True{} : Bool}) -> {C.heading_ok(y) == True{} : Bool}:
  match xs:
    case Nil{}:
      Empty.absurd({C.heading_ok(y) == True{} : Bool}, T.absurd(hit))
    case Con{+h, +t}:
      unpack(C.heading_ok(h), C.all_headings(t), {C.heading_ok(y) == True{} : Bool},
        both(C.heading_ok(h), C.all_headings(t), ok), ho => to =>
        either(Nat.is_eq(h, y), C.member(t, y), {C.heading_ok(y) == True{} : Bool}, hit,
          e => at_head(h, y, ho, e), e => member_valid(t, y, to, e)))

def and_false(a: Bool) -> {Bool.and(a, False{}) == False{} : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

def and_true(a: Bool) -> {Bool.and(a, True{}) == a : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

def or_false(a: Bool) -> {Bool.or(a, False{}) == a : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

def distribute(a: Bool, -b: Bool, -c: Bool) ->
    {Bool.or(Bool.and(a, b), Bool.and(a, c)) == Bool.and(a, Bool.or(b, c)) : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

def gate(hit: Bool, +a: Bool, +b: Bool, same: {hit == True{} : Bool} -> {a == b : Bool}) ->
    {Bool.and(a, hit) == Bool.and(b, hit) : Bool}:
  match hit:
    case False{}:
      %Equal.sym(Bool, Bool.and(b, False{}), False{}, and_false(b)) : {Bool.and(a, False{}) == _ : Bool}
      and_false(a)
    case True{}:
      %same({==}) : {Bool.and(a, True{}) == Bool.and(_, True{}) : Bool}
      {==}

def put(k: Bool, -h: Nat, -t: List<&2, Nat>, -y: Nat) ->
    {C.member(C.keep(Nat, k, h, t), y) == Bool.or(Bool.and(k, Nat.is_eq(h, y)), C.member(t, y)) : Bool}:
  match k:
    case False{}:
      {==}
    case True{}:
      {==}

def as_keep(k: Bool, -h: Nat, -t: List<&2, Nat>) ->
    {C.keep(Nat, k, h, t) == List.filter.put(Nat, h, t, k) : List<&2, Nat>}:
  match k:
    case False{}:
      {==}
    case True{}:
      {==}

# One filter step, with the predicate at the head and at the queried heading.
def filter_step(+k: Bool, +h: Nat, -t: List<&2, Nat>, +y: Nat, +p: Bool, -rest: Bool,
    same: {h == y : Nat} -> {k == p : Bool},
    ih: {C.member(t, y) == Bool.and(p, rest) : Bool}) ->
    {C.member(C.keep(Nat, k, h, t), y) == Bool.and(p, Bool.or(Nat.is_eq(h, y), rest)) : Bool}:
  -lhs = C.member(C.keep(Nat, k, h, t), y)
  +hit = Nat.is_eq(h, y)
  %distribute(p, hit, rest) : {lhs == _ : Bool}
  %ih : {lhs == Bool.or(Bool.and(p, hit), _) : Bool}
  %gate(hit, k, p, e => same(eq_nat(h, y, e))) : {lhs == Bool.or(_, C.member(t, y)) : Bool}
  put(k, h, t, y)

def near(xs: List<&2, Nat>, +r: Nat, +m: Nat, +y: Nat) ->
    {C.member(C.near(xs, r, m), y) == Bool.and(A.within(y, r, m), C.member(xs, y)) : Bool}:
  match xs:
    case Nil{}:
      Equal.sym(Bool, Bool.and(A.within(y, r, m), False{}), False{}, and_false(A.within(y, r, m)))
    case Con{+h, +t}:
      filter_step(A.within(h, r, m), h, C.near(t, r, m), y, A.within(y, r, m), C.member(t, y),
        e => Equal.cong(Nat, Bool, x => A.within(x, r, m), h, y, e), near(t, r, m, y))

def option(+h: Nat, xs: List<&2, Nat>, r: Nat, m: Nat) -> Bool:
  Bool.and(A.close(h, r, m), S.offered(xs, h))

def candidates(compass: List<&2, Nat>, +xs: List<&2, Nat>, +r: Nat, +m: Nat, +y: Nat) ->
    {C.member(S.candidates(compass, xs, r, m), y) == Bool.and(option(y, xs, r, m), C.member(compass, y)) : Bool}:
  match compass:
    case Nil{}:
      +p = option(y, xs, r, m)
      Equal.sym(Bool, Bool.and(p, False{}), False{}, and_false(p))
    case Con{+h, +t}:
      +k = option(h, xs, r, m)
      +p = option(y, xs, r, m)
      -tail = S.candidates(t, xs, r, m)
      %as_keep(k, h, tail) : {C.member(_, y) == Bool.and(p, C.member(h <> t, y)) : Bool}
      filter_step(k, h, tail, y, p, C.member(t, y),
        e => Equal.cong(Nat, Bool, x => option(x, xs, r, m), h, y, e), candidates(t, xs, r, m, y))

def lt_step(y: Nat, n: Nat) ->
    {Nat.is_lt(y, 1n+n) == Bool.or(Nat.is_lt(y, n), Nat.is_eq(n, y)) : Bool}:
  match y n:
    case 0n 0n:
      {==}
    case 0n 1n+k:
      {==}
    case 1n+p 0n:
      I.below_zero(p)
    case 1n+p 1n+k:
      lt_step(p, k)

def associate(a: Bool, -b: Bool, -c: Bool) ->
    {Bool.or(a, Bool.or(b, c)) == Bool.or(Bool.or(a, b), c) : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

def range_go(+n: Nat, +acc: List<&2, Nat>, +y: Nat) ->
    {C.member(List.range.go(n, acc), y) == Bool.or(Nat.is_lt(y, n), C.member(acc, y)) : Bool}:
  match n:
    case 0n:
      %Equal.sym(Bool, Nat.is_lt(y, 0n), False{}, I.below_zero(y)) :
        {C.member(acc, y) == Bool.or(_, C.member(acc, y)) : Bool}
      {==}
    case 1n+p:
      -lhs = C.member(List.range.go(p, p <> acc), y)
      %Equal.sym(Bool, Nat.is_lt(y, 1n+p), Bool.or(Nat.is_lt(y, p), Nat.is_eq(p, y)), lt_step(y, p)) :
        {lhs == Bool.or(_, C.member(acc, y)) : Bool}
      %associate(Nat.is_lt(y, p), Nat.is_eq(p, y), C.member(acc, y)) : {lhs == _ : Bool}
      range_go(p, p <> acc, y)

def compass(+y: Nat) -> {C.member(List.range(32n), y) == C.heading_ok(y) : Bool}:
  %or_false(C.heading_ok(y)) : {C.member(List.range(32n), y) == _ : Bool}
  range_go(32n, Nil{}, y)

def mask(hit: Bool, ok: Bool, +a: Bool, +b: Bool,
    valid: {hit == True{} : Bool} -> {ok == True{} : Bool},
    same: {ok == True{} : Bool} -> {a == b : Bool}) ->
    {Bool.and(a, hit) == Bool.and(Bool.and(b, hit), ok) : Bool}:
  match hit ok:
    case False{} _:
      %Equal.sym(Bool, Bool.and(b, False{}), False{}, and_false(b)) :
        {Bool.and(a, False{}) == Bool.and(_, ok) : Bool}
      and_false(a)
    case True{} False{}:
      Empty.absurd({Bool.and(a, True{}) == Bool.and(Bool.and(b, True{}), False{}) : Bool},
        T.absurd(valid({==})))
    case True{} True{}:
      %Equal.sym(Bool, Bool.and(Bool.and(b, True{}), True{}), Bool.and(b, True{}), and_true(Bool.and(b, True{}))) :
        {Bool.and(a, True{}) == _ : Bool}
      %same({==}) : {Bool.and(a, True{}) == Bool.and(_, True{}) : Bool}
      {==}

def arc(+y: Nat, r: Nat, m: Nat, yok: {C.heading_ok(y) == True{} : Bool},
    rok: {S.on_compass(r) == True{} : Bool}) -> {A.within(y, r, m) == A.close(y, r, m) : Bool}:
  A.agree(y, r, m, Equal.trans(Bool, S.on_compass(y), C.heading_ok(y), True{},
    Equal.sym(Bool, C.heading_ok(y), S.on_compass(y), I.strict_bound(y, 31n)), yok), rok)

def equal(+xs: List<&2, Nat>, +r: Nat, +m: Nat, +y: Nat, ok: {C.all_headings(xs) == True{} : Bool},
    rok: {S.on_compass(r) == True{} : Bool}) ->
    {C.member(C.near(xs, r, m), y) == C.member(S.candidates(List.range(32n), xs, r, m), y) : Bool}:
  -lhs = C.member(C.near(xs, r, m), y)
  -rhs = C.member(S.candidates(List.range(32n), xs, r, m), y)
  -p = option(y, xs, r, m)
  -hit = C.member(xs, y)
  %Equal.sym(Bool, rhs, Bool.and(p, C.member(List.range(32n), y)), candidates(List.range(32n), xs, r, m, y)) :
    {lhs == _ : Bool}
  %Equal.sym(Bool, C.member(List.range(32n), y), C.heading_ok(y), compass(y)) : {lhs == Bool.and(p, _) : Bool}
  %I.offered(xs, y) : {lhs == Bool.and(Bool.and(A.close(y, r, m), _), C.heading_ok(y)) : Bool}
  %Equal.sym(Bool, lhs, Bool.and(A.within(y, r, m), hit), near(xs, r, m, y)) :
    {_ == Bool.and(Bool.and(A.close(y, r, m), hit), C.heading_ok(y)) : Bool}
  mask(C.member(xs, y), C.heading_ok(y), A.within(y, r, m), A.close(y, r, m),
    e => member_valid(xs, y, ok, e), e => arc(y, r, m, e, rok))
