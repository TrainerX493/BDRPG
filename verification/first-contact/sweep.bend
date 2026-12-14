import Base
import ./arithmetic.bend as A
import ./contact.bend as M
import ./contact_spec.bend as S
import ./entry.bend as E
import ./events.bend as B
import ./ranking.bend as R
import ./sample.bend as P
import ./segment.bend as G

def absolute(i: Nat, d: Nat, a: M.Answer) -> M.Answer:
  match a:
    case M.Clear{}:
      M.Clear{}
    case M.Blocked{_, e, r, t}:
      M.Blocked{i, Nat.add(d, e), r, t}

def pending(n: Nat, i: Nat, d: Nat, a: M.Answer) -> M.Answer:
  match n:
    case 0n:
      M.Clear{}
    case 1n+_:
      absolute(i, d, a)

def consume(a: M.Answer, n: Nat, later: M.Answer, -i: Nat, d: Nat) ->
    {absolute(i, d, B.tick(a, n, later)) == R.first(P.stamp(i, d, a), pending(n, i, 1n+d, later)) : M.Answer}:
  match a n later:
    case M.Blocked{_, _, r, t} _ _:
      %A.zero(d) : {M.Blocked{i, Nat.add(d, 0n), r, t} == M.Blocked{i, _, r, t} : M.Answer}
      {==}
    case M.Clear{} 0n _:
      {==}
    case M.Clear{} 1n+_ M.Clear{}:
      {==}
    case M.Clear{} 1n+_ M.Blocked{_, e, r, t}:
      %A.succ(d, e) : {M.Blocked{i, Nat.add(d, 1n+e), r, t} == M.Blocked{i, _, r, t} : M.Answer}
      {==}

def seen(n: Nat, a: M.Answer, -p: M.Point, -q: M.Point, -b: M.Body, -scene: List<&2, M.Solid>, -i: Nat, -d: Nat) ->
    {R.first(a, S.samples(n, M.Clear{}, p, q, b, scene, i, d)) ==
      S.samples(n, a, p, q, b, scene, i, d) : M.Answer}:
  match n a:
    case 0n M.Clear{}:
      {==}
    case 0n M.Blocked{_, _, _, _}:
      {==}
    case 1n+_ M.Clear{}:
      {==}
    case 1n+_ M.Blocked{_, _, _, _}:
      {==}

# Both the current sample and the induction step need the clock equality.
def duplicate(-x: Nat, -y: Nat, e: {x == y : Nat}) -> {x == y : Nat} & {x == y : Nat}:
  %e : {x == _ : Nat} & {x == _ : Nat}
  ({==}, {==})

def unpack(-x: Nat, -y: Nat, -T: Type, eq: {x == y : Nat} & {x == y : Nat},
    use: {x == y : Nat} -> {x == y : Nat} -> T) -> T:
  (left, right) = eq
  use(left, right)

def decrease(+p: M.Point, +s: M.Step, -k: Nat, eq: {k == P.remaining(p, S.goal(p, s)) : Nat}) ->
    {Nat.sub(k, 1n) == P.remaining(S.advance(p, S.goal(p, s)), S.goal(S.advance(p, S.goal(p, s)), s)) : Nat}:
  +q = S.goal(p, s)
  -next = S.advance(p, q)
  %Equal.sym(M.Point, S.goal(next, s), q, G.advance(p, s)) :
    {Nat.sub(k, 1n) == P.remaining(next, _) : Nat}
  %Equal.sym(Nat, S.length(next, q), P.remaining(p, q), G.countdown(p, s)) :
    {Nat.sub(k, 1n) == Nat.sub(_, 1n) : Nat}
  %eq : {Nat.sub(k, 1n) == Nat.sub(_, 1n) : Nat}
  {==}

# Zero samples test nothing. Both a stationary leg and a unit leg use
# one sample, so compare the lengths left after that sample.
def run(+n: Nat, +p: M.Point, +s: M.Step, +b: M.Body, +scene: List<&2, M.Solid>, +i: Nat, +d: Nat,
    clock: {Nat.sub(n, 1n) == P.remaining(p, S.goal(p, s)) : Nat}) ->
    {pending(n, i, d, R.world(scene, b, p, S.goal(p, s), 0n)) ==
      S.samples(n, M.Clear{}, p, S.goal(p, s), b, scene, i, d) : M.Answer}:
  match n:
    case 0n:
      {==}
    case 1n+k:
      +q = S.goal(p, s)
      +next = S.advance(p, q)
      +now = B.inspect(b, scene, p, next, 0n)
      +later = R.world(scene, b, next, q, 0n)
      -lhs = absolute(i, d, R.world(scene, b, p, q, 0n))
      -rhs = S.samples(k, S.sample(b, scene, p, next, i, d), next, q, b, scene, i, 1n+d)
      unpack(k, P.remaining(p, q), {lhs == rhs : M.Answer}, duplicate(k, P.remaining(p, q),
        Equal.trans(Nat, k, Nat.sub(k, 0n), P.remaining(p, q),
          Equal.sym(Nat, Nat.sub(k, 0n), k, E.sub_zero(k)), clock)), base => tail =>
        %P.sweep(scene, b, p, s, 0n) : {absolute(i, d, _) == rhs : M.Answer}
        %base : {absolute(i, d, B.tick(now, _, later)) == rhs : M.Answer}
        -here = absolute(i, d, B.tick(now, k, later))
        %seen(k, S.sample(b, scene, p, next, i, d), next, q, b, scene, i, 1n+d) : {here == _ : M.Answer}
        %P.sample(b, scene, p, next, i, d) :
          {here == R.first(_, S.samples(k, M.Clear{}, next, q, b, scene, i, 1n+d)) : M.Answer}
        %G.advance(p, s) :
          {here == R.first(P.stamp(i, d, now), S.samples(k, M.Clear{}, next, _, b, scene, i, 1n+d)) : M.Answer}
        %run(k, next, s, b, scene, i, 1n+d, decrease(p, s, k, tail)) :
          {here == R.first(P.stamp(i, d, now), _) : M.Answer}
        %Equal.sym(M.Point, S.goal(next, s), q, G.advance(p, s)) :
          {here == R.first(P.stamp(i, d, now), pending(k, i, 1n+d, R.world(scene, b, next, _, 0n))) : M.Answer}
        consume(now, k, later, i, d))

def count(x: Nat) -> {Nat.sub(Nat.max(1n, x), 1n) == Nat.sub(x, 1n) : Nat}:
  match x:
    case 0n:
      {==}
    case 1n+_:
      {==}

def positive(x: Nat, -i: Nat, a: M.Answer) ->
    {R.project(i, a) == pending(Nat.max(1n, x), i, 0n, a) : M.Answer}:
  match x a:
    case 0n M.Clear{}:
      {==}
    case 0n M.Blocked{_, _, _, _}:
      {==}
    case 1n+_ M.Clear{}:
      {==}
    case 1n+_ M.Blocked{_, _, _, _}:
      {==}

def all(+p: M.Point, +s: M.Step, +b: M.Body, +scene: List<&2, M.Solid>, +i: Nat) ->
    {R.project(i, R.world(scene, b, p, S.goal(p, s), 0n)) ==
      S.samples(Nat.max(1n, S.length(p, S.goal(p, s))), M.Clear{}, p, S.goal(p, s), b, scene, i, 0n) : M.Answer}:
  +q = S.goal(p, s)
  +len = S.length(p, q)
  +world = R.world(scene, b, p, q, 0n)
  %run(Nat.max(1n, len), p, s, b, scene, i, 0n, count(len)) : {R.project(i, world) == _ : M.Answer}
  positive(len, i, world)
