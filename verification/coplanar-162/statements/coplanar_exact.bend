import Base
import ./coplanar_types.bend as T

def nat(n: Nat) -> T.Rat:
  T.Frac{n, 0n, 0n}

def of_signed(z: T.Signed) -> T.Rat:
  T.Signed{p, n} = z
  T.Frac{p, n, 0n}

def negative(v: T.Rat) -> T.Rat:
  T.Frac{p, n, d} = v
  T.Frac{n, p, d}

def plus(a: T.Rat, b: T.Rat) -> T.Rat:
  T.Frac{p, n, d} = a
  T.Frac{u, v, e} = b
  +m = Nat.add(d, 1n)
  +k = Nat.add(e, 1n)
  T.Frac{Nat.add(Nat.mul(p, k), Nat.mul(u, m)),
         Nat.add(Nat.mul(n, k), Nat.mul(v, m)),
         Nat.sub(Nat.mul(m, k), 1n)}

def minus(a: T.Rat, b: T.Rat) -> T.Rat:
  plus(a, negative(b))

def times(a: T.Rat, b: T.Rat) -> T.Rat:
  T.Frac{+p, +n, d} = a
  T.Frac{+u, +v, e} = b
  T.Frac{Nat.add(Nat.mul(p, u), Nat.mul(n, v)),
         Nat.add(Nat.mul(p, v), Nat.mul(n, u)),
         Nat.sub(Nat.mul(Nat.add(d, 1n), Nat.add(e, 1n)), 1n)}

def cmp(a: T.Rat, b: T.Rat) -> Cmp:
  T.Frac{p, n, d} = a
  T.Frac{u, v, e} = b
  +m = Nat.add(d, 1n)
  +k = Nat.add(e, 1n)
  Nat.cmp(Nat.add(Nat.mul(p, k), Nat.mul(v, m)), Nat.add(Nat.mul(n, k), Nat.mul(u, m)))

def eq(a: T.Rat, b: T.Rat) -> Bool:
  Cmp.is_eq(cmp(a, b))

def le(a: T.Rat, b: T.Rat) -> Bool:
  Cmp.is_le(cmp(a, b))

def minimum(+a: T.Rat, +b: T.Rat) -> T.Rat:
  Bool.pick(T.Rat, le(a, b), a, b)

def maximum(+a: T.Rat, +b: T.Rat) -> T.Rat:
  Bool.pick(T.Rat, le(a, b), b, a)

def is_equal(order: Cmp) -> Bool:
  match order:
    case EQ{}:
      True{}
    case _:
      False{}

def tile_equal(a: T.TileId, b: T.TileId) -> Bool:
  T.TileId{u} = a
  T.TileId{v} = b
  is_equal(Word.cmp(64n, u, v))

def octets_equal(a: List<&2, Word(8n)>, b: List<&2, Word(8n)>) -> Bool:
  match a b:
    case Nil{} Nil{}:
      True{}
    case Con{x, xs} Con{y, ys}:
      is_equal(Word.cmp(8n, x, y)) && octets_equal(xs, ys)
    case _ _:
      False{}

def frame_equal(a: T.Frame, b: T.Frame) -> Bool:
  T.Frame{world_a, T.MapId{map_a}, snapshot_a} = a
  T.Frame{world_b, T.MapId{map_b}, snapshot_b} = b
  octets_equal(world_a, world_b) &&
    is_equal(Word.cmp(64n, map_a, map_b)) &&
    octets_equal(snapshot_a, snapshot_b)

def point_equal(a: T.Point, b: T.Point) -> Bool:
  T.Point{x, y, z} = a
  T.Point{u, v, w} = b
  eq(x, u) && eq(y, v) && eq(z, w)
