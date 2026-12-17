import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_support_law.bend as F
import ./proof_support_identity.bend as H
import ./proof_support_primitives.bend as P
import ./proof_support_bounds_transport.bend as B
import ./proof_support_closed_rectangle.bend as C

def range_of_flags(lo: T.Rat, +x: T.Rat, hi: T.Rat,
    f: Pair({A.le(lo, x) == True{} : Bool}, {A.le(x, hi) == True{} : Bool})) -> B.Range(lo, x, hi):
  (lower, upper) = f
  (P.le_sound(lo, x, lower), P.le_sound(x, hi, upper))

def between_sound(+lo: T.Rat, +x: T.Rat, +hi: T.Rat, yes: {S.between(lo, x, hi) == True{} : Bool}) ->
    B.Range(lo, x, hi):
  range_of_flags(lo, x, hi, H.and_sound(A.le(lo, x), A.le(x, hi), yes))

def between_complete(lo: T.Rat, +x: T.Rat, hi: T.Rat, holds: B.Range(lo, x, hi)) ->
    {S.between(lo, x, hi) == True{} : Bool}:
  (lower, upper) = holds
  H.and_intro(A.le(lo, x), A.le(x, hi), P.le_complete(lo, x, lower), P.le_complete(x, hi, upper))

def square_width(p: T.RectPair) -> Nat:
  T.RectPair{_, _, _, _, _, w} = p
  Nat.add(w, 1n)

def body_centre(c: T.Point, width: Nat) -> C.SupportBody:
  T.Point{x, _, z} = c
  C.SupportBody{x, z, width}

def FootprintPlanes(c: T.Point, +w: Nat, x: T.Rat, z: T.Rat) -> Type:
  T.Point{cx, _, cz} = c
  Pair(C.AxisOfBody(cx, w, x), C.AxisOfBody(cz, w, z))

def square_flags(+cx: T.Rat, +cz: T.Rat, +w: Nat, x: T.Rat, z: T.Rat,
    tests: Pair({S.between(A.minus(cx, A.nat(w)), x, A.plus(cx, A.nat(w))) == True{} : Bool},
                {S.between(A.minus(cz, A.nat(w)), z, A.plus(cz, A.nat(w))) == True{} : Bool})) ->
    Pair(C.AxisOfBody(cx, w, x), C.AxisOfBody(cz, w, z)):
  (xb, zb) = tests
  (between_sound(A.minus(cx, A.nat(w)), x, A.plus(cx, A.nat(w)), xb),
   between_sound(A.minus(cz, A.nat(w)), z, A.plus(cz, A.nat(w)), zb))

def square_sound(p: T.RectPair, centre: T.Point, +x: T.Rat, +z: T.Rat, yes: {S.square_has(p, centre, x, z) == True{} : Bool}) ->
    FootprintPlanes(centre, square_width(p), x, z):
  T.RectPair{_, _, _, _, _, +w} = p
  T.Point{+cx, _, +cz} = centre
  +amount = Nat.add(w, 1n)
  square_flags(cx, cz, amount, x, z,
    H.and_sound(S.between(A.minus(cx, A.nat(amount)), x, A.plus(cx, A.nat(amount))),
                S.between(A.minus(cz, A.nat(amount)), z, A.plus(cz, A.nat(amount))), yes))

def square_complete(p: T.RectPair, centre: T.Point, x: T.Rat, z: T.Rat, planes: FootprintPlanes(centre, square_width(p), x, z)) ->
    {S.square_has(p, centre, x, z) == True{} : Bool}:
  T.RectPair{_, _, _, _, _, w} = p
  T.Point{+cx, _, +cz} = centre
  (xr, zr) = planes
  +amount = Nat.add(w, 1n)
  H.and_intro(S.between(A.minus(cx, A.nat(amount)), x, A.plus(cx, A.nat(amount))),
              S.between(A.minus(cz, A.nat(amount)), z, A.plus(cz, A.nat(amount))),
    between_complete(A.minus(cx, A.nat(amount)), x, A.plus(cx, A.nat(amount)), xr),
    between_complete(A.minus(cz, A.nat(amount)), z, A.plus(cz, A.nat(amount)), zr))

def IntervalHit(rect: C.SupportBox, x: T.Rat, z: T.Rat) -> Type:
  C.SupportBox{x0, x1, z0, z1} = rect
  C.At(x0, x1, z0, z1, x, z)

def ExactUnion(-p: T.RectPair, -r: C.SupportBox, -x: T.Rat, -z: T.Rat) -> Type:
  Pair((IntervalHit(r, x, z) -> Or({S.first_has(p, x, z) == True{} : Bool}, {S.last_has(p, x, z) == True{} : Bool})),
       (Or({S.first_has(p, x, z) == True{} : Bool}, {S.last_has(p, x, z) == True{} : Bool}) -> IntervalHit(r, x, z)))

def CoverBoxToUnion(-p: T.RectPair, -r: C.SupportBox) -> Type:
  @x: T.Rat -> @z: T.Rat -> IntervalHit(r, x, z) ->
    Or({S.first_has(p, x, z) == True{} : Bool}, {S.last_has(p, x, z) == True{} : Bool})

def CoverUnionToBox(-p: T.RectPair, -r: C.SupportBox) -> Type:
  @x: T.Rat -> @z: T.Rat -> Or({S.first_has(p, x, z) == True{} : Bool}, {S.last_has(p, x, z) == True{} : Bool}) ->
    IntervalHit(r, x, z)

def box_coverage_at(p: T.RectPair, centre: T.Point, box: C.SupportBox, x: T.Rat, z: T.Rat,
    cover: C.WholeInBox(box, body_centre(centre, square_width(p))),
    proof: FootprintPlanes(centre, square_width(p), x, z)) -> IntervalHit(box, x, z):
  T.Point{_, _, _} = centre
  C.SupportBox{_, _, _, _} = box
  (px, pz) = proof
  cover(x, z, px, pz)

def square_coverage_forward(+p: T.RectPair, +centre: T.Point, box: C.SupportBox, union: CoverBoxToUnion(p, box),
    plane: {S.on_plane(p, centre) == True{} : Bool},
    cover: C.WholeInBox(box, body_centre(centre, square_width(p)))) -> F.SquareOnUnion(p, centre):
  (plane, +x => +z => yes => union(x, z, box_coverage_at(p, centre, box, x, z, cover, square_sound(p, centre, x, z, yes))))

def covered_planes(p: T.RectPair, +centre: T.Point, box: C.SupportBox, union: CoverUnionToBox(p, box),
    observe: @x: T.Rat -> @z: T.Rat -> {S.square_has(p, centre, x, z) == True{} : Bool} ->
      Or({S.first_has(p, x, z) == True{} : Bool}, {S.last_has(p, x, z) == True{} : Bool})) ->
    C.WholeInBox(box, body_centre(centre, square_width(p))):
  T.Point{_, _, _} = centre
  C.SupportBox{_, _, _, _} = box
  +x => +z => px => pz => union(x, z, observe(x, z, square_complete(p, centre, x, z, (px, pz))))

def square_coverage_backward(p: T.RectPair, centre: T.Point, box: C.SupportBox,
    union: CoverUnionToBox(p, box), covers: F.SquareOnUnion(p, centre)) ->
    Pair({S.on_plane(p, centre) == True{} : Bool}, C.WholeInBox(box, body_centre(centre, square_width(p)))):
  (plane, observe) = covers
  (plane, covered_planes(p, centre, box, union, observe))
