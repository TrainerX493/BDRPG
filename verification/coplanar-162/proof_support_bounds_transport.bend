import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_interval.bend as I
import ./proof_support_identity.bend as H
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as O

def Range(-lo: T.Rat, -x: T.Rat, -hi: T.Rat) -> Type:
  Pair(R.AtMost(lo, x), R.AtMost(x, hi))

def Meaning(b: I.Bounds, p: T.Point) -> Type:
  I.Bounds{x0, x1, z0, z1, h} = b
  T.Point{x, y, z} = p
  Pair(R.Same(h, y), Pair(Range(x0, x, x1), Range(z0, z, z1)))

def IsTrue(-x: Bool) -> Type:
  {x == True{} : Bool}

def Flags(-a: Bool, -b: Bool, -c: Bool, -d: Bool, -e: Bool) -> Type:
  Pair(IsTrue(a), Pair(IsTrue(b), Pair(IsTrue(c), Pair(IsTrue(d), IsTrue(e)))))

def join_flags(-a: Bool, -b: Bool, -c: Bool, -d: Bool, -e: Bool,
    first: Pair(IsTrue(a), Pair(IsTrue(b), IsTrue(c))), tail: Pair(IsTrue(d), IsTrue(e))) -> Flags(a, b, c, d, e):
  (p, (q, r)) = first
  (s, t) = tail
  (p, (q, (r, (s, t))))

def split3_on_left(a: Bool, b: Bool, c: Bool, -d: Bool, -e: Bool,
    packed: Pair(IsTrue(Bool.and(Bool.and(a, b), c)), Pair(IsTrue(d), IsTrue(e)))) -> Flags(a, b, c, d, e):
  (first, tail) = packed
  join_flags(a, b, c, d, e, H.and3_sound(a, b, c, first), tail)

def split5(+a: Bool, +b: Bool, +c: Bool, d: Bool, e: Bool,
    yes: IsTrue(Bool.and(Bool.and(Bool.and(Bool.and(a, b), c), d), e))) -> Flags(a, b, c, d, e):
  split3_on_left(a, b, c, d, e, H.and3_sound(Bool.and(Bool.and(a, b), c), d, e, yes))

def PointFlags(b: I.Bounds, p: T.Point) -> Type:
  I.Bounds{x0, x1, z0, z1, h} = b
  T.Point{+x, y, +z} = p
  Flags(A.eq(h, y), A.le(x0, x), A.le(x, x1), A.le(z0, z), A.le(z, z1))

def unpack(b: I.Bounds, p: T.Point, packed: PointFlags(b, p)) -> Meaning(b, p):
  I.Bounds{x0, x1, z0, z1, h} = b
  T.Point{+x, y, +z} = p
  (same, (xlo, (xhi, (zlo, zhi)))) = packed
  (P.eq_sound(h, y, same), ((P.le_sound(x0, x, xlo), P.le_sound(x, x1, xhi)),
                           (P.le_sound(z0, z, zlo), P.le_sound(z, z1, zhi))))

def bounds_sound(+b: I.Bounds, +p: T.Point, yes: {I.in_bounds(b, p) == True{} : Bool}) -> Meaning(b, p):
  I.Bounds{+x0, +x1, +z0, +z1, +h} = b
  T.Point{+x, +y, +z} = p
  unpack(b, p, split5(A.eq(h, y), A.le(x0, x), A.le(x, x1), A.le(z0, z), A.le(z, z1), yes))

def bounds_complete(b: I.Bounds, p: T.Point, info: Meaning(b, p)) -> {I.in_bounds(b, p) == True{} : Bool}:
  I.Bounds{x0, x1, z0, z1, h} = b
  T.Point{+x, y, +z} = p
  (same, ((xlo, xhi), (zlo, zhi))) = info
  -a = A.eq(h, y)
  -b0 = A.le(x0, x)
  -c = A.le(x, x1)
  -d = A.le(z0, z)
  -e = A.le(z, z1)
  H.and_intro(Bool.and(Bool.and(Bool.and(a, b0), c), d), e,
    H.and_intro(Bool.and(Bool.and(a, b0), c), d,
      H.and_intro(Bool.and(a, b0), c,
        H.and_intro(a, b0, P.eq_complete(h, y, same), P.le_complete(x0, x, xlo)),
        P.le_complete(x, x1, xhi)),
      P.le_complete(z0, z, zlo)),
    P.le_complete(z, z1, zhi))

def now_range(lo: T.Rat, +a: T.Rat, +b: T.Rat, hi: T.Rat, order: Pair(R.AtMost(a, b), R.AtMost(b, a)),
    old: Range(lo, a, hi)) -> Range(lo, b, hi):
  (ab, ba) = order
  (l, r) = old
  (O.le_trans(lo, a, b, l, ab), O.le_trans(b, a, hi, ba, r))

def range_transport(lo: T.Rat, +a: T.Rat, +b: T.Rat, hi: T.Rat, eq: R.Same(a, b),
    old: Range(lo, a, hi)) -> Range(lo, b, hi):
  now_range(lo, a, b, hi, O.same_orders(a, b, eq), old)

def meaning_transport(b: I.Bounds, a: T.Point, v: T.Point, same: R.SamePoint(a, v), old: Meaning(b, a)) -> Meaning(b, v):
  I.Bounds{x0, x1, z0, z1, h} = b
  T.Point{ax, ay, az} = a
  T.Point{vx, vy, vz} = v
  (x, (y, z)) = same
  (ey, (px, pz)) = old
  (O.same_trans(h, ay, vy, ey, y), (range_transport(x0, ax, vx, x1, x, px), range_transport(z0, az, vz, z1, z, pz)))

def bounds_transport(+bounds: I.Bounds, +a: T.Point, +b: T.Point, same: R.SamePoint(a, b),
    inside: {I.in_bounds(bounds, a) == True{} : Bool}) -> {I.in_bounds(bounds, b) == True{} : Bool}:
  bounds_complete(bounds, b, meaning_transport(bounds, a, b, same, bounds_sound(bounds, a, inside)))
