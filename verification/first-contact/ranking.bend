import Base
import ./contact.bend as M
import ./events.bend as B

def first(a: M.Answer, b: M.Answer) -> M.Answer:
  match a:
    case M.Clear{}:
      b
    case M.Blocked{i, d, r, t}:
      M.Blocked{i, d, r, t}

def project(i: Nat, a: M.Answer) -> M.Answer:
  match a:
    case M.Clear{}:
      M.Clear{}
    case M.Blocked{_, d, r, t}:
      M.Blocked{i, d, r, t}

def level(a: M.Answer) -> M.Answer:
  project(0n, a)

def at_contact(x: Maybe<&2, Nat>, y: Maybe<&2, Nat>, z: Maybe<&2, Nat>, -i: Nat, -r: Nat, -t: Nat) ->
    {project(i, M.contact(x, y, z, 0n, r, t)) == M.contact(x, y, z, i, r, t) : M.Answer}:
  match x y z:
    case None{} _ _:
      {==}
    case Some{_} None{} _:
      {==}
    case Some{_} Some{_} None{}:
      {==}
    case Some{_} Some{_} Some{_}:
      {==}

def at_segment(b: M.Body, s: M.Solid, p: M.Point, q: M.Point, -i: Nat, -r: Nat) ->
    {project(i, M.segment(b, s, p, q, 0n, r)) == M.segment(b, s, p, q, i, r) : M.Answer}:
  match b s p q:
    case M.Body{+w, h} M.Solid{t, M.Point{a, b, c}, dx, dy, dz} M.Point{x, y, z} M.Point{u, v, f}:
      at_contact(M.axis(x, u, a, 1n+dx, 1n+w, 1n+w),
        M.axis(y, v, b, dy, 0n, 1n+h), M.axis(z, f, c, 1n+dz, 1n+w, 1n+w), i, r, t)

def level_pick(ok: Bool, -d: Nat, -r: Nat, -t: Nat, -e: Nat, -s: Nat, -u: Nat) ->
    {level(Bool.pick(M.Answer, ok, M.Blocked{0n, d, r, t}, M.Blocked{0n, e, s, u})) ==
      Bool.pick(M.Answer, ok, M.Blocked{0n, d, r, t}, M.Blocked{0n, e, s, u}) : M.Answer}:
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

def level_pair(a: M.Answer, b: M.Answer) ->
    {level(M.earlier(level(a), level(b))) == M.earlier(level(a), level(b)) : M.Answer}:
  match a b:
    case M.Clear{} M.Clear{}:
      {==}
    case M.Clear{} M.Blocked{_, _, _, _}:
      {==}
    case M.Blocked{_, _, _, _} M.Clear{}:
      {==}
    case M.Blocked{_, d, r, t} M.Blocked{_, e, s, u}:
      level_pick(Nat.is_le(d, e), d, r, t, e, s, u)

def world(scene: List<&2, M.Solid>, +b: M.Body, +p: M.Point, +q: M.Point, +r: Nat) -> M.Answer:
  match scene:
    case Nil{}:
      M.Clear{}
    case Con{s, rest}:
      M.earlier(M.segment(b, s, p, q, 0n, r), world(rest, b, p, q, 1n+r))

def one_leg(scene: List<&2, M.Solid>, +b: M.Body, +p: M.Point, +q: M.Point, +r: Nat) ->
    {level(world(scene, b, p, q, r)) == world(scene, b, p, q, r) : M.Answer}:
  match scene:
    case Nil{}:
      {==}
    case Con{+s, +rest}:
      -head = M.segment(b, s, p, q, 0n, r)
      -later = world(rest, b, p, q, 1n+r)
      %at_segment(b, s, p, q, 0n, r) :
        {level(M.earlier(_, later)) == M.earlier(_, later) : M.Answer}
      %one_leg(rest, b, p, q, 1n+r) :
        {level(M.earlier(level(head), _)) == M.earlier(level(head), _) : M.Answer}
      level_pair(M.segment(b, s, p, q, 0n, r), world(rest, b, p, q, 1n+r))

def later_pick(ok: Bool, -d: Nat, -r: Nat, -t: Nat, -e: Nat, -s: Nat, -u: Nat, -n: Nat) ->
    {B.tick(M.Clear{}, 1n+n, Bool.pick(M.Answer, ok, M.Blocked{0n, d, r, t}, M.Blocked{0n, e, s, u})) ==
      Bool.pick(M.Answer, ok, M.Blocked{0n, 1n+d, r, t}, M.Blocked{0n, 1n+e, s, u}) : M.Answer}:
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

# If two records hit now, the earlier record wins. If neither hits,
# increasing both distances by one preserves their comparison.
def ticks(a: M.Answer, b: M.Answer, n: Nat, c: M.Answer, d: M.Answer) ->
    {B.tick(first(a, b), n, M.earlier(level(c), level(d))) ==
      M.earlier(B.tick(a, n, c), B.tick(b, n, d)) : M.Answer}:
  match a b n c d:
    case M.Blocked{_, _, _, _} M.Blocked{_, _, _, _} _ _ _:
      {==}
    case M.Blocked{_, _, _, _} M.Clear{} 0n _ _:
      {==}
    case M.Blocked{_, _, _, _} M.Clear{} 1n+_ _ M.Clear{}:
      {==}
    case M.Blocked{_, _, _, _} M.Clear{} 1n+_ _ M.Blocked{_, _, _, _}:
      {==}
    case M.Clear{} M.Blocked{_, _, _, _} 0n _ _:
      {==}
    case M.Clear{} M.Blocked{_, _, _, _} 1n+_ M.Clear{} _:
      {==}
    case M.Clear{} M.Blocked{_, _, _, _} 1n+_ M.Blocked{_, _, _, _} _:
      {==}
    case M.Clear{} M.Clear{} 0n _ _:
      {==}
    case M.Clear{} M.Clear{} 1n+_ M.Clear{} M.Clear{}:
      {==}
    case M.Clear{} M.Clear{} 1n+_ M.Blocked{_, _, _, _} M.Clear{}:
      {==}
    case M.Clear{} M.Clear{} 1n+_ M.Clear{} M.Blocked{_, _, _, _}:
      {==}
    case M.Clear{} M.Clear{} 1n+k M.Blocked{_, x, r, t} M.Blocked{_, y, s, u}:
      later_pick(Nat.is_le(x, y), x, r, t, y, s, u, k)
