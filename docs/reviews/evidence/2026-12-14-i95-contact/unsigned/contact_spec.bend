import Base
import ./contact.bend as M

# At a sample, double all coordinates. The closest solid point to the
# body centre is obtained by clamping each coordinate to its closed span.
def distance(+a: Nat, +b: Nat) -> Nat:
  Nat.sub(Nat.max(a, b), Nat.min(a, b))

def within(+centre: Nat, radius: Nat, +low: Nat, span: Nat) -> Bool:
  nearest = Nat.min(Nat.double(Nat.add(low, span)), Nat.max(Nat.double(low), centre))
  Nat.is_lt(distance(nearest, centre), radius)

def occupant(scene: List<&2, M.Solid>, +centre: M.Point, +r: Nat, +h: Nat, +leg: Nat, +travel: Nat, +rank: Nat) -> M.Answer:
  match scene:
    case Nil{}:
      M.Clear{}
    case Con{M.Solid{tag, M.Point{a, b, c}, dx, dy, dz}, rest}:
      M.Point{+x, +y, +z} = centre
      inside = within(x, r, a, 1n+dx) && within(y, h, b, dy) && within(z, r, c, 1n+dz)
      found = {M.Blocked{leg, travel, rank, tag} : M.Answer}
      Bool.pick(M.Answer, inside, found, occupant(rest, M.Point{x, y, z}, r, h, leg, travel, 1n+rank))

def sample(body: M.Body, scene: List<&2, M.Solid>, a: M.Point, b: M.Point, leg: Nat, travel: Nat) -> M.Answer:
  M.Body{w, height} = body
  M.Point{x, y, z} = a
  M.Point{u, v, t} = b
  +h = {1n+height : Nat}
  centre = {M.Point{Nat.add(x, u), Nat.add(h, Nat.add(y, v)), Nat.add(z, t)} : M.Point}
  occupant(scene, centre, Nat.double(1n+w), h, leg, travel, 0n)

def towards(+a: Nat, +b: Nat) -> Nat:
  up = Bool.pick(Nat, Nat.is_lt(a, b), 1n+a, a)
  Bool.pick(Nat, Nat.is_gt(a, b), Nat.sub(a, 1n), up)

def advance(a: M.Point, b: M.Point) -> M.Point:
  M.Point{x, y, z} = a
  M.Point{u, v, t} = b
  M.Point{towards(x, u), towards(y, v), towards(z, t)}

# One midpoint per unit interval, in travel order. For a stationary leg
# there is just one sample and advance leaves the point unchanged.
def samples(n: Nat, seen: M.Answer, +p: M.Point, +q: M.Point, +body: M.Body, +scene: List<&2, M.Solid>, +leg: Nat, +travel: Nat) -> M.Answer:
  match n seen:
    case 0n result:
      result
    case 1n+k M.Blocked{i, d, r, t}:
      M.Blocked{i, d, r, t}
    case 1n+left M.Clear{}:
      +next = advance(p, q)
      hit = sample(body, scene, p, next, leg, travel)
      samples(left, hit, next, q, body, scene, leg, 1n+travel)

def goal(p: M.Point, step: M.Step) -> M.Point:
  match p step:
    case M.Point{_, y, z} M.X{u}:
      M.Point{u, y, z}
    case M.Point{x, _, z} M.Y{v}:
      M.Point{x, v, z}
    case M.Point{x, y, _} M.Z{t}:
      M.Point{x, y, t}

def length(p: M.Point, q: M.Point) -> Nat:
  M.Point{x, y, z} = p
  M.Point{u, v, t} = q
  Nat.add(distance(x, u), Nat.add(distance(y, v), distance(z, t)))

def route(steps: List<&2, M.Step>, seen: M.Answer, +p: M.Point, +body: M.Body, +scene: List<&2, M.Solid>, +leg: Nat) -> M.Answer:
  match steps seen:
    case Nil{} result:
      result
    case Con{_, _} M.Blocked{i, d, r, t}:
      M.Blocked{i, d, r, t}
    case Con{s, rest} M.Clear{}:
      +q = goal(p, s)
      hit = samples(Nat.max(1n, length(p, q)), M.Clear{}, p, q, body, scene, leg, 0n)
      route(rest, hit, q, body, scene, 1n+leg)

def exact(body: M.Body, scene: List<&2, M.Solid>, q: M.Query) -> M.Answer:
  match q:
    case M.Stand{+p}:
      sample(body, scene, p, p, 0n, 0n)
    case M.EmptyRoute{}:
      M.Clear{}
    case M.Route{p, steps}:
      route(steps, M.Clear{}, p, body, scene, 0n)
