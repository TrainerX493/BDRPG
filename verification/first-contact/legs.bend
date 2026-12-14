import Base
import ./contact.bend as M
import ./contact_spec.bend as S
import ./ranking.bend as R

def inc(a: M.Answer) -> M.Answer:
  match a:
    case M.Clear{}:
      M.Clear{}
    case M.Blocked{i, d, r, t}:
      M.Blocked{1n+i, d, r, t}

def choose(ok: Bool, -i: Nat, -x: Nat, -r: Nat, -t: Nat, -j: Nat, -y: Nat, -s: Nat, -u: Nat) ->
    {inc(Bool.pick(M.Answer, ok, M.Blocked{i, x, r, t}, M.Blocked{j, y, s, u})) ==
      Bool.pick(M.Answer, ok, M.Blocked{1n+i, x, r, t}, M.Blocked{1n+j, y, s, u}) : M.Answer}:
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

def preserve(a: M.Answer, b: M.Answer) ->
    {inc(M.earlier(a, b)) == M.earlier(inc(a), inc(b)) : M.Answer}:
  match a b:
    case M.Clear{} M.Clear{}:
      {==}
    case M.Clear{} M.Blocked{_, _, _, _}:
      {==}
    case M.Blocked{_, _, _, _} M.Clear{}:
      {==}
    case M.Blocked{+i, x, r, t} M.Blocked{+j, y, s, u}:
      choose(Nat.is_lt(i, j) || (Nat.is_eq(i, j) && Nat.is_le(x, y)), i, x, r, t, j, y, s, u)

def index(a: M.Answer, -i: Nat) ->
    {inc(R.project(i, a)) == R.project(1n+i, a) : M.Answer}:
  match a:
    case M.Clear{}:
      {==}
    case M.Blocked{_, _, _, _}:
      {==}

def segment(+b: M.Body, +s: M.Solid, +p: M.Point, +q: M.Point, -i: Nat, +r: Nat) ->
    {inc(M.segment(b, s, p, q, i, r)) == M.segment(b, s, p, q, 1n+i, r) : M.Answer}:
  %R.at_segment(b, s, p, q, i, r) : {inc(_) == M.segment(b, s, p, q, 1n+i, r) : M.Answer}
  %R.at_segment(b, s, p, q, 1n+i, r) :
    {inc(R.project(i, M.segment(b, s, p, q, 0n, r))) == _ : M.Answer}
  index(M.segment(b, s, p, q, 0n, r), i)

def shift(steps: List<&2, M.Step>, +p: M.Point, +b: M.Body, +s: M.Solid, +i: Nat, +r: Nat) ->
    {inc(M.path(steps, p, b, s, i, r)) == M.path(steps, p, b, s, 1n+i, r) : M.Answer}:
  match steps:
    case Nil{}:
      {==}
    case Con{step, +rest}:
      +q = M.destination(step, p)
      -lhs = inc(M.path(steps, p, b, s, i, r))
      %segment(b, s, p, q, i, r) : {lhs == M.earlier(_, M.path(rest, q, b, s, 2n+i, r)) : M.Answer}
      %shift(rest, q, b, s, 1n+i, r) : {lhs == M.earlier(inc(M.segment(b, s, p, q, i, r)), _) : M.Answer}
      preserve(M.segment(b, s, p, q, i, r), M.path(rest, q, b, s, 1n+i, r))

def priority(a: M.Answer, b: M.Answer) ->
    {R.first(R.level(a), inc(b)) == M.earlier(R.level(a), inc(b)) : M.Answer}:
  match a b:
    case M.Clear{} M.Clear{}:
      {==}
    case M.Clear{} M.Blocked{_, _, _, _}:
      {==}
    case M.Blocked{_, _, _, _} M.Clear{}:
      {==}
    case M.Blocked{_, _, _, _} M.Blocked{_, _, _, _}:
      {==}

def goal(p: M.Point, step: M.Step) ->
    {S.goal(p, step) == M.destination(step, p) : M.Point}:
  match p step:
    case M.Point{_, _, _} M.X{_}:
      {==}
    case M.Point{_, _, _} M.Y{_}:
      {==}
    case M.Point{_, _, _} M.Z{_}:
      {==}

def path(+step: M.Step, +rest: List<&2, M.Step>, +p: M.Point, +b: M.Body, +s: M.Solid, +r: Nat) ->
    {R.first(M.segment(b, s, p, S.goal(p, step), 0n, r), inc(M.path(rest, S.goal(p, step), b, s, 0n, r))) ==
      M.path(step <> rest, p, b, s, 0n, r) : M.Answer}:
  +q = S.goal(p, step)
  +a = M.segment(b, s, p, q, 0n, r)
  +z = M.path(rest, q, b, s, 0n, r)
  %goal(p, step) :
    {R.first(a, inc(z)) == M.earlier(M.segment(b, s, p, _, 0n, r), M.path(rest, _, b, s, 1n, r)) : M.Answer}
  %shift(rest, q, b, s, 0n, r) : {R.first(a, inc(z)) == M.earlier(a, _) : M.Answer}
  %R.at_segment(b, s, p, q, 0n, r) : {R.first(_, inc(z)) == M.earlier(_, inc(z)) : M.Answer}
  priority(a, z)

def winner(ok: Bool, -x: Nat, -r: Nat, -t: Nat, -y: Nat, -s: Nat, -u: Nat, -later: M.Answer) ->
    {R.first(Bool.pick(M.Answer, ok, M.Blocked{0n, x, r, t}, M.Blocked{0n, y, s, u}), later) ==
      Bool.pick(M.Answer, ok, M.Blocked{0n, x, r, t}, M.Blocked{0n, y, s, u}) : M.Answer}:
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

# Compare this leg across all solids before taking any later leg.
def transpose(a: M.Answer, b: M.Answer, c: M.Answer, d: M.Answer) ->
    {R.first(M.earlier(R.level(a), R.level(b)), inc(M.earlier(c, d))) ==
      M.earlier(R.first(R.level(a), inc(c)), R.first(R.level(b), inc(d))) : M.Answer}:
  match a b c d:
    case M.Clear{} M.Clear{} _ _:
      preserve(c, d)
    case M.Blocked{_, _, _, _} M.Clear{} _ M.Clear{}:
      {==}
    case M.Blocked{_, _, _, _} M.Clear{} _ M.Blocked{_, _, _, _}:
      {==}
    case M.Clear{} M.Blocked{_, _, _, _} M.Clear{} _:
      {==}
    case M.Clear{} M.Blocked{_, _, _, _} M.Blocked{_, _, _, _} _:
      {==}
    case M.Blocked{_, x, r, t} M.Blocked{_, y, s, u} _ _:
      winner(Nat.is_le(x, y), x, r, t, y, s, u, inc(M.earlier(c, d)))

def paths(scene: List<&2, M.Solid>, +steps: List<&2, M.Step>, +p: M.Point, +b: M.Body, +r: Nat) -> M.Answer:
  match scene:
    case Nil{}:
      M.Clear{}
    case Con{s, rest}:
      M.earlier(M.path(steps, p, b, s, 0n, r), paths(rest, steps, p, b, 1n+r))

def cross(scene: List<&2, M.Solid>, +step: M.Step, +rest: List<&2, M.Step>, +p: M.Point, +b: M.Body, +r: Nat) ->
    {R.first(R.world(scene, b, p, S.goal(p, step), r), inc(paths(scene, rest, S.goal(p, step), b, r))) ==
      paths(scene, step <> rest, p, b, r) : M.Answer}:
  match scene:
    case Nil{}:
      {==}
    case Con{+s, +tail}:
      +q = S.goal(p, step)
      +a = M.segment(b, s, p, q, 0n, r)
      +z = R.world(tail, b, p, q, 1n+r)
      +c = M.path(rest, q, b, s, 0n, r)
      +d = paths(tail, rest, q, b, 1n+r)
      -lhs = R.first(R.world(scene, b, p, q, r), inc(paths(scene, rest, q, b, r)))
      %path(step, rest, p, b, s, r) :
        {lhs == M.earlier(_, paths(tail, step <> rest, p, b, 1n+r)) : M.Answer}
      %cross(tail, step, rest, p, b, 1n+r) : {lhs == M.earlier(R.first(a, inc(c)), _) : M.Answer}
      %R.at_segment(b, s, p, q, 0n, r) : {R.first(M.earlier(_, z), inc(M.earlier(c, d))) ==
        M.earlier(R.first(_, inc(c)), R.first(z, inc(d))) : M.Answer}
      %R.one_leg(tail, b, p, q, 1n+r) : {R.first(M.earlier(R.level(a), _), inc(M.earlier(c, d))) ==
        M.earlier(R.first(R.level(a), inc(c)), R.first(_, inc(d))) : M.Answer}
      transpose(a, z, c, d)
