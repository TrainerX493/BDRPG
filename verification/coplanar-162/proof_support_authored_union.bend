import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./proof_support_identity.bend as H
import ./proof_support_semantic_square.bend as Q
import ./proof_support_closed_rectangle.bend as C
import ./proof_support_bounds_transport.bend as B
import ./proof_support_inset_box.bend as J
import ./proof_support_seam_axes.bend as X
import ./proof_support_seam_ranges.bend as P
import ./proof_canonical_pair_basis.bend as E

def x_axis(p: T.RectPair) -> X.Axis:
  T.RectPair{_, T.FloorRow{_, a, _, _}, T.FloorRow{_, b, _, _}, cp, _, _} = p
  X.Axis{a, b, cp}

def z_axis(p: T.RectPair) -> X.Axis:
  T.RectPair{_, T.FloorRow{_, _, a, _}, T.FloorRow{_, _, b, _}, cp, _, _} = p
  X.Axis{a, b, cp}

def Floors(-p: T.RectPair, -x: T.Rat, -z: T.Rat) -> Type:
  Or({S.first_has(p, x, z) == True{} : Bool}, {S.last_has(p, x, z) == True{} : Bool})

def RectangleHit(r: S.Rectangle, x: T.Rat, z: T.Rat) -> Type:
  S.Rectangle{lo, hi, back, front} = r
  C.At(lo, hi, back, front, x, z)

def consume_flags(lo: T.Rat, hi: T.Rat, back: T.Rat, front: T.Rat, x: T.Rat, z: T.Rat,
    ea: Pair({S.between(lo, x, hi) == True{} : Bool}, {S.between(back, z, front) == True{} : Bool})) -> C.At(lo, hi, back, front, x, z):
  (xr, zr) = ea
  (Q.between_sound(lo, x, hi, xr), Q.between_sound(back, z, front, zr))

def inspect_bounds(r: S.Rectangle, +x: T.Rat, +z: T.Rat, yes: {S.contains(r, x, z) == True{} : Bool}) ->
    RectangleHit(r, x, z):
  S.Rectangle{+lo, +hi, +back, +front} = r
  consume_flags(lo, hi, back, front, x, z,
    H.and_sound(S.between(lo, x, hi), S.between(back, z, front), yes))

def flags_from_ranges(r: S.Rectangle, +x: T.Rat, +z: T.Rat, yes: RectangleHit(r, x, z)) ->
    {S.contains(r, x, z) == True{} : Bool}:
  S.Rectangle{+lo, +hi, +back, +front} = r
  (rx, rz) = yes
  H.and_intro(S.between(lo, x, hi), S.between(back, z, front),
    Q.between_complete(lo, x, hi, rx), Q.between_complete(back, z, front, rz))

def authored_to_ranges(+p: T.RectPair, +x: T.Rat, +z: T.Rat, hit: Floors(p, x, z)) ->
    P.AuthoredBoth(x_axis(p), z_axis(p), x, z):
  T.RectPair{_, T.FloorRow{a, ax, az, ae}, T.FloorRow{b, bx, bz, be}, cp, _, _} = p
  match hit:
    case Inl{proof}:
      Inl{inspect_bounds(S.rectangle(Nat.add(cp, 1n), T.FloorRow{a, ax, az, ae}), x, z, proof)}
    case Inr{proof}:
      Inr{inspect_bounds(S.rectangle(Nat.add(cp, 1n), T.FloorRow{b, bx, bz, be}), x, z, proof)}

def ranges_to_authored(+p: T.RectPair, +x: T.Rat, +z: T.Rat, hit: P.AuthoredBoth(x_axis(p), z_axis(p), x, z)) ->
    Floors(p, x, z):
  T.RectPair{_, T.FloorRow{a, ax, az, ae}, T.FloorRow{b, bx, bz, be}, cp, _, _} = p
  match hit:
    case Inl{proof}:
      Inl{flags_from_ranges(S.rectangle(Nat.add(cp, 1n), T.FloorRow{a, ax, az, ae}), x, z, proof)}
    case Inr{proof}:
      Inr{flags_from_ranges(S.rectangle(Nat.add(cp, 1n), T.FloorRow{b, bx, bz, be}), x, z, proof)}

def merged_from_outer(p: T.RectPair, -x: T.Rat, -z: T.Rat, covered: Q.IntervalHit(J.pair_outer(p), x, z)) ->
    P.MergedBoth(x_axis(p), z_axis(p), x, z):
  T.RectPair{_, T.FloorRow{_, _, _, _}, T.FloorRow{_, _, _, _}, _, _, _} = p
  covered

def outer_from_merged(p: T.RectPair, -x: T.Rat, -z: T.Rat, covered: P.MergedBoth(x_axis(p), z_axis(p), x, z)) ->
    Q.IntervalHit(J.pair_outer(p), x, z):
  T.RectPair{_, T.FloorRow{_, _, _, _}, T.FloorRow{_, _, _, _}, _, _, _} = p
  covered

def Orientation(ax: X.Axis, az: X.Axis) -> Type:
  X.Axis{a, b, _} = ax
  X.Axis{c, d, _} = az
  E.Cross(a, b, c, d)

def orient_of(p: T.RectPair, coords: E.Coordinates(p)) -> Orientation(x_axis(p), z_axis(p)):
  T.RectPair{_, T.FloorRow{_, _, _, _}, T.FloorRow{_, _, _, _}, _, _, _} = p
  (_, (_, direction)) = coords
  direction

def split_transposed(+ax: X.Axis, +az: X.Axis, +x: T.Rat, +z: T.Rat, split: P.Split(az, z), flat: X.Parallel(ax),
    hit: P.MergedBoth(ax, az, x, z)) -> P.AuthoredBoth(ax, az, x, z):
  P.swap_authored(az, ax, z, x, P.split_both(az, ax, z, x, split, flat, P.swap_merged(ax, az, x, z, hit)))

def join_transposed(+ax: X.Axis, +az: X.Axis, +x: T.Rat, +z: T.Rat, join: P.Join(az, z), flat: X.Parallel(ax),
    hit: P.AuthoredBoth(ax, az, x, z)) -> P.MergedBoth(ax, az, x, z):
  P.swap_merged(az, ax, z, x, P.join_both(az, ax, z, x, join, flat, P.swap_authored(ax, az, x, z, hit)))

def split_all(+ax: X.Axis, +az: X.Axis, +x: T.Rat, +z: T.Rat, how: Orientation(ax, az), hit: P.MergedBoth(ax, az, x, z)) ->
    P.AuthoredBoth(ax, az, x, z):
  X.Axis{+a, +b, +cx} = ax
  X.Axis{+c, +d, +cz} = az
  match how:
    case Inl{(step, flat)}:
      P.split_both(ax, az, x, z, P.split_asc(ax, x, X.ascending(a, b, cx, step)), X.parallel(c, d, cz, flat), hit)
    case Inr{Inl{(step, flat)}}:
      P.split_both(ax, az, x, z, P.split_desc(ax, x, X.descending(a, b, cx, step)), X.parallel(c, d, cz, flat), hit)
    case Inr{Inr{Inl{(flat, step)}}}:
      split_transposed(ax, az, x, z, P.split_asc(az, z, X.ascending(c, d, cz, step)), X.parallel(a, b, cx, flat), hit)
    case Inr{Inr{Inr{(flat, step)}}}:
      split_transposed(ax, az, x, z, P.split_desc(az, z, X.descending(c, d, cz, step)), X.parallel(a, b, cx, flat), hit)

def join_all(+ax: X.Axis, +az: X.Axis, +x: T.Rat, +z: T.Rat, how: Orientation(ax, az), hit: P.AuthoredBoth(ax, az, x, z)) ->
    P.MergedBoth(ax, az, x, z):
  X.Axis{+a, +b, +cx} = ax
  X.Axis{+c, +d, +cz} = az
  match how:
    case Inl{(step, flat)}:
      P.join_both(ax, az, x, z, P.join_asc(ax, x, X.ascending(a, b, cx, step)), X.parallel(c, d, cz, flat), hit)
    case Inr{Inl{(step, flat)}}:
      P.join_both(ax, az, x, z, P.join_desc(ax, x, X.descending(a, b, cx, step)), X.parallel(c, d, cz, flat), hit)
    case Inr{Inr{Inl{(flat, step)}}}:
      join_transposed(ax, az, x, z, P.join_asc(az, z, X.ascending(c, d, cz, step)), X.parallel(a, b, cx, flat), hit)
    case Inr{Inr{Inr{(flat, step)}}}:
      join_transposed(ax, az, x, z, P.join_desc(az, z, X.descending(c, d, cz, step)), X.parallel(a, b, cx, flat), hit)

def box_to_authored(+p: T.RectPair, valid: {S.adjacent_pair(p) == True{} : Bool}) -> Q.CoverBoxToUnion(p, J.pair_outer(p)):
  +x => +z => hit => ranges_to_authored(p, x, z, split_all(x_axis(p), z_axis(p), x, z,
    orient_of(p, E.coords_from_adjacent(p, valid)), merged_from_outer(p, x, z, hit)))

def authored_to_box(+p: T.RectPair, valid: {S.adjacent_pair(p) == True{} : Bool}) -> Q.CoverUnionToBox(p, J.pair_outer(p)):
  +x => +z => hit => outer_from_merged(p, x, z, join_all(x_axis(p), z_axis(p), x, z,
    orient_of(p, E.coords_from_adjacent(p, valid)), authored_to_ranges(p, x, z, hit)))

