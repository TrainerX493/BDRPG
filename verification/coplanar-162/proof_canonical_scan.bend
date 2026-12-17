import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_primitives.bend as P
import ./proof_support_identity.bend as D

# Exact independent arithmetic relations for the scan's output. This type
# requires each individual height, cross-axis and oriented order fact.
def Direction(previous: T.Rat, next: T.Rat, up: Bool) -> Type:
  match up:
    case True{}:
      R.AtMost(previous, next)
    case False{}:
      R.AtMost(next, previous)

def direction_sound(up: Bool, +previous: T.Rat, +next: T.Rat,
    yes: {O.directed(up, previous, next) == True{} : Bool}) ->
    Direction(previous, next, up):
  match up:
    case True{}:
      P.le_sound(previous, next, yes)
    case False{}:
      P.le_sound(next, previous, yes)

def direction_complete(up: Bool, +previous: T.Rat, +next: T.Rat,
    order: Direction(previous, next, up)) ->
    {O.directed(up, previous, next) == True{} : Bool}:
  match up:
    case True{}:
      P.le_complete(previous, next, order)
    case False{}:
      P.le_complete(next, previous, order)

def Chain(ps: List<&2, T.Point>, +axis: O.Axis, +up: Bool, +h: T.Rat,
    +other: T.Rat, prior: T.Rat) -> Type:
  match ps:
    case Nil{}:
      Unit
    case Con{+p, rest}:
      T.Point{_, y, _} = p
      +next = O.along(axis, p)
      Pair(R.Same(y, h), Pair(R.Same(O.across(axis, p), other),
        Pair(Direction(prior, next, up), Chain(rest, axis, up, h, other, next))))

def Parts4(-a: Bool, -b: Bool, -c: Bool, -d: Bool) -> Type:
  Pair({a == True{} : Bool}, Pair({b == True{} : Bool},
    Pair({c == True{} : Bool}, {d == True{} : Bool})))

def attach4(-a: Bool, -b: Bool, -c: Bool, -d: Bool,
    head: Pair({a == True{} : Bool}, Pair({b == True{} : Bool}, {c == True{} : Bool})),
    tail: {d == True{} : Bool}) -> Parts4(a, b, c, d):
  (x, (y, z)) = head
  (x, (y, (z, tail)))

def separate4(+a: Bool, +b: Bool, +c: Bool, -d: Bool,
    split: Pair({a && b && c == True{} : Bool}, {d == True{} : Bool})) -> Parts4(a, b, c, d):
  (head, tail) = split
  attach4(a, b, c, d, D.and3_sound(a, b, c, head), tail)

def and4_sound(+a: Bool, +b: Bool, +c: Bool, +d: Bool,
    yes: {a && b && c && d == True{} : Bool}) -> Parts4(a, b, c, d):
  separate4(a, b, c, d, D.and_sound(a && b && c, d, yes))

def extend_chain(+y: T.Rat, +h: T.Rat, +across: T.Rat, +other: T.Rat,
    +prior: T.Rat, +next: T.Rat, +up: Bool, -tail: Bool, -Rest: Type,
    parts: Parts4(A.eq(y, h), A.eq(across, other), O.directed(up, prior, next), tail),
    next_proof: {tail == True{} : Bool} -> Rest) ->
    Pair(R.Same(y, h), Pair(R.Same(across, other),
      Pair(Direction(prior, next, up), Rest))):
  (same_y, (same_other, (direction, rest))) = parts
  (P.eq_sound(y, h, same_y), (P.eq_sound(across, other, same_other),
    (direction_sound(up, prior, next, direction), next_proof(rest))))

def scan_sound(ps: List<&2, T.Point>, +axis: O.Axis, +up: Bool,
    +h: T.Rat, +other: T.Rat, +prior: T.Rat,
    yes: {O.vertices(ps, axis, up, h, other, prior) == True{} : Bool}) ->
    Chain(ps, axis, up, h, other, prior):
  match ps:
    case Nil{}:
      Unit{}
    case Con{+p, +rest}:
      T.Point{_, +y, _} = p
      +next = O.along(axis, p)
      +across = O.across(axis, p)
      +tail = O.vertices(rest, axis, up, h, other, next)
      extend_chain(y, h, across, other, prior, next, up, tail,
        Chain(rest, axis, up, h, other, next),
        and4_sound(A.eq(y, h), A.eq(across, other), O.directed(up, prior, next), tail, yes),
        ok => scan_sound(rest, axis, up, h, other, next, ok))

def certify_head(+y: T.Rat, +h: T.Rat, +across: T.Rat, +other: T.Rat,
    +prior: T.Rat, +next: T.Rat, +up: Bool, -tail: Bool, -Rest: Type,
    proof: Pair(R.Same(y, h), Pair(R.Same(across, other),
      Pair(Direction(prior, next, up), Rest))),
    next_accept: Rest -> {tail == True{} : Bool}) ->
    {A.eq(y, h) && A.eq(across, other) && O.directed(up, prior, next) && tail == True{} : Bool}:
  (same_y, (same_other, (direction, rest_proof))) = proof
  -yy = A.eq(y, h)
  -oo = A.eq(across, other)
  -ordered = O.directed(up, prior, next)
  eqs = D.and_intro(yy, oo, P.eq_complete(y, h, same_y), P.eq_complete(across, other, same_other))
  head = D.and_intro(yy && oo, ordered, eqs, direction_complete(up, prior, next, direction))
  D.and_intro(yy && oo && ordered, tail, head, next_accept(rest_proof))

def scan_complete(ps: List<&2, T.Point>, +axis: O.Axis, +up: Bool,
    +h: T.Rat, +other: T.Rat, +prior: T.Rat,
    proof: Chain(ps, axis, up, h, other, prior)) ->
    {O.vertices(ps, axis, up, h, other, prior) == True{} : Bool}:
  match ps:
    case Nil{}:
      {==}
    case Con{+p, +rest}:
      T.Point{_, +y, _} = p
      +next = O.along(axis, p)
      +across = O.across(axis, p)
      certify_head(y, h, across, other, prior, next, up,
        O.vertices(rest, axis, up, h, other, next), Chain(rest, axis, up, h, other, next), proof,
        rest_proof => scan_complete(rest, axis, up, h, other, next, rest_proof))
