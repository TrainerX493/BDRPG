import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_primitives.bend as P
import ./proof_support_identity.bend as D
import ./proof_support_order.bend as H
import ./proof_canonical_scan.bend as V
import ./proof_canonical_extent.bend as E
import ./proof_canonical_orientation.bend as Z
import ./proof_canonical_padding.bend as AABB
import ./proof_canonical_centres.bend as C

def copied_number(+a: T.Rat, +b: T.Rat,
    truth: Pair({A.eq(a, b) == True{} : Bool}, {A.eq(a, b) == True{} : Bool})) ->
    Pair(R.Same(a, b), R.Same(a, b)):
  (first, last) = truth
  (P.eq_sound(a, b, first), P.eq_sound(a, b, last))

def copy_number(+a: T.Rat, +b: T.Rat, real: R.Same(a, b)) -> Pair(R.Same(a, b), R.Same(a, b)):
  copied_number(a, b, C.copies_true(A.eq(a, b), P.eq_complete(a, b, real)))

def replace_direction_target(up: Bool, +x: T.Rat, +end: T.Rat, +target: T.Rat,
    edge: V.Direction(x, end, up), same: R.Same(end, target)) ->
    V.Direction(x, target, up):
  match up:
    case True{}:
      H.le_trans(x, end, target, edge, Z.same_at_most(end, target, same))
    case False{}:
      H.le_trans(target, end, x, Z.same_at_most(target, end, H.same_sym(end, target, same)), edge)

def inside_parts(+ax: T.Rat, +ay: T.Rat, +az: T.Rat, +bx: T.Rat, +by: T.Rat, +bz: T.Rat,
    +x: T.Rat, +y: T.Rat, +z: T.Rat, +pad: Nat,
    height: R.Same(y, ay), x_inside: AABB.Padded(ax, bx, pad, x), z_inside: AABB.Padded(az, bz, pad, z)) ->
    {I.in_bounds(I.inset_bounds(T.Point{ax, ay, az}, T.Point{bx, by, bz}, A.nat(pad)),
      T.Point{x, y, z}) == True{} : Bool}:
  (lo_x, hi_x) = x_inside
  (lo_z, hi_z) = z_inside
  +x0 = A.minus(A.minimum(ax, bx), A.nat(pad))
  +x1 = A.plus(A.maximum(ax, bx), A.nat(pad))
  +z0 = A.minus(A.minimum(az, bz), A.nat(pad))
  +z1 = A.plus(A.maximum(az, bz), A.nat(pad))
  -floor = A.eq(ay, y)
  -lowx = A.le(x0, x)
  -hix = A.le(x, x1)
  -lowz = A.le(z0, z)
  -hiz = A.le(z, z1)
  xy0 = D.and_intro(floor, lowx, P.eq_complete(ay, y, H.same_sym(y, ay, height)), P.le_complete(x0, x, lo_x))
  xy = D.and_intro(floor && lowx, hix, xy0, P.le_complete(x, x1, hi_x))
  xyz0 = D.and_intro(floor && lowx && hix, lowz, xy, P.le_complete(z0, z, lo_z))
  D.and_intro(floor && lowx && hix && lowz, hiz, xyz0, P.le_complete(z, z1, hi_z))

def one_vertex(a: T.Point, b: T.Point, p: T.Point, axis: O.Axis, up: Bool, +pad: Nat,
    height: R.Same(Z.y_coordinate(p), Z.y_coordinate(a)),
    cross: R.Same(O.across(axis, p), O.across(axis, a)),
    lower: V.Direction(O.along(axis, a), O.along(axis, p), up),
    upper: V.Direction(O.along(axis, p), O.along(axis, b), up)) ->
    {I.in_bounds(I.inset_bounds(a, b, A.nat(pad)), p) == True{} : Bool}:
  match a b p axis:
    case T.Point{+ax, ay, +az} T.Point{+bx, by, +bz} T.Point{+x, y, +z} O.AlongX{}:
      inside_parts(ax, ay, az, bx, by, bz, x, y, z, pad, height,
        AABB.oriented_inside(up, ax, bx, pad, x, lower, upper),
        AABB.fixed_inside(az, bz, pad, z, cross))
    case T.Point{+ax, ay, +az} T.Point{+bx, by, +bz} T.Point{+x, y, +z} O.AlongZ{}:
      inside_parts(ax, ay, az, bx, by, bz, x, y, z, pad, height,
        AABB.fixed_inside(ax, bx, pad, x, cross),
        AABB.oriented_inside(up, az, bz, pad, z, lower, upper))

def finish_vertex(+p: T.Point, +rest: List<&2, T.Point>, +a: T.Point, +b: T.Point,
    +axis: O.Axis, +up: Bool, +pad: Nat, +end: T.Rat, -Rest: Type,
    split: Pair(R.Same(end, O.along(axis, b)), R.Same(end, O.along(axis, b))),
    next: Pair(R.Same(Z.y_coordinate(p), Z.y_coordinate(a)), Pair(R.Same(O.across(axis, p), O.across(axis, a)),
      Pair(V.Direction(O.along(axis, a), O.along(axis, p), up), Pair(V.Direction(O.along(axis, p), end, up), Rest)))),
    recurse: R.Same(end, O.along(axis, b)) -> Rest ->
      {I.every_vertex(I.inset_bounds(a, b, A.nat(pad)), rest) == True{} : Bool}) ->
    {I.every_vertex(I.inset_bounds(a, b, A.nat(pad)), p <> rest) == True{} : Bool}:
  (head_eq, tail_eq) = split
  (height, (cross, (lower, (upper, last)))) = next
  -bounds = I.inset_bounds(a, b, A.nat(pad))
  D.and_intro(I.in_bounds(bounds, p), I.every_vertex(bounds, rest),
    one_vertex(a, b, p, axis, up, pad, height, cross, lower,
      replace_direction_target(up, O.along(axis, p), end, O.along(axis, b), upper, head_eq)),
    recurse(tail_eq, last))

def all_inside(xs: List<&2, T.Point>, +a: T.Point, +b: T.Point, +axis: O.Axis, +up: Bool, +pad: Nat, +end: T.Rat,
    same: R.Same(end, O.along(axis, b)),
    enclosure: E.Enclosed(xs, axis, up, Z.y_coordinate(a), O.across(axis, a), O.along(axis, a), end)) ->
    {I.every_vertex(I.inset_bounds(a, b, A.nat(pad)), xs) == True{} : Bool}:
  match xs:
    case Nil{}:
      {==}
    case Con{+p, +rest}:
      T.Point{_, _, _} = p
      finish_vertex(p, rest, a, b, axis, up, pad, end,
        E.Enclosed(rest, axis, up, Z.y_coordinate(a), O.across(axis, a), O.along(axis, a), end),
        copy_number(end, O.along(axis, b), same), enclosure,
        latter => tail => all_inside(rest, a, b, axis, up, pad, end, latter, tail))
