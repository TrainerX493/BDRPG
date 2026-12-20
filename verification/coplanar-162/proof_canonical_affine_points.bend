import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as H
import ./proof_support_convex.bend as C
import ./proof_support_convex_order.bend as V
import ./proof_canonical_centres.bend as X

def LineAt(-p: T.Point, -k: O.Axis, -h: T.Rat, -cross: T.Rat, -along: T.Rat) -> Type:
  Pair(R.Same(X.y_coord(p), h), Pair(R.Same(O.across(k, p), cross), R.Same(O.along(k, p), along)))

def FlatAt(-p: T.Point, -k: O.Axis, -h: T.Rat, -cross: T.Rat) -> Type:
  Pair(R.Same(X.y_coord(p), h), R.Same(O.across(k, p), cross))

def AlongBlend(+k: O.Axis, a: T.Point, b: T.Point, t: T.Rat) -> T.Rat:
  S.blend(t, O.along(k, a), O.along(k, b))

def affine_line(k: O.Axis, +a: T.Point, +b: T.Point, +t: T.Rat,
    height: R.Same(X.y_coord(b), X.y_coord(a)),
    other: R.Same(O.across(k, b), O.across(k, a)),
    unit_h: {S.unit_parameter(t) == True{} : Bool}, unit_c: {S.unit_parameter(t) == True{} : Bool}) ->
    LineAt(S.affine(T.Leg{a, b}, t), k, X.y_coord(a), O.across(k, a), AlongBlend(k, a, b, t)):
  match k a b:
    case O.AlongX{} T.Point{+x, +y, +z} T.Point{+u, +v, +w}:
      (C.blend_equal_ends(y, v, t, H.same_sym(v, y, height), unit_h),
         (C.blend_equal_ends(z, w, t, H.same_sym(w, z, other), unit_c), P.same_refl(S.blend(t, x, u))))
    case O.AlongZ{} T.Point{+x, +y, +z} T.Point{+u, +v, +w}:
      (C.blend_equal_ends(y, v, t, H.same_sym(v, y, height), unit_h),
         (C.blend_equal_ends(x, u, t, H.same_sym(u, x, other), unit_c), P.same_refl(S.blend(t, z, w))))

def affine_line_parts(+k: O.Axis, +a: T.Point, +b: T.Point, +t: T.Rat,
    fixed: FlatAt(b, k, X.y_coord(a), O.across(k, a)),
    unit: Pair({S.unit_parameter(t) == True{} : Bool}, {S.unit_parameter(t) == True{} : Bool})) ->
    LineAt(S.affine(T.Leg{a, b}, t), k, X.y_coord(a), O.across(k, a), AlongBlend(k, a, b, t)):
  (ha, ca) = fixed
  (uh, uc) = unit
  affine_line(k, a, b, t, ha, ca, uh, uc)

def affine_is_line(+k: O.Axis, +a: T.Point, +b: T.Point, +t: T.Rat,
    fixed: FlatAt(b, k, X.y_coord(a), O.across(k, a)), unit: {S.unit_parameter(t) == True{} : Bool}) ->
    LineAt(S.affine(T.Leg{a, b}, t), k, X.y_coord(a), O.across(k, a), AlongBlend(k, a, b, t)):
  affine_line_parts(k, a, b, t, fixed, X.copies_true(S.unit_parameter(t), unit))

def flat_join(-p: T.Point, -k: O.Axis, -h: T.Rat, -c: T.Rat, -x: T.Rat,
    fixed: FlatAt(p, k, h, c), inline: R.Same(O.along(k, p), x)) -> LineAt(p, k, h, c, x):
  (yy, cc) = fixed
  (yy, (cc, inline))

def same_line_scalar(+a: T.Rat, +b: T.Rat, +x: T.Rat, ax: R.Same(a, x), bx: R.Same(b, x)) -> R.Same(a, b):
  H.same_trans(a, x, b, ax, H.same_sym(b, x, bx))

def combine_line(+a: T.Point, +b: T.Point, +k: O.Axis, +h: T.Rat, +c: T.Rat, +x: T.Rat,
    first: LineAt(a, k, h, c, x), second: LineAt(b, k, h, c, x)) ->
    Pair(R.Same(X.y_coord(a), X.y_coord(b)),
      Pair(R.Same(O.across(k, a), O.across(k, b)), R.Same(O.along(k, a), O.along(k, b)))):
  (ay, (ac, ax)) = first
  (by, (bc, bx)) = second
  (same_line_scalar(X.y_coord(a), X.y_coord(b), h, ay, by),
    (same_line_scalar(O.across(k, a), O.across(k, b), c, ac, bc),
     same_line_scalar(O.along(k, a), O.along(k, b), x, ax, bx)))

def line_is_point(k: O.Axis, a: T.Point, b: T.Point,
    pieces: Pair(R.Same(X.y_coord(a), X.y_coord(b)),
      Pair(R.Same(O.across(k, a), O.across(k, b)), R.Same(O.along(k, a), O.along(k, b))))) -> R.SamePoint(a, b):
  match k a b:
    case O.AlongX{} T.Point{_, _, _} T.Point{_, _, _}:
      (y, (z, x)) = pieces
      (x, (y, z))
    case O.AlongZ{} T.Point{_, _, _} T.Point{_, _, _}:
      (y, (x, z)) = pieces
      (x, (y, z))

def same_line_point(+a: T.Point, +b: T.Point, +k: O.Axis, h: T.Rat, c: T.Rat, x: T.Rat,
    first: LineAt(a, k, h, c, x), second: LineAt(b, k, h, c, x)) -> R.SamePoint(a, b):
  line_is_point(k, a, b, combine_line(a, b, k, h, c, x, first, second))

def point_to_line(k: O.Axis, a: T.Point, b: T.Point, same: R.SamePoint(a, b)) ->
    LineAt(a, k, X.y_coord(b), O.across(k, b), O.along(k, b)):
  match k a b:
    case O.AlongX{} T.Point{_, _, _} T.Point{_, _, _}:
      (x, (y, z)) = same
      (y, (z, x))
    case O.AlongZ{} T.Point{_, _, _} T.Point{_, _, _}:
      (x, (y, z)) = same
      (y, (x, z))

def line_substitute(+a: T.Point, +b: T.Point, +k: O.Axis, +h: T.Rat, +c: T.Rat, +x: T.Rat,
    first: LineAt(a, k, X.y_coord(b), O.across(k, b), O.along(k, b)), second: LineAt(b, k, h, c, x)) ->
    LineAt(a, k, h, c, x):
  (ay, (ac, ax)) = first
  (by, (bc, bx)) = second
  (H.same_trans(X.y_coord(a), X.y_coord(b), h, ay, by),
    (H.same_trans(O.across(k, a), O.across(k, b), c, ac, bc),
     H.same_trans(O.along(k, a), O.along(k, b), x, ax, bx)))

def place_affine_point(+p: T.Point, +k: O.Axis, +a: T.Point, +b: T.Point, +t: T.Rat,
    fixed: FlatAt(b, k, X.y_coord(a), O.across(k, a)), unit: {S.unit_parameter(t) == True{} : Bool},
    at: LineAt(p, k, X.y_coord(a), O.across(k, a), AlongBlend(k, a, b, t))) ->
    R.SamePoint(p, S.affine(T.Leg{a, b}, t)):
  same_line_point(p, S.affine(T.Leg{a, b}, t), k, X.y_coord(a), O.across(k, a), AlongBlend(k, a, b, t),
    at, affine_is_line(k, a, b, t, fixed, unit))

def locate_affine_point(+p: T.Point, +k: O.Axis, +a: T.Point, +b: T.Point, +t: T.Rat,
    fixed: FlatAt(b, k, X.y_coord(a), O.across(k, a)), unit: {S.unit_parameter(t) == True{} : Bool},
    on: R.SamePoint(p, S.affine(T.Leg{a, b}, t))) ->
    LineAt(p, k, X.y_coord(a), O.across(k, a), AlongBlend(k, a, b, t)):
  +interp = S.affine(T.Leg{a, b}, t)
  line_substitute(p, interp, k, X.y_coord(a), O.across(k, a), AlongBlend(k, a, b, t),
    point_to_line(k, p, interp, on), affine_is_line(k, a, b, t, fixed, unit))

def blend_mix(+a: T.Rat, +b: T.Rat, +u: T.Rat, +v: T.Rat, +t: T.Rat,
    a_same: Pair(R.AtMost(a, u), R.AtMost(u, a)), b_same: Pair(R.AtMost(b, v), R.AtMost(v, b)),
    unit: Pair({S.unit_parameter(t) == True{} : Bool}, {S.unit_parameter(t) == True{} : Bool})) ->
    R.Same(S.blend(t, a, b), S.blend(t, u, v)):
  (aup, aback) = a_same
  (bup, bback) = b_same
  (tu, tv) = unit
  H.le_antisym(S.blend(t, a, b), S.blend(t, u, v), V.blend_order(t, a, b, u, v, aup, bup, tu),
     V.blend_order(t, u, v, a, b, aback, bback, tv))

def blend_replace(+a: T.Rat, +b: T.Rat, +u: T.Rat, +v: T.Rat, +t: T.Rat,
    first: R.Same(a, u), last: R.Same(b, v), unit: {S.unit_parameter(t) == True{} : Bool}) ->
    R.Same(S.blend(t, a, b), S.blend(t, u, v)):
  blend_mix(a, b, u, v, t, H.same_orders(a, u, first), H.same_orders(b, v, last), X.copies_true(S.unit_parameter(t), unit))

def affine_replace_components(a: T.Point, b: T.Point, c: T.Point, d: T.Point, +t: T.Rat,
    first: R.SamePoint(a, c), last: R.SamePoint(b, d),
    unit_x: {S.unit_parameter(t) == True{} : Bool}, unit_y: {S.unit_parameter(t) == True{} : Bool},
    unit_z: {S.unit_parameter(t) == True{} : Bool}) -> R.SamePoint(S.affine(T.Leg{a, b}, t), S.affine(T.Leg{c, d}, t)):
  T.Point{ax, ay, az} = a
  T.Point{bx, by, bz} = b
  T.Point{cx, cy, cz} = c
  T.Point{dx, dy, dz} = d
  (sx, (sy, sz)) = first
  (tx, (ty, tz)) = last
  (blend_replace(ax, bx, cx, dx, t, sx, tx, unit_x),
    (blend_replace(ay, by, cy, dy, t, sy, ty, unit_y), blend_replace(az, bz, cz, dz, t, sz, tz, unit_z)))


def triple_from_two(+bit: Bool, both: Pair({bit == True{} : Bool}, {bit == True{} : Bool})) ->
    Pair({bit == True{} : Bool}, Pair({bit == True{} : Bool}, {bit == True{} : Bool})):
  (x, y) = both
  (x, X.copies_true(bit, y))

def three_checks(+bit: Bool, one: {bit == True{} : Bool}) ->
    Pair({bit == True{} : Bool}, Pair({bit == True{} : Bool}, {bit == True{} : Bool})):
  triple_from_two(bit, X.copies_true(bit, one))

def affine_replace_coords(a: T.Point, b: T.Point, c: T.Point, d: T.Point, +t: T.Rat,
    first: R.SamePoint(a, c), last: R.SamePoint(b, d),
    units: Pair({S.unit_parameter(t) == True{} : Bool},
      Pair({S.unit_parameter(t) == True{} : Bool}, {S.unit_parameter(t) == True{} : Bool}))) ->
    R.SamePoint(S.affine(T.Leg{a, b}, t), S.affine(T.Leg{c, d}, t)):
  (ux, (uy, uz)) = units
  affine_replace_components(a, b, c, d, t, first, last, ux, uy, uz)

def affine_replace(a: T.Point, b: T.Point, c: T.Point, d: T.Point, +t: T.Rat,
    first: R.SamePoint(a, c), last: R.SamePoint(b, d), unit: {S.unit_parameter(t) == True{} : Bool}) ->
    R.SamePoint(S.affine(T.Leg{a, b}, t), S.affine(T.Leg{c, d}, t)):
  affine_replace_coords(a, b, c, d, t, first, last, three_checks(S.unit_parameter(t), unit))
