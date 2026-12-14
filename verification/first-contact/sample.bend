import Base
import ./contact.bend as M
import ./contact_spec.bend as S
import ./events.bend as B
import ./ranking.bend as R
import ./segment.bend as G

def stamp(i: Nat, d: Nat, hit: M.Answer) -> M.Answer:
  match hit:
    case M.Clear{}:
      M.Clear{}
    case M.Blocked{_, _, r, t}:
      M.Blocked{i, d, r, t}

def found(ok: Bool, -r: Nat, -t: Nat, -rest: M.Answer) ->
    {R.first(B.at(ok, r, t), rest) == Bool.pick(M.Answer, ok, M.Blocked{0n, 0n, r, t}, rest) : M.Answer}:
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

def ranked(ok: Bool, -i: Nat, -d: Nat, -r: Nat, -t: Nat, -later: M.Answer) ->
    {stamp(i, d, Bool.pick(M.Answer, ok, M.Blocked{0n, 0n, r, t}, later)) ==
      Bool.pick(M.Answer, ok, M.Blocked{i, d, r, t}, stamp(i, d, later)) : M.Answer}:
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

def occupant(scene: List<&2, M.Solid>, +c: M.Point, +w: Nat, +h: Nat, -i: Nat, -d: Nat, +r: Nat) ->
    {stamp(i, d, S.occupant(scene, c, w, h, 0n, 0n, r)) == S.occupant(scene, c, w, h, i, d, r) : M.Answer}:
  match scene c:
    case Nil{} _:
      {==}
    case Con{M.Solid{t, M.Point{a, b, f}, dx, dy, dz}, rest} M.Point{x, y, z}:
      +hit = S.within(x, w, a, 1n+dx) && S.within(y, h, b, dy) && S.within(z, w, f, 1n+dz)
      -later = S.occupant(rest, c, w, h, 0n, 0n, 1n+r)
      %occupant(rest, c, w, h, i, d, 1n+r) : {stamp(i, d, S.occupant(scene, c, w, h, 0n, 0n, r)) ==
        Bool.pick(M.Answer, hit, M.Blocked{i, d, r, t}, _) : M.Answer}
      ranked(hit, i, d, r, t, later)

def sample(b: M.Body, scene: List<&2, M.Solid>, p: M.Point, q: M.Point, -i: Nat, -d: Nat) ->
    {stamp(i, d, B.inspect(b, scene, p, q, 0n)) == S.sample(b, scene, p, q, i, d) : M.Answer}:
  match b p q:
    case M.Body{w, +h} M.Point{x, y, z} M.Point{u, v, t}:
      occupant(scene, M.Point{Nat.add(x, u), Nat.add(1n+h, Nat.add(y, v)), Nat.add(z, t)},
        Nat.double(1n+w), 1n+h, i, d, 0n)

def cons(b: M.Body, s: M.Solid, -rest: List<&2, M.Solid>, p: M.Point, q: M.Point, -r: Nat) ->
    {R.first(B.inspect(b, [s], p, q, r), B.inspect(b, rest, p, q, 1n+r)) ==
      B.inspect(b, s <> rest, p, q, r) : M.Answer}:
  match b s p q:
    case M.Body{+w, +h} M.Solid{t, M.Point{a, b, c}, dx, dy, dz} M.Point{x, y, z} M.Point{u, v, j}:
      hit = S.within(Nat.add(x, u), Nat.double(1n+w), a, 1n+dx) &&
        S.within(Nat.add(1n+h, Nat.add(y, v)), 1n+h, b, dy) &&
        S.within(Nat.add(z, j), Nat.double(1n+w), c, 1n+dz)
      found(hit, r, t, B.inspect(M.Body{w, h}, rest, p, q, 1n+r))

def empty(b: M.Body, p: M.Point, q: M.Point, -r: Nat) ->
    {M.Clear{} == B.inspect(b, Nil{}, p, q, r) : M.Answer}:
  match b p q:
    case M.Body{_, _} M.Point{_, _, _} M.Point{_, _, _}:
      {==}

def skip(n: Nat) -> {B.tick(M.Clear{}, n, M.Clear{}) == M.Clear{} : M.Answer}:
  match n:
    case 0n:
      {==}
    case 1n+_:
      {==}

def now(b: M.Body, scene: List<&2, M.Solid>, +p: M.Point, q: M.Point, r: Nat) -> M.Answer:
  B.inspect(b, scene, p, S.advance(p, q), r)

def remaining(p: M.Point, q: M.Point) -> Nat:
  Nat.sub(S.length(p, q), 1n)

# Exchange one sample with the whole ranked scene, including duplicate tags.
def sweep(scene: List<&2, M.Solid>, +b: M.Body, +p: M.Point, +step: M.Step, +r: Nat) ->
    {B.tick(now(b, scene, p, S.goal(p, step), r), remaining(p, S.goal(p, step)),
      R.world(scene, b, S.advance(p, S.goal(p, step)), S.goal(p, step), r)) ==
      R.world(scene, b, p, S.goal(p, step), r) : M.Answer}:
  match scene:
    case Nil{}:
      +q = S.goal(p, step)
      %empty(b, p, S.advance(p, q), r) : {B.tick(_, remaining(p, q), M.Clear{}) == M.Clear{} : M.Answer}
      skip(remaining(p, q))
    case Con{+s, +rest}:
      +q = S.goal(p, step)
      +next = S.advance(p, q)
      +n = remaining(p, q)
      +a = B.inspect(b, [s], p, next, r)
      +z = B.inspect(b, rest, p, next, 1n+r)
      +x = M.segment(b, s, next, q, 0n, r)
      +y = R.world(rest, b, next, q, 1n+r)
      -lhs = B.tick(now(b, scene, p, q, r), n, R.world(scene, b, next, q, r))
      %G.segment(b, s, p, step, r) : {lhs == M.earlier(_, R.world(rest, b, p, q, 1n+r)) : M.Answer}
      %sweep(rest, b, p, step, 1n+r) : {lhs == M.earlier(B.tick(a, n, x), _) : M.Answer}
      -rhs = M.earlier(B.tick(a, n, x), B.tick(z, n, y))
      %cons(b, s, rest, p, next, r) : {B.tick(_, n, M.earlier(x, y)) == rhs : M.Answer}
      %R.at_segment(b, s, next, q, 0n, r) : {B.tick(R.first(a, z), n, M.earlier(_, y)) == rhs : M.Answer}
      %R.one_leg(rest, b, next, q, 1n+r) : {B.tick(R.first(a, z), n, M.earlier(R.level(x), _)) == rhs : M.Answer}
      R.ticks(a, z, n, x, y)
