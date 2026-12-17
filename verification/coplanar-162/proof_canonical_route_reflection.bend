import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./proof_support_nat.bend as N
import ./proof_support_identity.bend as D
import ./proof_canonical_scan.bend as C

# A Boolean structural comparison, not rational value equality. It preserves
# the exact numerator components, denominator, ordered vertices and all IDs.
def rat_same(a: T.Rat, b: T.Rat) -> Bool:
  T.Frac{p, n, d} = a
  T.Frac{u, v, e} = b
  Nat.is_eq(p, u) && Nat.is_eq(n, v) && Nat.is_eq(d, e)

def frac_fields(-p: Nat, -n: Nat, -d: Nat, -u: Nat, -v: Nat, -e: Nat,
    left: {p == u : Nat}, right: {n == v : Nat}, scale: {d == e : Nat}) ->
    {T.Frac{p, n, d} == T.Frac{u, v, e} : T.Rat}:
  %left : {T.Frac{p, n, d} == T.Frac{_, v, e} : T.Rat}
  %right : {T.Frac{p, n, d} == T.Frac{p, _, e} : T.Rat}
  %scale : {T.Frac{p, n, d} == T.Frac{p, n, _} : T.Rat}
  {==}

def rat_fields(+p: Nat, +n: Nat, +d: Nat, +u: Nat, +v: Nat, +e: Nat,
    all: Pair({Nat.is_eq(p, u) == True{} : Bool}, Pair({Nat.is_eq(n, v) == True{} : Bool}, {Nat.is_eq(d, e) == True{} : Bool}))) ->
    {T.Frac{p, n, d} == T.Frac{u, v, e} : T.Rat}:
  (left, (right, scale)) = all
  frac_fields(p, n, d, u, v, e, N.eq_sound(p, u, left), N.eq_sound(n, v, right), N.eq_sound(d, e, scale))

def rat_sound(a: T.Rat, b: T.Rat, yes: {rat_same(a, b) == True{} : Bool}) -> {a == b : T.Rat}:
  T.Frac{+p, +n, +d} = a
  T.Frac{+u, +v, +e} = b
  rat_fields(p, n, d, u, v, e, D.and3_sound(Nat.is_eq(p, u), Nat.is_eq(n, v), Nat.is_eq(d, e), yes))

def point_same(a: T.Point, b: T.Point) -> Bool:
  T.Point{x, y, z} = a
  T.Point{u, v, w} = b
  rat_same(x, u) && rat_same(y, v) && rat_same(z, w)

def point_fields(-x: T.Rat, -y: T.Rat, -z: T.Rat, -u: T.Rat, -v: T.Rat, -w: T.Rat,
    ax: {x == u : T.Rat}, ay: {y == v : T.Rat}, az: {z == w : T.Rat}) -> {T.Point{x, y, z} == T.Point{u, v, w} : T.Point}:
  %ax : {T.Point{x, y, z} == T.Point{_, v, w} : T.Point}
  %ay : {T.Point{x, y, z} == T.Point{x, _, w} : T.Point}
  %az : {T.Point{x, y, z} == T.Point{x, y, _} : T.Point}
  {==}

def xyz_sound(+x: T.Rat, +y: T.Rat, +z: T.Rat, +u: T.Rat, +v: T.Rat, +w: T.Rat,
    bits: Pair({rat_same(x, u) == True{} : Bool}, Pair({rat_same(y, v) == True{} : Bool}, {rat_same(z, w) == True{} : Bool}))) ->
    {T.Point{x, y, z} == T.Point{u, v, w} : T.Point}:
  (ax, (ay, az)) = bits
  point_fields(x, y, z, u, v, w, rat_sound(x, u, ax), rat_sound(y, v, ay), rat_sound(z, w, az))

def point_sound(a: T.Point, b: T.Point, yes: {point_same(a, b) == True{} : Bool}) -> {a == b : T.Point}:
  T.Point{+x, +y, +z} = a
  T.Point{+u, +v, +w} = b
  xyz_sound(x, y, z, u, v, w, D.and3_sound(rat_same(x, u), rat_same(y, v), rat_same(z, w), yes))

def points_same(xs: List<&2, T.Point>, ys: List<&2, T.Point>) -> Bool:
  match xs ys:
    case Nil{} Nil{}:
      True{}
    case Con{a, rest} Con{b, tail}:
      point_same(a, b) && points_same(rest, tail)
    case _ _:
      False{}

def point_cons(-a: T.Point, -b: T.Point, -xs: List<&2, T.Point>, -ys: List<&2, T.Point>,
    left: {a == b : T.Point}, later: {xs == ys : List<&2, T.Point>}) ->
    {a <> xs == b <> ys : List<&2, T.Point>}:
  %left : {a <> xs == _ <> ys : List<&2, T.Point>}
  %later : {a <> xs == a <> _ : List<&2, T.Point>}
  {==}

def with_heads(+a: T.Point, +b: T.Point, -rest: List<&2, T.Point>, -tail: List<&2, T.Point>,
    proofs: Pair({point_same(a, b) == True{} : Bool}, {points_same(rest, tail) == True{} : Bool}),
    next: {points_same(rest, tail) == True{} : Bool} -> {rest == tail : List<&2, T.Point>}) ->
    {a <> rest == b <> tail : List<&2, T.Point>}:
  (first, later) = proofs
  point_cons(a, b, rest, tail, point_sound(a, b, first), next(later))

def points_sound(xs: List<&2, T.Point>, ys: List<&2, T.Point>, proof: {points_same(xs, ys) == True{} : Bool}) ->
    {xs == ys : List<&2, T.Point>}:
  match xs ys:
    case Nil{} Nil{}:
      {==}
    case Con{+a, +rest} Con{+b, +tail}:
      with_heads(a, b, rest, tail, D.and_sound(point_same(a, b), points_same(rest, tail), proof),
        rest_yes => points_sound(rest, tail, rest_yes))
    case Con{a, rest} Nil{}:
      Empty.absurd({a <> rest == [] : List<&2, T.Point>}, N.false_not_true(proof))
    case Nil{} Con{b, tail}:
      Empty.absurd({[] == b <> tail : List<&2, T.Point>}, N.false_not_true(proof))

def route_same(r: T.Route, s: T.Route) -> Bool:
  T.Route{k, a, b, ps} = r
  T.Route{v, x, y, qs} = s
  A.frame_equal(k, v) && A.tile_equal(a, x) && A.tile_equal(b, y) && points_same(ps, qs)

def each_field(-k: T.Frame, -a: T.TileId, -b: T.TileId, -ps: List<&2, T.Point>,
    -v: T.Frame, -x: T.TileId, -y: T.TileId, -qs: List<&2, T.Point>,
    af: {k == v : T.Frame}, al: {a == x : T.TileId}, ar: {b == y : T.TileId}, ls: {ps == qs : List<&2, T.Point>}) ->
    {T.Route{k, a, b, ps} == T.Route{v, x, y, qs} : T.Route}:
  %af : {T.Route{k, a, b, ps} == T.Route{_, x, y, qs} : T.Route}
  %al : {T.Route{k, a, b, ps} == T.Route{k, _, y, qs} : T.Route}
  %ar : {T.Route{k, a, b, ps} == T.Route{k, a, _, qs} : T.Route}
  %ls : {T.Route{k, a, b, ps} == T.Route{k, a, b, _} : T.Route}
  {==}

def route_fields(+k: T.Frame, +a: T.TileId, +b: T.TileId, +ps: List<&2, T.Point>,
    +v: T.Frame, +x: T.TileId, +y: T.TileId, +qs: List<&2, T.Point>,
    yes: C.Parts4(A.frame_equal(k, v), A.tile_equal(a, x), A.tile_equal(b, y), points_same(ps, qs))) ->
    {T.Route{k, a, b, ps} == T.Route{v, x, y, qs} : T.Route}:
  (fr, (ai, (bi, pts))) = yes
  each_field(k, a, b, ps, v, x, y, qs, D.frame_eq_sound(k, v, fr), D.tile_eq_sound(a, x, ai),
    D.tile_eq_sound(b, y, bi), points_sound(ps, qs, pts))

def route_sound(r: T.Route, s: T.Route, yes: {route_same(r, s) == True{} : Bool}) -> {r == s : T.Route}:
  T.Route{+k, +a, +b, +ps} = r
  T.Route{+v, +x, +y, +qs} = s
  route_fields(k, a, b, ps, v, x, y, qs,
    C.and4_sound(A.frame_equal(k, v), A.tile_equal(a, x), A.tile_equal(b, y), points_same(ps, qs), yes))
