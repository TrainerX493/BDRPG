import Base
import ./arithmetic.bend as A
import ./axis.bend as X
import ./clamp.bend as C
import ./contact_spec.bend as S
import ./entry.bend as E
import ./midpoint.bend as I

def self(p: Nat) -> {Nat.cmp(p, p) == EQ{} : Cmp}:
  match p:
    case 0n:
      {==}
    case 1n+x:
      self(x)

def lt(x: Nat, -d: Nat) -> {Nat.cmp(x, 1n+Nat.add(x, d)) == LT{} : Cmp}:
  match x:
    case 0n:
      {==}
    case 1n+p:
      lt(p, d)

def gt(x: Nat, -d: Nat) -> {Nat.cmp(1n+Nat.add(x, d), x) == GT{} : Cmp}:
  match x:
    case 0n:
      {==}
    case 1n+p:
      gt(p, d)

def move(+p: Nat, +c: Cmp) -> Nat:
  Bool.pick(Nat, Cmp.is_gt(c), Nat.sub(p, 1n), Bool.pick(Nat, Cmp.is_lt(c), 1n+p, p))

def fixed(+x: Nat) -> {S.towards(x, x) == x : Nat}:
  %self(x) : {S.towards(x, x) == move(x, _) : Nat}
  {==}

def rise(+x: Nat, -d: Nat) -> {S.towards(x, 1n+Nat.add(x, d)) == 1n+x : Nat}:
  %lt(x, d) : {S.towards(x, 1n+Nat.add(x, d)) == move(x, _) : Nat}
  {==}

def fall(+x: Nat, +d: Nat) -> {S.towards(1n+Nat.add(x, d), x) == Nat.add(x, d) : Nat}:
  +p = Nat.add(x, d)
  %E.sub_zero(p) : {S.towards(1n+p, x) == _ : Nat}
  %gt(x, d) : {S.towards(1n+p, x) == move(1n+p, _) : Nat}
  {==}

def diff(x: Nat, d: Nat) -> {Nat.sub(Nat.add(x, d), x) == d : Nat}:
  match x:
    case 0n:
      E.sub_zero(d)
    case 1n+p:
      diff(p, d)

def stationary(x: Nat) -> {S.distance(x, x) == 0n : Nat}:
  match x:
    case 0n:
      {==}
    case 1n+p:
      stationary(p)

def longer(+x: Nat, +d: Nat) -> {S.distance(x, Nat.add(x, d)) == d : Nat}:
  %diff(x, d) : {S.distance(x, Nat.add(x, d)) == _ : Nat}
  %A.max_left(x, d) : {S.distance(x, Nat.add(x, d)) == Nat.sub(_, x) : Nat}
  %A.min_left(x, d) : {S.distance(x, Nat.add(x, d)) == Nat.sub(Nat.max(x, Nat.add(x, d)), _) : Nat}
  {==}

def shorter(+x: Nat, +d: Nat) -> {S.distance(Nat.add(x, d), x) == d : Nat}:
  %diff(x, d) : {S.distance(Nat.add(x, d), x) == _ : Nat}
  %A.max_right(x, d) : {S.distance(Nat.add(x, d), x) == Nat.sub(_, x) : Nat}
  %A.min_right(x, d) : {S.distance(Nat.add(x, d), x) == Nat.sub(Nat.max(Nat.add(x, d), x), _) : Nat}
  {==}

def left(p: Nat, q: Nat) -> Nat:
  Nat.sub(S.distance(p, q), 1n)

def up_len(+x: Nat, +d: Nat) -> {left(x, 1n+Nat.add(x, d)) == d : Nat}:
  %A.succ(x, d) : {left(x, _) == d : Nat}
  %Equal.sym(Nat, S.distance(x, Nat.add(x, 1n+d)), 1n+d, longer(x, 1n+d)) :
    {Nat.sub(_, 1n) == d : Nat}
  E.sub_zero(d)

def down_len(+x: Nat, +d: Nat) -> {left(1n+Nat.add(x, d), x) == d : Nat}:
  %A.succ(x, d) : {left(_, x) == d : Nat}
  %Equal.sym(Nat, S.distance(Nat.add(x, 1n+d), x), 1n+d, shorter(x, 1n+d)) :
    {Nat.sub(_, 1n) == d : Nat}
  E.sub_zero(d)

def reduce_zero(+x: Nat) -> {S.distance(S.towards(x, x), x) == left(x, x) : Nat}:
  %Equal.sym(Nat, S.towards(x, x), x, fixed(x)) : {S.distance(_, x) == left(x, x) : Nat}
  %Equal.sym(Nat, S.distance(x, x), 0n, stationary(x)) : {_ == Nat.sub(_, 1n) : Nat}
  {==}

def reduce_up(+x: Nat, +d: Nat) ->
    {S.distance(S.towards(x, 1n+Nat.add(x, d)), 1n+Nat.add(x, d)) == left(x, 1n+Nat.add(x, d)) : Nat}:
  -q = {1n+Nat.add(x, d) : Nat}
  %Equal.sym(Nat, S.towards(x, q), 1n+x, rise(x, d)) : {S.distance(_, q) == left(x, q) : Nat}
  Equal.trans(Nat, S.distance(1n+x, q), d, left(x, q), longer(1n+x, d),
    Equal.sym(Nat, left(x, q), d, up_len(x, d)))

def reduce_down(+x: Nat, +d: Nat) ->
    {S.distance(S.towards(1n+Nat.add(x, d), x), x) == left(1n+Nat.add(x, d), x) : Nat}:
  -p = {1n+Nat.add(x, d) : Nat}
  %Equal.sym(Nat, S.towards(p, x), Nat.add(x, d), fall(x, d)) : {S.distance(_, x) == left(p, x) : Nat}
  Equal.trans(Nat, S.distance(Nat.add(x, d), x), d, left(p, x), shorter(x, d),
    Equal.sym(Nat, left(p, x), d, down_len(x, d)))

def reduce(p: Nat, q: Nat) -> {S.distance(S.towards(p, q), q) == left(p, q) : Nat}:
  A.order(p, q, x => y => {S.distance(S.towards(x, y), y) == left(x, y) : Nat},
    x => reduce_zero(x), x => d => reduce_up(x, d), x => d => reduce_down(x, d))

def tick(p: Nat, +next: Nat, q: Nat, d: Nat, +lo: Nat, +k: Nat, +a: Nat) -> Maybe<&2, Nat>:
  E.tick(C.window(Nat.add(p, next), lo, k, a), d, X.cut(next, q, lo, k, a))

def stasis(+p: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {tick(p, S.towards(p, p), p, left(p, p), lo, k, a) == X.cut(p, p, lo, k, a) : Maybe<&2, Nat>}:
  %Equal.sym(Nat, S.towards(p, p), p, fixed(p)) :
    {tick(p, _, p, left(p, p), lo, k, a) == X.cut(p, p, lo, k, a) : Maybe<&2, Nat>}
  %I.still(p, lo, k, a) :
    {E.tick(_, left(p, p), X.cut(p, p, lo, k, a)) == X.cut(p, p, lo, k, a) : Maybe<&2, Nat>}
  %X.still(p, lo, k, a) : {E.tick(I.meets(p, p, lo, k, a), left(p, p), _) == _ : Maybe<&2, Nat>}
  E.now(I.meets(p, p, lo, k, a), left(p, p))

def ascending(+p: Nat, +d: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {tick(p, S.towards(p, 1n+Nat.add(p, d)), 1n+Nat.add(p, d), left(p, 1n+Nat.add(p, d)), lo, k, a) ==
      X.cut(p, 1n+Nat.add(p, d), lo, k, a) : Maybe<&2, Nat>}:
  -q = {1n+Nat.add(p, d) : Nat}
  -rhs = X.cut(p, q, lo, k, a)
  -tail = X.cut(1n+p, q, lo, k, a)
  %Equal.sym(Nat, S.towards(p, q), 1n+p, rise(p, d)) : {tick(p, _, q, left(p, q), lo, k, a) == rhs : Maybe<&2, Nat>}
  %Equal.sym(Nat, left(p, q), d, up_len(p, d)) : {tick(p, 1n+p, q, _, lo, k, a) == rhs : Maybe<&2, Nat>}
  %A.commute(1n+p, p) : {E.tick(C.window(_, lo, k, a), d, tail) == rhs : Maybe<&2, Nat>}
  %Equal.sym(Nat, Nat.add(p, p), Nat.double(p), A.twice(p)) :
    {E.tick(C.window(1n+_, lo, k, a), d, tail) == rhs : Maybe<&2, Nat>}
  %I.unit(p, lo, k, a) : {E.tick(_, d, tail) == rhs : Maybe<&2, Nat>}
  X.up(p, d, lo, k, a)

def descending(+q: Nat, +d: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {tick(1n+Nat.add(q, d), S.towards(1n+Nat.add(q, d), q), q, left(1n+Nat.add(q, d), q), lo, k, a) ==
      X.cut(1n+Nat.add(q, d), q, lo, k, a) : Maybe<&2, Nat>}:
  +x = Nat.add(q, d)
  -p = {1n+x : Nat}
  -rhs = X.cut(p, q, lo, k, a)
  -tail = X.cut(x, q, lo, k, a)
  %Equal.sym(Nat, S.towards(p, q), x, fall(q, d)) : {tick(p, _, q, left(p, q), lo, k, a) == rhs : Maybe<&2, Nat>}
  %Equal.sym(Nat, left(p, q), d, down_len(q, d)) : {tick(p, x, q, _, lo, k, a) == rhs : Maybe<&2, Nat>}
  %Equal.sym(Nat, Nat.add(x, x), Nat.double(x), A.twice(x)) :
    {E.tick(C.window(1n+_, lo, k, a), d, tail) == rhs : Maybe<&2, Nat>}
  %I.unit(x, lo, k, a) : {E.tick(_, d, tail) == rhs : Maybe<&2, Nat>}
  X.down(q, d, lo, k, a)

def axis(p: Nat, q: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {tick(p, S.towards(p, q), q, left(p, q), lo, k, a) == X.cut(p, q, lo, k, a) : Maybe<&2, Nat>}:
  A.order(p, q, x => y =>
    {tick(x, S.towards(x, y), y, left(x, y), lo, k, a) == X.cut(x, y, lo, k, a) : Maybe<&2, Nat>},
    x => stasis(x, lo, k, a), x => d => ascending(x, d, lo, k, a), x => d => descending(x, d, lo, k, a))
