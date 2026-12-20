import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_projection_reference.bend as P
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_support_law.bend as F
import ./proof_support_nat.bend as N
import ./proof_support_order.bend as O
import ./proof_support_projection.bend as J

def scale_one(n: R.SpecNumerator) -> {R.scale(n, 1n) == n : R.SpecNumerator}:
  R.SpecNum{p, q} = n
  O.numerator_eq(Nat.add(p, 0n), Nat.add(q, 0n), p, q, N.add_zero(p), N.add_zero(q))

def signed_to_same(z: T.Signed, +r: T.Rat, val: R.SignedValue(z, r)) -> R.Same(A.of_signed(z), r):
  T.Signed{p, n} = z
  %Equal.sym(R.SpecNumerator, R.scale(R.numerator(r), 1n), R.numerator(r), scale_one(R.numerator(r))) :
    R.balanced(R.cross_sums(R.scale(R.SpecNum{p, n}, R.denominator(r)), _))
  val

def two_projections(+z: T.Signed, +a: T.Rat, +b: T.Rat, l: R.SignedValue(z, a), r: R.SignedValue(z, b)) ->
    R.Same(a, b):
  O.same_trans(a, A.of_signed(z), b, O.same_sym(A.of_signed(z), a, signed_to_same(z, a, l)), signed_to_same(z, b, r))

def same_from_centres(f: T.FloorRow, +c: Nat, +q: Nat, a: T.Point, b: T.Point,
    left: P.Centre(f, c, q, a), right: P.Centre(f, c, q, b)) -> R.SamePoint(a, b):
  T.FloorRow{_, x, z, e} = f
  T.Point{ax, ay, az} = a
  T.Point{bx, by, bz} = b
  (lx, (ly, lz)) = left
  (rx, (ry, rz)) = right
  +span = Nat.add(c, c)
  (two_projections(P.scaled_offset(x, span, c), ax, bx, lx, rx),
   (two_projections(P.scaled_offset(e, q, 0n), ay, by, ly, ry),
    two_projections(P.scaled_offset(z, span, c), az, bz, lz, rz)))

def projected_coincidence(+p: T.RectPair, projected: F.ProjectionDuty(p)) ->
    Pair(R.SamePoint(S.first_centre(p), I.start(p)), R.SamePoint(S.last_centre(p), I.destination(p))):
  T.RectPair{_, a, b, +cp, +ep, _} = p
  ((sa, (ia, _)), (sb, (ib, _))) = projected
  (same_from_centres(a, 1n+cp, 1n+ep, S.first_centre(p), I.start(p), sa, ia),
   same_from_centres(b, 1n+cp, 1n+ep, S.last_centre(p), I.destination(p), sb, ib))

def centre_agreement(+p: T.RectPair) ->
    Pair(R.SamePoint(S.first_centre(p), I.start(p)), R.SamePoint(S.last_centre(p), I.destination(p))):
  projected_coincidence(p, J.authored_projection(p))

def first_centre_agrees(+p: T.RectPair) -> R.SamePoint(S.first_centre(p), I.start(p)):
  Pair.fst(R.SamePoint(S.first_centre(p), I.start(p)), R.SamePoint(S.last_centre(p), I.destination(p)), centre_agreement(p))

def last_centre_agrees(+p: T.RectPair) -> R.SamePoint(S.last_centre(p), I.destination(p)):
  Pair.snd(R.SamePoint(S.first_centre(p), I.start(p)), R.SamePoint(S.last_centre(p), I.destination(p)), centre_agreement(p))

def points_trans(a: T.Point, b: T.Point, c: T.Point, ab: R.SamePoint(a, b), bc: R.SamePoint(b, c)) -> R.SamePoint(a, c):
  T.Point{ax, ay, az} = a
  T.Point{bx, by, bz} = b
  T.Point{cx, cy, cz} = c
  (x, (y, z)) = ab
  (s, (t, u)) = bc
  (O.same_trans(ax, bx, cx, x, s), (O.same_trans(ay, by, cy, y, t), O.same_trans(az, bz, cz, z, u)))

def points_sym(a: T.Point, b: T.Point, ab: R.SamePoint(a, b)) -> R.SamePoint(b, a):
  T.Point{ax, ay, az} = a
  T.Point{bx, by, bz} = b
  (x, (y, z)) = ab
  (O.same_sym(ax, bx, x), (O.same_sym(ay, by, y), O.same_sym(az, bz, z)))
