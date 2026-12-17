import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_semantics.bend as S
import ./proof_support_nat.bend as N
import ./proof_support_order.bend as O
import ./proof_support_primitives.bend as P
import ./proof_support_closed_rectangle.bend as C
import ./proof_support_bounds_transport.bend as B
import ./proof_support_semantic_square.bend as Q
import ./proof_support_inset_identity.bend as X
import ./proof_support_center_agreement.bend as J

def low_edge(lo: T.Rat, hi: T.Rat, c: Nat) -> T.Rat:
  A.minus(A.minimum(lo, hi), A.nat(c))

def high_edge(lo: T.Rat, hi: T.Rat, c: Nat) -> T.Rat:
  A.plus(A.maximum(lo, hi), A.nat(c))

def outer_from_centres(a: T.Point, b: T.Point, +width: Nat) -> C.SupportBox:
  T.Point{+ax, _, +az} = a
  T.Point{+bx, _, +bz} = b
  C.SupportBox{low_edge(ax, bx, width), high_edge(ax, bx, width), low_edge(az, bz, width), high_edge(az, bz, width)}

def pair_outer(+p: T.RectPair) -> C.SupportBox:
  T.RectPair{_, _, _, cp, _, _} = p
  outer_from_centres(I.start(p), I.destination(p), Nat.add(cp, 1n))

def replace_lower_hi(+old: T.Rat, +fresh: T.Rat, +x: T.Rat, eq: R.Same(old, fresh), bound: R.AtMost(old,x)) ->
    R.AtMost(fresh, x):
  O.le_trans(fresh, old, x, Pair.snd(R.AtMost(old, fresh), R.AtMost(fresh, old), O.same_orders(old, fresh, eq)), bound)

def replace_upper_hi(+old: T.Rat, +fresh: T.Rat, +x: T.Rat, eq: R.Same(old, fresh), bound: R.AtMost(x, old)) ->
    R.AtMost(x, fresh):
  O.le_trans(x, old, fresh, bound, Pair.fst(R.AtMost(old, fresh), R.AtMost(fresh, old), O.same_orders(old, fresh, eq)))

def replace_range(a: T.Rat, b: T.Rat, +x: T.Rat, c: T.Rat, d: T.Rat,
    left: R.Same(a, c), right: R.Same(b, d), before: B.Range(a, x, b)) -> B.Range(c, x, d):
  (lo, hi) = before
  (replace_lower_hi(a, c, x, left, lo), replace_upper_hi(b, d, x, right, hi))

def SplitWidth(-pad: Nat, -w: Nat, -c: Nat) -> Type:
  {Nat.add(pad, w) == c : Nat}

def split_twice(-pad: Nat, -w: Nat, -c: Nat, split: SplitWidth(pad, w, c)) ->
    Pair(SplitWidth(pad, w, c), SplitWidth(pad, w, c)):
  %split : Pair(SplitWidth(pad, w, _), SplitWidth(pad, w, _))
  ({==}, {==})

def axis_to_inset(+a: T.Rat, +b: T.Rat, x: T.Rat, +pad: Nat, +w: Nat, +cell: Nat,
    splits: Pair(SplitWidth(pad, w, cell), SplitWidth(pad, w, cell)),
    before: B.Range(A.minus(A.minimum(a, b), A.nat(pad)), x, A.plus(A.maximum(a, b), A.nat(pad)))) ->
    C.Inset(low_edge(a, b, cell), high_edge(a, b, cell), x, w):
  (l, h) = splits
  replace_range(A.minus(A.minimum(a, b), A.nat(pad)), A.plus(A.maximum(a, b), A.nat(pad)), x,
    A.plus(low_edge(a, b, cell), A.nat(w)), A.minus(high_edge(a, b, cell), A.nat(w)),
    X.inset_lower(A.minimum(a, b), pad, w, cell, l), X.inset_upper(A.maximum(a, b), pad, w, cell, h), before)

def axis_from_inset(+a: T.Rat, +b: T.Rat, x: T.Rat, +pad: Nat, +w: Nat, +cell: Nat,
    splits: Pair(SplitWidth(pad, w, cell), SplitWidth(pad, w, cell)),
    before: C.Inset(low_edge(a, b, cell), high_edge(a, b, cell), x, w)) ->
    B.Range(A.minus(A.minimum(a, b), A.nat(pad)), x, A.plus(A.maximum(a, b), A.nat(pad))):
  (l, h) = splits
  a0 = A.minus(A.minimum(a, b), A.nat(pad))
  a1 = A.plus(A.maximum(a, b), A.nat(pad))
  b0 = A.plus(low_edge(a, b, cell), A.nat(w))
  b1 = A.minus(high_edge(a, b, cell), A.nat(w))
  replace_range(A.plus(low_edge(a, b, cell), A.nat(w)), A.minus(high_edge(a, b, cell), A.nat(w)), x,
    A.minus(A.minimum(a, b), A.nat(pad)), A.plus(A.maximum(a, b), A.nat(pad)),
    O.same_sym(a0, b0, X.inset_lower(A.minimum(a, b), pad, w, cell, l)),
    O.same_sym(a1, b1, X.inset_upper(A.maximum(a, b), pad, w, cell, h)), before)

def height_of(a: T.Point) -> T.Rat:
  T.Point{_, ay, _} = a
  ay

def get_y_same(a: T.Point, b: T.Point, data: R.SamePoint(a, b)) -> R.Same(height_of(a), height_of(b)):
  T.Point{_, _, _} = a
  T.Point{_, _, _} = b
  (_, (y, _)) = data
  y

def same_height_known(+p: T.RectPair) -> R.Same(height_of(S.first_centre(p)), height_of(I.start(p))):
  get_y_same(S.first_centre(p), I.start(p), J.first_centre_agrees(p))

def meaning_to_axes(a: T.Point, b: T.Point, pt: T.Point, +pad: Nat, +w: Nat, +cell: Nat,
    splits: Pair(SplitWidth(pad, w, cell), SplitWidth(pad, w, cell)),
    hxy: B.Meaning(I.inset_bounds(a, b, A.nat(pad)), pt)) -> C.InsetBoth(outer_from_centres(a, b, cell), Q.body_centre(pt, w)):
  T.Point{ax, _, az} = a
  T.Point{bx, _, bz} = b
  T.Point{x, _, z} = pt
  (sx, sz) = splits
  (_, (xrange, zrange)) = hxy
  (axis_to_inset(ax, bx, x, pad, w, cell, split_twice(pad, w, cell, sx), xrange),
   axis_to_inset(az, bz, z, pad, w, cell, split_twice(pad, w, cell, sz), zrange))

def bounds_axes(+p: T.RectPair, +x: T.Point, fits: {S.body_fits(p) == True{} : Bool},
    in_bounds: {I.in_bounds(I.bounds(p), x) == True{} : Bool}) ->
    C.InsetBoth(pair_outer(p), Q.body_centre(x, Q.square_width(p))):
  T.RectPair{_, _, _, +cp, _, +wp} = p
  +pad = Nat.sub(cp, wp)
  +w = Nat.add(wp, 1n)
  +cell = Nat.add(cp, 1n)
  meaning_to_axes(I.start(p), I.destination(p), x, pad, w, cell, split_twice(pad, w, cell, X.pad_plus_width(cp, wp, fits)),
    B.bounds_sound(I.bounds(p), x, in_bounds))

def plane_as_same(a: T.Point, b: T.Point, plane: {S.same_height(a, b) == True{} : Bool}) ->
    R.Same(height_of(a), height_of(b)):
  T.Point{_, +ay, _} = a
  T.Point{_, +by, _} = b
  O.same_sym(by, ay, P.eq_sound(by, ay, plane))

def plane_into_box(+p: T.RectPair, +x: T.Point, plane: {S.on_plane(p, x) == True{} : Bool}) -> R.Same(height_of(I.start(p)), height_of(x)):
  O.same_trans(height_of(I.start(p)), height_of(S.first_centre(p)), height_of(x),
    O.same_sym(height_of(S.first_centre(p)), height_of(I.start(p)), same_height_known(p)),
    plane_as_same(S.first_centre(p), x, plane))

def meaning_from_axes(a: T.Point, b: T.Point, pt: T.Point, +pad: Nat, +w: Nat, +cell: Nat,
    splits: Pair(SplitWidth(pad, w, cell), SplitWidth(pad, w, cell)),
    horizontal: C.InsetBoth(outer_from_centres(a, b, cell), Q.body_centre(pt, w)),
    y: R.Same(height_of(a), height_of(pt))) -> B.Meaning(I.inset_bounds(a, b, A.nat(pad)), pt):
  T.Point{ax, _, az} = a
  T.Point{bx, _, bz} = b
  T.Point{x, _, z} = pt
  (sx, sz) = splits
  (rx, rz) = horizontal
  (y, (axis_from_inset(ax, bx, x, pad, w, cell, split_twice(pad, w, cell, sx), rx),
       axis_from_inset(az, bz, z, pad, w, cell, split_twice(pad, w, cell, sz), rz)))

def bounds_from_axes(+p: T.RectPair, +x: T.Point, fits: {S.body_fits(p) == True{} : Bool},
    axes: C.InsetBoth(pair_outer(p), Q.body_centre(x, Q.square_width(p))),
    plane: {S.on_plane(p, x) == True{} : Bool}) -> {I.in_bounds(I.bounds(p), x) == True{} : Bool}:
  T.RectPair{_, _, _, +cp, _, +wp} = p
  +pad = Nat.sub(cp, wp)
  +w = Nat.add(wp, 1n)
  +cell = Nat.add(cp, 1n)
  B.bounds_complete(I.bounds(p), x, meaning_from_axes(I.start(p), I.destination(p), x, pad, w, cell,
    split_twice(pad, w, cell, X.pad_plus_width(cp, wp, fits)), axes, plane_into_box(p, x, plane)))
