import Base
import ./coplanar_types.bend as T
import ./coplanar_exact.bend as A

type Rectangle is Data:
  Rectangle{min_x: T.Rat, max_x: T.Rat, min_z: T.Rat, max_z: T.Rat}

def rectangle(c: Nat, f: T.FloorRow) -> Rectangle:
  T.FloorRow{_, x, z, _} = f
  +span = A.nat(Nat.double(c))
  +lo_x = A.times(A.of_signed(x), span)
  +lo_z = A.times(A.of_signed(z), span)
  Rectangle{lo_x, A.plus(lo_x, span), lo_z, A.plus(lo_z, span)}

def centre_of_rect(r: Rectangle, q: Nat, e: T.Signed) -> T.Point:
  Rectangle{x0, x1, z0, z1} = r
  +half = {T.Frac{1n, 0n, 1n} : T.Rat}
  T.Point{A.times(A.plus(x0, x1), half), A.times(A.of_signed(e), A.nat(q)), A.times(A.plus(z0, z1), half)}

def centre(c: Nat, q: Nat, +f: T.FloorRow) -> T.Point:
  T.FloorRow{_, _, _, e} = f
  centre_of_rect(rectangle(c, f), q, e)

def first_centre(p: T.RectPair) -> T.Point:
  T.RectPair{_, a, _, c, q, _} = p
  centre(Nat.add(c, 1n), Nat.add(q, 1n), a)

def last_centre(p: T.RectPair) -> T.Point:
  T.RectPair{_, _, b, c, q, _} = p
  centre(Nat.add(c, 1n), Nat.add(q, 1n), b)

def reverse_pair(p: T.RectPair) -> T.RectPair:
  T.RectPair{k, a, b, c, q, w} = p
  T.RectPair{k, b, a, c, q, w}

def address(p: T.RectPair, ps: List<&2, T.Point>) -> T.Route:
  T.RectPair{k, af, bf, _, _, _} = p
  T.FloorRow{a, _, _, _} = af
  T.FloorRow{b, _, _, _} = bf
  T.Route{k, a, b, ps}

def separation(+a: T.Rat, +b: T.Rat) -> T.Rat:
  A.maximum(A.minus(a, b), A.minus(b, a))

def body_fits(p: T.RectPair) -> Bool:
  T.RectPair{_, _, _, c, _, w} = p
  Nat.is_lt(Nat.add(w, 1n), Nat.add(c, 1n))

def adjacent_pair(p: T.RectPair) -> Bool:
  T.RectPair{_, af, bf, _, _, _} = p
  T.FloorRow{a, ax, az, ae} = af
  T.FloorRow{b, bx, bz, be} = bf
  dx = separation(A.of_signed(ax), A.of_signed(bx))
  dz = separation(A.of_signed(az), A.of_signed(bz))
  Bool.not(A.tile_equal(a, b)) &&
    A.eq(A.of_signed(ae), A.of_signed(be)) &&
    A.eq(A.plus(dx, dz), A.nat(1n))

def valid_pair(+p: T.RectPair) -> Bool:
  body_fits(p) && adjacent_pair(p)

def last_vertex(ps: List<&2, T.Point>, a: T.Point) -> T.Point:
  match ps:
    case Nil{}:
      a
    case Con{b, bs}:
      last_vertex(bs, b)

def endpoints(+p: T.RectPair, ps: List<&2, T.Point>) -> Bool:
  match ps:
    case Con{a, Con{b, bs}}:
      A.point_equal(a, first_centre(p)) && A.point_equal(last_vertex(bs, b), last_centre(p))
    case _:
      False{}

def route_ok(+p: T.RectPair, r: T.Route) -> Bool:
  T.RectPair{k, af, bf, _, _, _} = p
  T.FloorRow{a, _, _, _} = af
  T.FloorRow{b, _, _, _} = bf
  T.Route{rk, ra, rb, ps} = r
  A.frame_equal(k, rk) && A.tile_equal(a, ra) && A.tile_equal(b, rb) && endpoints(p, ps)

def route_gate(ok: Bool, p: T.RectPair, r: T.Route) -> T.Gate:
  match ok:
    case False{}:
      T.WrongRoute{}
    case True{}:
      T.PairReady{p, r}

def eligible_gate(+p: T.RectPair, +r: T.Route, fits: Bool, neighbors: Bool) -> T.Gate:
  match fits neighbors:
    case False{} _:
      T.BadInput{}
    case True{} False{}:
      T.NotPair{}
    case True{} True{}:
      route_gate(route_ok(p, r), p, r)

def classify(q: T.Query) -> T.Gate:
  match q:
    case T.WireFailure{}:
      T.BadInput{}
    case T.Offer{+p, r}:
      eligible_gate(p, r, body_fits(p), adjacent_pair(p))

def nth_leg(ps: List<&2, T.Point>, i: Nat) -> Maybe<&2, T.Leg>:
  match ps i:
    case Con{a, Con{b, _}} 0n:
      Some{T.Leg{a, b}}
    case Con{_, rest} 1n+j:
      nth_leg(rest, j)
    case _ _:
      None{}

def leg_at(r: T.Route, i: Nat) -> Maybe<&2, T.Leg>:
  T.Route{_, _, _, ps} = r
  nth_leg(ps, i)

def unit_parameter(+t: T.Rat) -> Bool:
  A.le(A.nat(0n), t) && A.le(t, A.nat(1n))

def blend(+t: T.Rat, a: T.Rat, b: T.Rat) -> T.Rat:
  A.plus(A.times(A.minus(A.nat(1n), t), a), A.times(t, b))

def affine(leg: T.Leg, +t: T.Rat) -> T.Point:
  T.Leg{from, to} = leg
  T.Point{a, b, c} = from
  T.Point{x, y, z} = to
  T.Point{blend(t, a, x), blend(t, b, y), blend(t, c, z)}

def same_height(a: T.Point, b: T.Point) -> Bool:
  T.Point{_, h, _} = a
  T.Point{_, y, _} = b
  A.eq(y, h)

def on_plane(p: T.RectPair, x: T.Point) -> Bool:
  same_height(first_centre(p), x)

def between(lo: T.Rat, +x: T.Rat, hi: T.Rat) -> Bool:
  A.le(lo, x) && A.le(x, hi)

def square_has(p: T.RectPair, x: T.Point, a: T.Rat, b: T.Rat) -> Bool:
  T.RectPair{_, _, _, _, _, w} = p
  T.Point{+cx, _, +cz} = x
  +r = A.nat(Nat.add(w, 1n))
  between(A.minus(cx, r), a, A.plus(cx, r)) &&
    between(A.minus(cz, r), b, A.plus(cz, r))

def contains(r: Rectangle, x: T.Rat, z: T.Rat) -> Bool:
  Rectangle{x0, x1, z0, z1} = r
  between(x0, x, x1) && between(z0, z, z1)

def first_has(p: T.RectPair, x: T.Rat, z: T.Rat) -> Bool:
  T.RectPair{_, a, _, c, _, _} = p
  contains(rectangle(Nat.add(c, 1n), a), x, z)

def last_has(p: T.RectPair, x: T.Rat, z: T.Rat) -> Bool:
  T.RectPair{_, _, b, c, _, _} = p
  contains(rectangle(Nat.add(c, 1n), b), x, z)

def parameter_tail(ps: List<&2, T.Point>, ts: List<&2, T.Rat>, prev: T.Rat, +axis: T.Leg) -> Bool:
  match ps ts:
    case Nil{} Nil{}:
      A.eq(prev, A.nat(1n))
    case Con{p, rest} Con{+t, more}:
      unit_parameter(t) && A.le(prev, t) &&
        A.point_equal(p, affine(axis, t)) && parameter_tail(rest, more, t, axis)
    case _ _:
      False{}

def ordered_affine(+p: T.RectPair, r: T.Route, ts: List<&2, T.Rat>) -> Bool:
  T.Route{_, _, _, ps} = r
  match ps ts:
    case Con{x, rest} Con{+t, more}:
      axis = {T.Leg{first_centre(p), last_centre(p)} : T.Leg}
      A.eq(t, A.nat(0n)) && A.point_equal(x, first_centre(p)) &&
        parameter_tail(rest, more, t, axis)
    case _ _:
      False{}
