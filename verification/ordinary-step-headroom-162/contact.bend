import Base

# Coordinates are in scaled, translated integer units. Sizes with _pred store size minus one.
type Point is Data:
  Point{x: Nat, y: Nat, z: Nat}

type Body is Data:
  Body{half_pred: Nat, height_pred: Nat}

type Solid is Data:
  Solid{tag: Nat, low: Point, dx_pred: Nat, dy: Nat, dz_pred: Nat}

# Absolute destination on one axis. An unchanged coordinate is a real, stationary leg.
type Step is Data:
  X{x: Nat}
  Y{y: Nat}
  Z{z: Nat}

type Query is Data:
  Stand{foot: Point}
  EmptyRoute{}
  Route{start: Point, steps: List<&2, Step>}

type Answer is Data:
  Clear{}
  Blocked{leg: Nat, distance: Nat, rank: Nat, tag: Nat}

# Does [min(p,q),max(p,q)] meet (lo-above,lo+size+below)?
# Keep the lower expansion on the other side of the comparison to avoid negative coordinates.
def axis(+p: Nat, +q: Nat, +lo: Nat, size: Nat, below: Nat, +above: Nat) -> Maybe<&2, Nat>:
  +end = Nat.add(lo, Nat.add(size, below))
  meets = Nat.is_lt(lo, Nat.add(Nat.max(p, q), above)) && Nat.is_lt(Nat.min(p, q), end)
  gap = Nat.max(Nat.sub(lo, Nat.add(p, above)), Nat.sub(p, end))
  Bool.pick(Maybe<&2, Nat>, meets, Some{gap}, None{})

# Only the moving axis can contribute a nonzero gap.
def contact(x: Maybe<&2, Nat>, y: Maybe<&2, Nat>, z: Maybe<&2, Nat>, leg: Nat, rank: Nat, tag: Nat) -> Answer:
  match x y z:
    case Some{a} Some{b} Some{c}:
      Blocked{leg, Nat.add(a, Nat.add(b, c)), rank, tag}
    case _ _ _:
      Clear{}

def segment(body: Body, solid: Solid, p: Point, q: Point, leg: Nat, rank: Nat) -> Answer:
  Body{w, h} = body
  Solid{tag, low, dx, dy, dz} = solid
  Point{a, b, c} = low
  Point{x, y, z} = p
  Point{u, v, t} = q
  +r = {1n+w : Nat}
  i = axis(x, u, a, 1n+dx, r, r)
  j = axis(y, v, b, dy, 0n, 1n+h)
  k = axis(z, t, c, 1n+dz, r, r)
  contact(i, j, k, leg, rank, tag)

# Right folds in input order: the left record has priority on an exact tie.
def earlier(a: Answer, b: Answer) -> Answer:
  match a b:
    case Clear{} right:
      right
    case left Clear{}:
      left
    case Blocked{+i, +d, r, t} Blocked{+j, +e, s, u}:
      wins = Nat.is_lt(i, j) || (Nat.is_eq(i, j) && Nat.is_le(d, e))
      Bool.pick(Answer, wins, Blocked{i, d, r, t}, Blocked{j, e, s, u})

def destination(step: Step, p: Point) -> Point:
  match step:
    case X{u}:
      Point{_, y, z} = p
      Point{u, y, z}
    case Y{u}:
      Point{x, _, z} = p
      Point{x, u, z}
    case Z{u}:
      Point{x, y, _} = p
      Point{x, y, u}

def path(steps: List<&2, Step>, +p: Point, +body: Body, +s: Solid, +leg: Nat, +rank: Nat) -> Answer:
  match steps:
    case Nil{}:
      Clear{}
    case Con{step, rest}:
      +q = destination(step, p)
      here = segment(body, s, p, q, leg, rank)
      earlier(here, path(rest, q, body, s, 1n+leg, rank))

def test(q: Query, body: Body, s: Solid, rank: Nat) -> Answer:
  match q:
    case Stand{+p}:
      segment(body, s, p, p, 0n, rank)
    case EmptyRoute{}:
      Clear{}
    case Route{p, steps}:
      path(steps, p, body, s, 0n, rank)

def scan(scene: List<&2, Solid>, +body: Body, +q: Query, +rank: Nat) -> Answer:
  match scene:
    case Nil{}:
      Clear{}
    case Con{s, rest}:
      earlier(test(q, body, s, rank), scan(rest, body, q, 1n+rank))

def first(body: Body, scene: List<&2, Solid>, q: Query) -> Answer:
  scan(scene, body, q, 0n)
