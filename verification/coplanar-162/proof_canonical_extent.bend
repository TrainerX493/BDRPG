import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_order.bend as H
import ./proof_canonical_scan.bend as V
import ./proof_canonical_orientation.bend as A
import ./proof_canonical_centres.bend as M

def last_along(xs: List<&2, T.Point>, +axis: O.Axis, prior: T.Rat) -> T.Rat:
  match xs:
    case Nil{}:
      prior
    case Con{p, tail}:
      last_along(tail, axis, O.along(axis, p))

def Enclosed(xs: List<&2, T.Point>, +axis: O.Axis, +up: Bool, +h: T.Rat, +other: T.Rat,
    +start: T.Rat, +end: T.Rat) -> Type:
  match xs:
    case Nil{}:
      Unit
    case Con{+p, tail}:
      T.Point{_, y, _} = p
      +x = O.along(axis, p)
      Pair(R.Same(y, h), Pair(R.Same(O.across(axis, p), other),
        Pair(V.Direction(start, x, up), Pair(V.Direction(x, end, up),
          Enclosed(tail, axis, up, h, other, start, end)))))

def Extent(+xs: List<&2, T.Point>, +axis: O.Axis, +up: Bool, h: T.Rat, other: T.Rat, +prior: T.Rat) -> Type:
  +end = last_along(xs, axis, prior)
  Pair(V.Direction(prior, end, up), Enclosed(xs, axis, up, h, other, prior, end))

def through(up: Bool, a: T.Rat, b: T.Rat, c: T.Rat,
    ab: V.Direction(a, b, up), bc: V.Direction(b, c, up)) -> V.Direction(a, c, up):
  match up:
    case True{}:
      H.le_trans(a, b, c, ab, bc)
    case False{}:
      H.le_trans(c, b, a, bc, ab)

def copy_direction_parts(+up: Bool, +a: T.Rat, +b: T.Rat,
    bits: Pair({O.directed(up, a, b) == True{} : Bool}, {O.directed(up, a, b) == True{} : Bool})) ->
    Pair(V.Direction(a, b, up), V.Direction(a, b, up)):
  (u, v) = bits
  (V.direction_sound(up, a, b, u), V.direction_sound(up, a, b, v))

def copy_direction(+up: Bool, +a: T.Rat, +b: T.Rat, order: V.Direction(a, b, up)) ->
    Pair(V.Direction(a, b, up), V.Direction(a, b, up)):
  copy_direction_parts(up, a, b, M.copies_true(O.directed(up, a, b), V.direction_complete(up, a, b, order)))

def extend_lower_rest(+a: T.Rat, +b: T.Rat, +x: T.Rat, +end: T.Rat, +up: Bool,
    -Hh: Type, -Oo: Type, -Old: Type, -New: Type,
    pair: Pair(V.Direction(a, b, up), V.Direction(a, b, up)),
    current: Pair(Hh, Pair(Oo, Pair(V.Direction(b, x, up), Pair(V.Direction(x, end, up), Old)))),
    recurse: V.Direction(a, b, up) -> Old -> New) ->
    Pair(Hh, Pair(Oo, Pair(V.Direction(a, x, up), Pair(V.Direction(x, end, up), New)))):
  (here, later) = pair
  (height, (other, (lo, (hi, rest)))) = current
  (height, (other, (through(up, a, b, x, here, lo), (hi, recurse(later, rest)))))

def extend_lower(xs: List<&2, T.Point>, +axis: O.Axis, +up: Bool, +h: T.Rat, +other: T.Rat,
    +a: T.Rat, +b: T.Rat, +end: T.Rat, advance: V.Direction(a, b, up),
    bounded: Enclosed(xs, axis, up, h, other, b, end)) ->
    Enclosed(xs, axis, up, h, other, a, end):
  match xs:
    case Nil{}:
      Unit{}
    case Con{+p, +rest}:
      T.Point{_, y, _} = p
      extend_lower_rest(a, b, O.along(axis, p), end, up, R.Same(y, h), R.Same(O.across(axis, p), other),
        Enclosed(rest, axis, up, h, other, b, end), Enclosed(rest, axis, up, h, other, a, end),
        copy_direction(up, a, b, advance), bounded,
        advance_rest => old => extend_lower(rest, axis, up, h, other, a, b, end, advance_rest, old))

def three_parts(-a: T.Rat, -b: T.Rat, -up: Bool,
    first: V.Direction(a, b, up), rest: Pair(V.Direction(a, b, up), V.Direction(a, b, up))) ->
    Pair(V.Direction(a, b, up), Pair(V.Direction(a, b, up), V.Direction(a, b, up))):
  (second, third) = rest
  (first, (second, third))

def copies_from_two(+a: T.Rat, +b: T.Rat, +up: Bool,
    pair: Pair(V.Direction(a, b, up), V.Direction(a, b, up))) ->
    Pair(V.Direction(a, b, up), Pair(V.Direction(a, b, up), V.Direction(a, b, up))):
  (first, next) = pair
  three_parts(a, b, up, first, copy_direction(up, a, b, next))

def finish_extent(+rest: List<&2, T.Point>, +axis: O.Axis, +up: Bool, +h: T.Rat, +other: T.Rat,
    +prior: T.Rat, +next: T.Rat, +end: T.Rat, -Hh: Type, -Oo: Type, height: Hh, cross: Oo,
    before: Pair(V.Direction(prior, next, up), Pair(V.Direction(prior, next, up), V.Direction(prior, next, up))),
    after: Pair(V.Direction(next, end, up), V.Direction(next, end, up)),
    rest_bounds: Enclosed(rest, axis, up, h, other, next, end)) ->
    Pair(V.Direction(prior, end, up),
      Pair(Hh, Pair(Oo, Pair(V.Direction(prior, next, up), Pair(V.Direction(next, end, up),
        Enclosed(rest, axis, up, h, other, prior, end)))))):
  (connect, (lower, advance)) = before
  (finish, upper) = after
  (through(up, prior, next, end, connect, finish),
   (height, (cross, (lower, (upper, extend_lower(rest, axis, up, h, other, prior, next, end, advance, rest_bounds))))))

def assemble_extent(+rest: List<&2, T.Point>, +axis: O.Axis, +up: Bool, +h: T.Rat, +other: T.Rat,
    +prior: T.Rat, +next: T.Rat, -Hh: Type, -Oo: Type, height: Hh, cross: Oo,
    edge: V.Direction(prior, next, up), tail: Extent(rest, axis, up, h, other, next)) ->
    Pair(V.Direction(prior, last_along(rest, axis, next), up),
      Pair(Hh, Pair(Oo, Pair(V.Direction(prior, next, up), Pair(V.Direction(next, last_along(rest, axis, next), up),
        Enclosed(rest, axis, up, h, other, prior, last_along(rest, axis, next))))))):
  (toward_end, suffix) = tail
  +end = last_along(rest, axis, next)
  finish_extent(rest, axis, up, h, other, prior, next, end, Hh, Oo, height, cross,
    copies_from_two(prior, next, up, copy_direction(up, prior, next, edge)),
    copy_direction(up, next, end, toward_end), suffix)

def feed_extent(+rest: List<&2, T.Point>, +axis: O.Axis, +up: Bool, +h: T.Rat, +other: T.Rat,
    +prior: T.Rat, +next: T.Rat, -Hh: Type, -Oo: Type,
    chain: Pair(Hh, Pair(Oo, Pair(V.Direction(prior, next, up), V.Chain(rest, axis, up, h, other, next)))),
    recurse: V.Chain(rest, axis, up, h, other, next) -> Extent(rest, axis, up, h, other, next)) ->
    Pair(V.Direction(prior, last_along(rest, axis, next), up),
      Pair(Hh, Pair(Oo, Pair(V.Direction(prior, next, up), Pair(V.Direction(next, last_along(rest, axis, next), up),
        Enclosed(rest, axis, up, h, other, prior, last_along(rest, axis, next))))))):
  (height, (cross, (edge, after))) = chain
  assemble_extent(rest, axis, up, h, other, prior, next, Hh, Oo, height, cross, edge, recurse(after))

def from_chain(xs: List<&2, T.Point>, +axis: O.Axis, +up: Bool, +h: T.Rat, +other: T.Rat, +prior: T.Rat,
    chain: V.Chain(xs, axis, up, h, other, prior)) -> Extent(xs, axis, up, h, other, prior):
  match xs:
    case Nil{}:
      (A.direction_refl(prior, up), Unit{})
    case Con{+p, +rest}:
      T.Point{_, y, _} = p
      +next = O.along(axis, p)
      feed_extent(rest, axis, up, h, other, prior, next, R.Same(y, h), R.Same(O.across(axis, p), other),
        chain, tail => from_chain(rest, axis, up, h, other, next, tail))
