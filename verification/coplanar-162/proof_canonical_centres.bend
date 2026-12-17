import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_projection_reference.bend as M
import ./statements/coplanar_support_law.bend as L
import ./proof_support_nat.bend as N
import ./proof_support_order.bend as O
import ./proof_support_point.bend as J
import ./proof_canonical_route.bend as C

def copies_true(b: Bool, yes: {b == True{} : Bool}) ->
    Pair({b == True{} : Bool}, {b == True{} : Bool}):
  match b:
    case True{}:
      ({==}, {==})
    case False{}:
      Empty.absurd(Pair({False{} == True{} : Bool}, {False{} == True{} : Bool}), N.false_not_true(yes))

def copies_same_point(+a: T.Point, +b: T.Point,
    truth: Pair({A.point_equal(a, b) == True{} : Bool}, {A.point_equal(a, b) == True{} : Bool})) ->
    Pair(R.SamePoint(a, b), R.SamePoint(a, b)):
  (first, last) = truth
  (J.point_sound(a, b, first), J.point_sound(a, b, last))

def copy_point(+a: T.Point, +b: T.Point, same: R.SamePoint(a, b)) ->
    Pair(R.SamePoint(a, b), R.SamePoint(a, b)):
  copies_same_point(a, b, copies_true(A.point_equal(a, b), J.point_complete(a, b, same)))

def point_swap(a: T.Point, b: T.Point, same: R.SamePoint(a, b)) -> R.SamePoint(b, a):
  T.Point{x, y, z} = a
  T.Point{u, v, w} = b
  (ex, (ey, ez)) = same
  (O.same_sym(x, u, ex), (O.same_sym(y, v, ey), O.same_sym(z, w, ez)))

def point_chain(a: T.Point, b: T.Point, c: T.Point,
    ab: R.SamePoint(a, b), bc: R.SamePoint(b, c)) -> R.SamePoint(a, c):
  T.Point{x, y, z} = a
  T.Point{+u, +v, +w} = b
  T.Point{p, q, r} = c
  (ex, (ey, ez)) = ab
  (fx, (fy, fz)) = bc
  (O.same_trans(x, u, p, ex, fx), (O.same_trans(y, v, q, ey, fy), O.same_trans(z, w, r, ez, fz)))

def compare_into(+x: T.Point, +a: T.Point, +b: T.Point, same: R.SamePoint(a, b),
    yes: {A.point_equal(x, a) == True{} : Bool}) -> {A.point_equal(x, b) == True{} : Bool}:
  J.point_complete(x, b, point_chain(x, a, b, J.point_sound(x, a, yes), same))

def compare_with_copies(+x: T.Point, +a: T.Point, +b: T.Point,
    copies: Pair(R.SamePoint(a, b), R.SamePoint(a, b))) ->
    {A.point_equal(x, a) == A.point_equal(x, b) : Bool}:
  (ab, back) = copies
  C.bool_iff(A.point_equal(x, a), A.point_equal(x, b),
    yes => compare_into(x, a, b, ab, yes),
    yes => compare_into(x, b, a, point_swap(a, b, back), yes))

def compare_replace(x: T.Point, +a: T.Point, +b: T.Point, same: R.SamePoint(a, b)) ->
    {A.point_equal(x, a) == A.point_equal(x, b) : Bool}:
  compare_with_copies(x, a, b, copy_point(a, b, same))

def scale_at_one(w: R.SpecNumerator) -> {R.scale(w, 1n) == w : R.SpecNumerator}:
  R.SpecNum{+p, +n} = w
  %Equal.sym(Nat, Nat.add(p, 0n), p, N.add_zero(p)) : {R.SpecNum{_, Nat.add(n, 0n)} == R.SpecNum{p, n} : R.SpecNumerator}
  %Equal.sym(Nat, Nat.add(n, 0n), n, N.add_zero(n)) : {R.SpecNum{p, _} == R.SpecNum{p, n} : R.SpecNumerator}
  {==}

def value_as_same(z: T.Signed, +r: T.Rat, value: R.SignedValue(z, r)) ->
    R.Same(A.of_signed(z), r):
  T.Signed{p, n} = z
  %Equal.sym(R.SpecNumerator, R.scale(R.numerator(r), 1n), R.numerator(r), scale_at_one(R.numerator(r))) :
    R.balanced(R.cross_sums(R.scale(R.SpecNum{p, n}, R.denominator(r)), _))
  value

def same_value(+z: T.Signed, +a: T.Rat, +b: T.Rat, first: R.SignedValue(z, a), second: R.SignedValue(z, b)) ->
    R.Same(a, b):
  +formal = A.of_signed(z)
  O.same_trans(a, formal, b, O.same_sym(formal, a, value_as_same(z, a, first)), value_as_same(z, b, second))

def x_coord(a: T.Point) -> T.Rat:
  T.Point{x, _, _} = a
  x

def y_coord(a: T.Point) -> T.Rat:
  T.Point{_, y, _} = a
  y

def z_coord(a: T.Point) -> T.Rat:
  T.Point{_, _, z} = a
  z

def common_point(+x: T.Signed, +y: T.Signed, +z: T.Signed, a: T.Point, b: T.Point,
    first: Pair(R.SignedValue(x, x_coord(a)), Pair(R.SignedValue(y, y_coord(a)), R.SignedValue(z, z_coord(a)))),
    second: Pair(R.SignedValue(x, x_coord(b)), Pair(R.SignedValue(y, y_coord(b)), R.SignedValue(z, z_coord(b))))) ->
    R.SamePoint(a, b):
  T.Point{ax, ay, az} = a
  T.Point{bx, by, bz} = b
  (fx, (fy, fz)) = first
  (sx, (sy, sz)) = second
  (same_value(x, ax, bx, fx, sx), (same_value(y, ay, by, fy, sy), same_value(z, az, bz, fz, sz)))

def same_projected_centre(f: T.FloorRow, +c: Nat, q: Nat, a: T.Point, b: T.Point,
    fa: M.Centre(f, c, q, a), fb: M.Centre(f, c, q, b)) -> R.SamePoint(a, b):
  T.FloorRow{_, x, z, e} = f
  T.Point{_, _, _} = a
  T.Point{_, _, _} = b
  +span = Nat.add(c, c)
  common_point(M.scaled_offset(x, span, c), M.scaled_offset(e, q, 0n),
    M.scaled_offset(z, span, c), a, b, fa, fb)

def from_floor_projection(+f: T.FloorRow, +c: Nat, +q: Nat, a: T.Point, b: T.Point,
    proof: L.FloorProjectionDuty(f, c, q, a, b)) -> R.SamePoint(a, b):
  (pa, (pb, _)) = proof
  same_projected_centre(f, c, q, a, b, pa, pb)

def centres_from_projection(+p: T.RectPair, proof: L.ProjectionDuty(p)) ->
    Pair(R.SamePoint(S.first_centre(p), I.start(p)), R.SamePoint(S.last_centre(p), I.destination(p))):
  T.RectPair{_, a, b, +c, +q, _} = p
  (fa, fb) = proof
  (from_floor_projection(a, 1n+c, 1n+q, S.first_centre(p), I.start(p), fa),
   from_floor_projection(b, 1n+c, 1n+q, S.last_centre(p), I.destination(p), fb))

def routes_from_centres(+p: T.RectPair, r: T.Route,
    both: Pair(R.SamePoint(S.first_centre(p), I.start(p)), R.SamePoint(S.last_centre(p), I.destination(p)))) ->
    {S.route_ok(p, r) == I.route_matches(p, r) : Bool}:
  (first, last) = both
  C.route_checks(p, r,
    x => compare_replace(x, S.first_centre(p), I.start(p), first),
    x => compare_replace(x, S.last_centre(p), I.destination(p), last))
