import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_rational_adequacy.bend as Q
import ./proof_support_identity.bend as I
import ./proof_support_primitives.bend as P

def observations(-x: T.Rat, -y: T.Rat, -z: T.Rat, -u: T.Rat, -v: T.Rat, -w: T.Rat) -> Type:
  Pair({A.eq(x, u) == True{} : Bool}, Pair({A.eq(y, v) == True{} : Bool}, {A.eq(z, w) == True{} : Bool}))

def point_from_parts(x: T.Rat, y: T.Rat, z: T.Rat, u: T.Rat, v: T.Rat, w: T.Rat,
    parts: observations(x, y, z, u, v, w)) -> R.SamePoint(T.Point{x, y, z}, T.Point{u, v, w}):
  (a, (b, c)) = parts
  (P.eq_sound(x, u, a), (P.eq_sound(y, v, b), P.eq_sound(z, w, c)))

def point_sound(a: T.Point, b: T.Point, same: {A.point_equal(a, b) == True{} : Bool}) -> R.SamePoint(a, b):
  T.Point{+x, +y, +z} = a
  T.Point{+u, +v, +w} = b
  point_from_parts(x, y, z, u, v, w, I.and3_sound(A.eq(x, u), A.eq(y, v), A.eq(z, w), same))

def point_into_bool(x: T.Rat, y: T.Rat, z: T.Rat, u: T.Rat, v: T.Rat, w: T.Rat,
    parts: R.SamePoint(T.Point{x, y, z}, T.Point{u, v, w})) ->
    {A.point_equal(T.Point{x, y, z}, T.Point{u, v, w}) == True{} : Bool}:
  (a, (b, c)) = parts
  I.and_intro(Bool.and(A.eq(x, u), A.eq(y, v)), A.eq(z, w),
    I.and_intro(A.eq(x, u), A.eq(y, v), P.eq_complete(x, u, a), P.eq_complete(y, v, b)),
    P.eq_complete(z, w, c))

def point_complete(a: T.Point, b: T.Point, same: R.SamePoint(a, b)) ->
    {A.point_equal(a, b) == True{} : Bool}:
  T.Point{x, y, z} = a
  T.Point{u, v, w} = b
  point_into_bool(x, y, z, u, v, w, same)

def point_equality(+a: T.Point, +b: T.Point) -> Q.ReflectBool(A.point_equal(a, b), R.SamePoint(a, b)):
  (yes => point_sound(a, b, yes), same => point_complete(a, b, same))
