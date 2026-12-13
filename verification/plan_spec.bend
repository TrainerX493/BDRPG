import Base
import ./connections.bend as C

# Represent an integer by p - n, without requiring either term to be zero.
type Z is Data:
  Z{p: Nat, n: Nat}

def signed(x: C.Int) -> Z:
  match x:
    case C.Pos{n}:
      Z{n, 0n}
    case C.Neg{n}:
      Z{0n, 1n+n}

def plus(a: Z, b: Z) -> Z:
  Z{p, n} = a
  Z{q, m} = b
  Z{Nat.add(p, q), Nat.add(n, m)}

def above(a: Z, b: Z) -> Nat:
  Z{p, n} = a
  Z{q, m} = b
  Nat.sub(Nat.add(p, m), Nat.add(q, n))

def distance(+a: Z, +b: Z) -> Nat:
  Nat.max(above(a, b), above(b, a))

def same(a: Z, b: Z) -> Bool:
  Nat.is_eq(distance(a, b), 0n)

type Site is Data:
  Site{x: Z, z: Z, level: Z}

def site(f: C.Floor) -> Site:
  C.Floor{_, x, z, l} = f
  Site{signed(x), signed(z), signed(l)}

def same_site(a: Site, b: Site) -> Bool:
  Site{x, z, l} = a
  Site{u, v, h} = b
  same(x, u) && same(z, v) && same(l, h)

def id(f: C.Floor) -> Nat:
  C.Floor{i, _, _, _} = f
  i

# Each floor must be the sole occurrence of its ID or its position.
def occurrences(+a: C.Floor, fs: List<&2, C.Floor>) -> Nat:
  match fs:
    case Nil{}:
      0n
    case Con{+b, rest}:
      hit = Nat.is_eq(id(a), id(b)) || same_site(site(a), site(b))
      Nat.add(Bool.pick(Nat, hit, 1n, 0n), occurrences(a, rest))

def unique(+fs: List<&2, C.Floor>, remaining: List<&2, C.Floor>) -> Bool:
  match remaining:
    case Nil{}:
      True{}
    case Con{f, rest}:
      Nat.is_eq(occurrences(f, fs), 1n) && unique(fs, rest)

def locate(fs: List<&2, C.Floor>, +n: Nat) -> Maybe<&2, Site>:
  match fs:
    case Nil{}:
      None{}
    case Con{+f, rest}:
      Bool.pick(Maybe<&2, Site>, Nat.is_eq(n, id(f)), Some{site(f)}, locate(rest, n))

# In doubled coordinates the midpoint of a side identifies its shared edge.
def midpoint.offset(u: Z, v: Z, l: Z, side: C.Side) -> Site:
  match side:
    case C.North{}:
      Site{u, plus(v, Z{0n, 1n}), l}
    case C.East{}:
      Site{plus(u, Z{1n, 0n}), v, l}
    case C.South{}:
      Site{u, plus(v, Z{1n, 0n}), l}
    case C.West{}:
      Site{plus(u, Z{0n, 1n}), v, l}

def midpoint(s: Site, side: C.Side) -> Site:
  Site{+x, +z, l} = s
  u = plus(x, x)
  v = plus(z, z)
  midpoint.offset(u, v, l, side)

type Mark is Data:
  Mark{at: Site, face: C.Face, number: Nat}

def find(ms: List<&2, Mark>, +s: Site) -> Maybe<&2, Mark>:
  match ms:
    case Nil{}:
      None{}
    case Con{Mark{+at, face, n}, rest}:
      Bool.pick(Maybe<&2, Mark>, same_site(at, s), Some{Mark{at, face, n}}, find(rest, s))

def add(+ms: List<&2, Mark>, m: Mark, prior: Maybe<&2, Mark>) -> Maybe<&2, List<&2, Mark>>:
  match prior:
    case None{}:
      Some{m <> ms}
    case Some{_}:
      None{}

def marks(+fs: List<&2, C.Floor>, bs: List<&2, C.Boundary>, +n: Nat) -> Maybe<&2, List<&2, Mark>>:
  match bs:
    case Nil{}:
      Some{Nil{}}
    case Con{C.Boundary{i, side, face}, rest}:
      do Maybe<&2, List<&2, Mark>>:
        origin : Site <- locate(fs, i)
        +ms : List<&2, Mark> <- marks(fs, rest, 1n+n)
        +at : Site = midpoint(origin, side)
        add(ms, Mark{at, face, n}, find(ms, at))

def portals(+fs: List<&2, C.Floor>, js: List<&2, C.Jump>) -> Maybe<&2, List<&2, C.Connection>>:
  match js:
    case Nil{}:
      Some{Nil{}}
    case Con{C.Jump{+s, +d}, rest}:
      do Maybe<&2, List<&2, C.Connection>>:
        source : Site <- locate(fs, s)
        destination : Site <- locate(fs, d)
        tail : List<&2, C.Connection> <- portals(fs, rest)
        return C.Connection{s, d, C.ViaPortal{}} <> tail

def passage(a: Maybe<&2, Mark>, b: Maybe<&2, Mark>) -> Maybe<&2, C.Crossing>:
  match a b:
    case Some{Mark{_, C.Wall{}, _}} _:
      None{}
    case _ Some{Mark{_, C.Wall{}, _}}:
      None{}
    case Some{Mark{Site{_, _, l}, C.Door{}, i}} Some{Mark{Site{_, _, h}, C.Door{}, j}}:
      Some{C.ViaDoor{Bool.pick(Nat, Nat.is_gt(above(l, h), 0n), j, i)}}
    case Some{Mark{_, C.Door{}, i}} _:
      Some{C.ViaDoor{i}}
    case _ Some{Mark{_, C.Door{}, j}}:
      Some{C.ViaDoor{j}}
    case _ _:
      Some{C.OnFoot{}}

# A cardinal pair has Manhattan distance one. Its midpoint is the sum of its columns.
def between(reach: Nat, +ms: List<&2, Mark>, a: Site, b: Site) -> Maybe<&2, C.Crossing>:
  Site{+x, +z, +l} = a
  Site{+u, +v, +h} = b
  adjacent = Nat.is_eq(Nat.add(distance(x, u), distance(z, v)), 1n)
  +mx = plus(x, u)
  +mz = plus(z, v)
  faces = passage(find(ms, Site{mx, mz, l}), find(ms, Site{mx, mz, h}))
  Bool.pick(Maybe<&2, C.Crossing>, adjacent && Nat.is_le(distance(l, h), reach), faces, None{})

def prepend(a: Nat, b: Nat, pass: Maybe<&2, C.Crossing>, after: List<&2, C.Connection>) -> List<&2, C.Connection>:
  match pass:
    case None{}:
      after
    case Some{travel}:
      C.Connection{a, b, travel} <> after

def row(+r: Nat, +ms: List<&2, Mark>, +a: C.Floor, bs: List<&2, C.Floor>, tail: List<&2, C.Connection>) -> List<&2, C.Connection>:
  match bs:
    case Nil{}:
      tail
    case Con{+b, rest}:
      after = row(r, ms, a, rest, tail)
      prepend(id(a), id(b), between(r, ms, site(a), site(b)), after)

def pairs(+r: Nat, +ms: List<&2, Mark>, as: List<&2, C.Floor>, +bs: List<&2, C.Floor>, tail: List<&2, C.Connection>) -> List<&2, C.Connection>:
  match as:
    case Nil{}:
      tail
    case Con{a, rest}:
      row(r, ms, a, bs, pairs(r, ms, rest, bs, tail))

def checked(r: Nat, +fs: List<&2, C.Floor>, bs: List<&2, C.Boundary>, js: List<&2, C.Jump>, ok: Bool) -> Maybe<&2, List<&2, C.Connection>>:
  match ok:
    case False{}:
      None{}
    case True{}:
      do Maybe<&2, List<&2, C.Connection>>:
        ms : List<&2, Mark> <- marks(fs, bs, 1n)
        tail : List<&2, C.Connection> <- portals(fs, js)
        return pairs(r, ms, fs, fs, tail)

def plan_spec(p: C.Plan) -> Maybe<&2, List<&2, C.Connection>>:
  C.Plan{r, +fs, bs, js} = p
  checked(r, fs, bs, js, unique(fs, fs))
