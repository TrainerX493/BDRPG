import Base
import ./contact.bend as M
import ./contact_spec.bend as S

def at(hit: Bool, r: Nat, t: Nat) -> M.Answer:
  Bool.pick(M.Answer, hit, M.Blocked{0n, 0n, r, t}, M.Clear{})

# All answers inside a single sweep are relative to its start.
def tick(now: M.Answer, n: Nat, later: M.Answer) -> M.Answer:
  match now n later:
    case M.Blocked{_, _, r, t} _ _:
      M.Blocked{0n, 0n, r, t}
    case M.Clear{} 0n _:
      M.Clear{}
    case M.Clear{} 1n+_ M.Clear{}:
      M.Clear{}
    case M.Clear{} 1n+_ M.Blocked{_, d, r, t}:
      M.Blocked{0n, 1n+d, r, t}

def inspect(b: M.Body, scene: List<&2, M.Solid>, p: M.Point, q: M.Point, r: Nat) -> M.Answer:
  M.Body{w, height} = b
  M.Point{x, y, z} = p
  M.Point{u, v, t} = q
  +h = {1n+height : Nat}
  centre = {M.Point{Nat.add(x, u), Nat.add(h, Nat.add(y, v)), Nat.add(z, t)} : M.Point}
  S.occupant(scene, centre, Nat.double(1n+w), h, 0n, 0n, r)

def unfolds(-b: M.Body, -s: M.Solid, -p: M.Point, -q: M.Point, -r: Nat, -next: M.Point, -n: Nat) -> Type:
  {tick(inspect(b, [s], p, next, r), n, M.segment(b, s, next, q, 0n, r)) ==
    M.segment(b, s, p, q, 0n, r) : M.Answer}
