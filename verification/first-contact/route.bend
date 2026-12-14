import Base
import ./arithmetic.bend as A
import ./contact.bend as M
import ./contact_spec.bend as S
import ./legs.bend as L
import ./ranking.bend as R
import ./sweep.bend as W

def add(i: Nat, a: M.Answer) -> M.Answer:
  match a:
    case M.Clear{}:
      M.Clear{}
    case M.Blocked{j, d, r, t}:
      M.Blocked{Nat.add(i, j), d, r, t}

def zero(a: M.Answer) -> {a == add(0n, a) : M.Answer}:
  match a:
    case M.Clear{}:
      {==}
    case M.Blocked{_, _, _, _}:
      {==}

def offset(i: Nat, here: M.Answer, later: M.Answer) ->
    {add(i, R.first(R.level(here), L.inc(later))) ==
      R.first(R.project(i, here), add(1n+i, later)) : M.Answer}:
  match here later:
    case M.Clear{} M.Clear{}:
      {==}
    case M.Clear{} M.Blocked{j, d, r, t}:
      %A.succ(i, j) : {M.Blocked{Nat.add(i, 1n+j), d, r, t} == M.Blocked{_, d, r, t} : M.Answer}
      {==}
    case M.Blocked{_, d, r, t} _:
      %A.zero(i) : {M.Blocked{Nat.add(i, 0n), d, r, t} == M.Blocked{_, d, r, t} : M.Answer}
      {==}

def empty(scene: List<&2, M.Solid>, -p: M.Point, -b: M.Body, -r: Nat) ->
    {M.Clear{} == L.paths(scene, Nil{}, p, b, r) : M.Answer}:
  match scene:
    case Nil{}:
      {==}
    case Con{_, tail}:
      %empty(tail, p, b, 1n+r) : {M.Clear{} == M.earlier(M.Clear{}, _) : M.Answer}
      {==}

def seen(steps: List<&2, M.Step>, a: M.Answer, -p: M.Point, -b: M.Body, -scene: List<&2, M.Solid>, -i: Nat) ->
    {R.first(a, S.route(steps, M.Clear{}, p, b, scene, i)) == S.route(steps, a, p, b, scene, i) : M.Answer}:
  match steps a:
    case Nil{} M.Clear{}:
      {==}
    case Nil{} M.Blocked{_, _, _, _}:
      {==}
    case Con{_, _} M.Clear{}:
      {==}
    case Con{_, _} M.Blocked{_, _, _, _}:
      {==}

def route(steps: List<&2, M.Step>, +p: M.Point, +b: M.Body, +scene: List<&2, M.Solid>, +i: Nat) ->
    {add(i, L.paths(scene, steps, p, b, 0n)) == S.route(steps, M.Clear{}, p, b, scene, i) : M.Answer}:
  match steps:
    case Nil{}:
      %empty(scene, p, b, 0n) : {add(i, _) == M.Clear{} : M.Answer}
      {==}
    case Con{+step, +rest}:
      +q = S.goal(p, step)
      +here = R.world(scene, b, p, q, 0n)
      +later = L.paths(scene, rest, q, b, 0n)
      -lhs = add(i, L.paths(scene, steps, p, b, 0n))
      +hit = S.samples(Nat.max(1n, S.length(p, q)), M.Clear{}, p, q, b, scene, i, 0n)
      %seen(rest, hit, q, b, scene, 1n+i) : {lhs == _ : M.Answer}
      %W.all(p, step, b, scene, i) : {lhs == R.first(_, S.route(rest, M.Clear{}, q, b, scene, 1n+i)) : M.Answer}
      %route(rest, q, b, scene, 1n+i) : {lhs == R.first(R.project(i, here), _) : M.Answer}
      -rhs = R.first(R.project(i, here), add(1n+i, later))
      %L.cross(scene, step, rest, p, b, 0n) : {add(i, _) == rhs : M.Answer}
      %R.one_leg(scene, b, p, q, 0n) : {add(i, R.first(_, L.inc(later))) == rhs : M.Answer}
      offset(i, here, later)

def scan(scene: List<&2, M.Solid>, -steps: List<&2, M.Step>, -p: M.Point, -b: M.Body, -r: Nat) ->
    {L.paths(scene, steps, p, b, r) == M.scan(scene, b, M.Route{p, steps}, r) : M.Answer}:
  match scene:
    case Nil{}:
      {==}
    case Con{s, rest}:
      %scan(rest, steps, p, b, 1n+r) : {L.paths(scene, steps, p, b, r) ==
        M.earlier(M.path(steps, p, b, s, 0n, r), _) : M.Answer}
      {==}

def travel(+b: M.Body, +scene: List<&2, M.Solid>, +p: M.Point, +steps: List<&2, M.Step>) ->
    {M.first(b, scene, M.Route{p, steps}) == S.exact(b, scene, M.Route{p, steps}) : M.Answer}:
  +paths = L.paths(scene, steps, p, b, 0n)
  %scan(scene, steps, p, b, 0n) : {_ == S.exact(b, scene, M.Route{p, steps}) : M.Answer}
  %route(steps, p, b, scene, 0n) : {paths == _ : M.Answer}
  zero(paths)
