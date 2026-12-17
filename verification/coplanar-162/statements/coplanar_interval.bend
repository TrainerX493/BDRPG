import Base
import ./coplanar_types.bend as T
import ./coplanar_exact.bend as A

type Bounds is Data:
  Bounds{x_min: T.Rat, x_max: T.Rat, z_min: T.Rat, z_max: T.Rat, height: T.Rat}

# Derive the two centres directly from authored lattice positions.
def middle(x: T.Signed, c: Nat) -> T.Rat:
  +i = A.of_signed(x)
  A.times(A.plus(A.plus(i, i), A.nat(1n)), A.nat(c))

def direct_center(c_pred: Nat, e_pred: Nat, f: T.FloorRow) -> T.Point:
  T.FloorRow{_, x, z, e} = f
  +c = Nat.add(c_pred, 1n)
  T.Point{middle(x, c), A.times(A.of_signed(e), A.nat(Nat.add(e_pred, 1n))), middle(z, c)}

def start(p: T.RectPair) -> T.Point:
  T.RectPair{_, a, _, c, q, _} = p
  direct_center(c, q, a)

def destination(p: T.RectPair) -> T.Point:
  T.RectPair{_, _, b, c, q, _} = p
  direct_center(c, q, b)

def one_step(+d: T.Rat) -> Bool:
  A.eq(d, A.nat(1n)) || A.eq(d, A.negative(A.nat(1n)))

def plain_pair(p: T.RectPair) -> Bool:
  T.RectPair{_, af, bf, _, _, _} = p
  T.FloorRow{a, x, z, h} = af
  T.FloorRow{b, u, v, y} = bf
  +dx = A.minus(A.of_signed(u), A.of_signed(x))
  +dz = A.minus(A.of_signed(v), A.of_signed(z))
  Bool.not(A.tile_equal(a, b)) && A.eq(A.of_signed(h), A.of_signed(y)) &&
    ((one_step(dx) && A.eq(dz, A.nat(0n))) || (A.eq(dx, A.nat(0n)) && one_step(dz)))

def has_last(ps: List<&2, T.Point>, x: T.Point, y: T.Point) -> Bool:
  match ps:
    case Nil{}:
      A.point_equal(x, y)
    case Con{a, rest}:
      has_last(rest, a, y)

def has_terminals(ps: List<&2, T.Point>, a: T.Point, b: T.Point) -> Bool:
  match ps:
    case Con{head, Con{next, rem}}:
      A.point_equal(head, a) && has_last(rem, next, b)
    case _:
      False{}

def route_matches(+p: T.RectPair, r: T.Route) -> Bool:
  T.RectPair{needed_key, af, bf, _, _, _} = p
  T.FloorRow{needed_a, _, _, _} = af
  T.FloorRow{needed_b, _, _, _} = bf
  T.Route{key, a, b, ps} = r
  A.frame_equal(key, needed_key) && A.tile_equal(a, needed_a) &&
    A.tile_equal(b, needed_b) && has_terminals(ps, start(p), destination(p))

def with_route(ok: Bool, p: T.RectPair, r: T.Route) -> T.Gate:
  match ok:
    case False{}:
      T.WrongRoute{}
    case True{}:
      T.PairReady{p, r}

def with_pair(ok: Bool, +p: T.RectPair, +r: T.Route) -> T.Gate:
  match ok:
    case False{}:
      T.NotPair{}
    case True{}:
      with_route(route_matches(p, r), p, r)

def with_width(ok: Bool, +p: T.RectPair, r: T.Route) -> T.Gate:
  match ok:
    case False{}:
      T.BadInput{}
    case True{}:
      with_pair(plain_pair(p), p, r)

def checked(+p: T.RectPair, r: T.Route) -> T.Gate:
  T.RectPair{_, _, _, cp, _, wp} = p
  with_width(Nat.is_lt(wp, cp), p, r)

def gate(q: T.Query) -> T.Gate:
  match q:
    case T.WireFailure{}:
      T.BadInput{}
    case T.Offer{p, r}:
      checked(p, r)

# For an admitted pair the support strip is the two centres' bounds
# expanded by one doubled-mm half-cell, then inset by the body radius.
def inset_bounds(left: T.Point, right: T.Point, +pad: T.Rat) -> Bounds:
  T.Point{+a, y, +b} = left
  T.Point{+u, _, +v} = right
  Bounds{A.minus(A.minimum(a, u), pad), A.plus(A.maximum(a, u), pad),
         A.minus(A.minimum(b, v), pad), A.plus(A.maximum(b, v), pad), y}

def bounds(+p: T.RectPair) -> Bounds:
  T.RectPair{_, _, _, c, _, w} = p
  inset_bounds(start(p), destination(p), A.nat(Nat.sub(c, w)))

def in_bounds(b: Bounds, p: T.Point) -> Bool:
  Bounds{x0, x1, z0, z1, h} = b
  T.Point{+x, y, +z} = p
  A.eq(h, y) && A.le(x0, x) && A.le(x, x1) && A.le(z0, z) && A.le(z, z1)

def every_vertex(+b: Bounds, ps: List<&2, T.Point>) -> Bool:
  match ps:
    case Nil{}:
      True{}
    case Con{p, rest}:
      in_bounds(b, p) && every_vertex(b, rest)

def vertices_result(ok: Bool) -> T.Decision:
  match ok:
    case True{}:
      T.Accepted{}
    case False{}:
      T.Unsupported{}

def gate_result(g: T.Gate) -> T.Decision:
  match g:
    case T.BadInput{}:
      T.Malformed{}
    case T.NotPair{}:
      T.OutsidePair{}
    case T.WrongRoute{}:
      T.InvalidRoute{}
    case T.PairReady{pair, T.Route{_, _, _, ps}}:
      vertices_result(every_vertex(bounds(pair), ps))

def check(q: T.Query) -> T.Decision:
  gate_result(gate(q))
