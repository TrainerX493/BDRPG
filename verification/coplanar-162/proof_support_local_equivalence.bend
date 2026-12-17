import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_support_law.bend as F
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as O
import ./proof_support_closed_rectangle.bend as C
import ./proof_support_inset_box.bend as J
import ./proof_support_semantic_square.bend as Q
import ./proof_support_bounds_transport.bend as B
import ./proof_support_seam_axes.bend as X
import ./proof_support_authored_union.bend as U
import ./proof_support_route_lifting.bend as L

def width_pad(p: T.RectPair) -> T.Rat:
  T.RectPair{_, _, _, cp, _, wp} = p
  A.nat(Nat.sub(cp, wp))

def inset_height(a: T.Point, b: T.Point, pad: T.Rat, p: T.Point, values: B.Meaning(I.inset_bounds(a, b, pad), p)) ->
    R.Same(J.height_of(a), J.height_of(p)):
  T.Point{_, _, _} = a
  T.Point{_, _, _} = b
  T.Point{_, _, _} = p
  (y, _) = values
  y

def center_height(+p: T.RectPair, +x: T.Point, yes: {I.in_bounds(I.bounds(p), x) == True{} : Bool}) ->
    R.Same(J.height_of(I.start(p)), J.height_of(x)):
  T.RectPair{_, _, _, _, _, _} = p
  inset_height(I.start(p), I.destination(p), width_pad(p), x, B.bounds_sound(I.bounds(p), x, yes))

def plane_complete(a: T.Point, x: T.Point, same: R.Same(J.height_of(a), J.height_of(x))) ->
    {S.same_height(a, x) == True{} : Bool}:
  T.Point{_, +ay, _} = a
  T.Point{_, +xy, _} = x
  P.eq_complete(xy, ay, O.same_sym(ay, xy, same))

def bounds_plane(+p: T.RectPair, +x: T.Point, yes: {I.in_bounds(I.bounds(p), x) == True{} : Bool}) ->
    {S.on_plane(p, x) == True{} : Bool}:
  plane_complete(S.first_centre(p), x, O.same_trans(J.height_of(S.first_centre(p)), J.height_of(I.start(p)), J.height_of(x),
    J.same_height_known(p), center_height(p, x, yes)))

def to_square_parts(+p: T.RectPair, +x: T.Point, fits: {S.body_fits(p) == True{} : Bool},
    neighbor: {S.adjacent_pair(p) == True{} : Bool}, pass: X.Twice(I.in_bounds(I.bounds(p), x))) ->
    F.SquareOnUnion(p, x):
  (up, across) = pass
  Q.square_coverage_forward(p, x, J.pair_outer(p), U.box_to_authored(p, neighbor), bounds_plane(p, x, up),
    C.inset_to_box(J.pair_outer(p), Q.body_centre(x, Q.square_width(p)), J.bounds_axes(p, x, fits, across)))

def square_from_bounds(+p: T.RectPair, fits: {S.body_fits(p) == True{} : Bool},
    neighbor: {S.adjacent_pair(p) == True{} : Bool}) -> L.SquareFromBounds(p, I.bounds(p)):
  +x => proof => to_square_parts(p, x, fits, neighbor, X.two_flags(I.in_bounds(I.bounds(p), x), proof))

def from_square_parts(+p: T.RectPair, +x: T.Point, fits: {S.body_fits(p) == True{} : Bool},
    parts: Pair({S.on_plane(p, x) == True{} : Bool}, C.WholeInBox(J.pair_outer(p), Q.body_centre(x, Q.square_width(p))))) ->
    {I.in_bounds(I.bounds(p), x) == True{} : Bool}:
  (plane, box) = parts
  J.bounds_from_axes(p, x, fits, C.box_to_inset(J.pair_outer(p), Q.body_centre(x, Q.square_width(p)), box), plane)

def bounds_from_square(+p: T.RectPair, fits: {S.body_fits(p) == True{} : Bool},
    neighbor: {S.adjacent_pair(p) == True{} : Bool}) -> L.BoundsFromSquare(p, I.bounds(p)):
  +x => footprint => from_square_parts(p, x, fits,
    Q.square_coverage_backward(p, x, J.pair_outer(p), U.authored_to_box(p, neighbor), footprint))

