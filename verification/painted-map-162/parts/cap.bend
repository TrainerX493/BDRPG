import Base
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./logic.bend as B
import ./tile.bend as T
import ./face.bend as C
import ./paint.bend as I
import ./corner.bend as K
import ./near.bend as D
import ./group.bend as Q

# The corners at the edge between two tiles of a way.

# Along the way, back to the tile before or on to the next one. And across it, left or right.
def way(x_axis: Bool, back: Bool) -> P.Side:
  match x_axis:
    case True{}:
      K.east_west(back)
    case False{}:
      K.north_south(back)

def across(x_axis: Bool, left: Bool) -> P.Side:
  match x_axis:
    case True{}:
      K.north_south(left)
    case False{}:
      K.east_west(left)

def commute(+s: P.Spot, x_axis: Bool, +back: Bool, +left: Bool) ->
    {P.next(P.next(s, across(x_axis, left)), way(x_axis, back)) == P.next(P.next(s, way(x_axis, back)), across(x_axis, left)) : P.Spot}:
  match x_axis:
    case True{}:
      K.same_far(s, back, left)
    case False{}:
      Equal.sym(P.Spot, P.next(P.next(s, K.north_south(back)), K.east_west(left)), P.next(P.next(s, K.east_west(left)), K.north_south(back)), K.same_far(s, left, back))

# Across, along and back across. And along, across and back along.
def around_across(+s: P.Spot, x_axis: Bool, +back: Bool, +left: Bool, +inside: F.Yes(P.inside(s, across(x_axis, left)))) ->
    {P.next(P.next(P.next(s, across(x_axis, left)), way(x_axis, back)), P.opposite(across(x_axis, left))) == P.next(s, way(x_axis, back)) : P.Spot}:
  match x_axis:
    case True{}:
      K.around_z(s, back, left, F.true(P.inside(s, K.north_south(left)), inside))
    case False{}:
      K.around_x(s, left, back, F.true(P.inside(s, K.east_west(left)), inside))

def around_along(+s: P.Spot, x_axis: Bool, +back: Bool, +left: Bool, +inside: F.Yes(P.inside(s, way(x_axis, back)))) ->
    {P.next(P.next(P.next(s, way(x_axis, back)), across(x_axis, left)), P.opposite(way(x_axis, back))) == P.next(s, across(x_axis, left)) : P.Spot}:
  match x_axis:
    case True{}:
      K.around_x(s, back, left, F.true(P.inside(s, K.east_west(back)), inside))
    case False{}:
      K.around_z(s, left, back, F.true(P.inside(s, K.north_south(back)), inside))

# ---------------- The ramps around one corner ----------------

def If(+plan: P.Plan, +s: P.Spot, +side: P.Side, +h: Nat, +k: Nat) -> Data:
  Q.If(L.ramp(plan, s, side), D.Within(h, k, D.most(plan)))

def ramp_if(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> If(plan, s, side, P.height(plan, s), P.height(plan, P.next(s, side))):
  Q.if_yes(L.ramp(plan, s, side), D.Within(P.height(plan, s), P.height(plan, P.next(s, side)), D.most(plan)), +yes => D.ramp_near(plan, s, side, yes))

def inside(+plan: P.Plan, +s: P.Spot, +side: P.Side, +yes: F.Yes(L.ramp(plan, s, side))) -> F.Yes(P.inside(s, side)):
  F.yes(P.inside(s, side), I.ramp_inside(plan, s, side, F.true(L.ramp(plan, s, side), yes)))

def far_spot(+s: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool) -> P.Spot:
  P.next(P.next(s, way(x_axis, back)), across(x_axis, left))

def third(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool) ->
    If(plan, P.next(s, across(x_axis, left)), way(x_axis, back), P.height(plan, P.next(s, across(x_axis, left))), P.height(plan, far_spot(s, x_axis, back, left))):
  +a = way(x_axis, back)
  +t = P.next(s, across(x_axis, left))
  %commute(s, x_axis, back, left) : If(plan, t, a, P.height(plan, t), P.height(plan, _))
  ramp_if(plan, t, a)

def fourth(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool) ->
    Q.If(L.ramp(plan, s, across(x_axis, left)), If(plan, P.next(P.next(s, across(x_axis, left)), way(x_axis, back)), P.opposite(across(x_axis, left)),
      P.height(plan, far_spot(s, x_axis, back, left)), P.height(plan, P.next(s, way(x_axis, back))))):
  +a = way(x_axis, back)
  +b = across(x_axis, left)
  +far = P.next(P.next(s, b), a)
  Q.if_yes(L.ramp(plan, s, b), If(plan, far, P.opposite(b), P.height(plan, far_spot(s, x_axis, back, left)), P.height(plan, P.next(s, a))),
    +yes => %around_across(s, x_axis, back, left, inside(plan, s, b, yes)) : If(plan, far, P.opposite(b), P.height(plan, far_spot(s, x_axis, back, left)), P.height(plan, _))
      %commute(s, x_axis, back, left) : If(plan, far, P.opposite(b), P.height(plan, _), P.height(plan, P.next(far, P.opposite(b))))
      ramp_if(plan, far, P.opposite(b)))

def sixth(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool) ->
    Q.If(L.ramp(plan, s, way(x_axis, back)), If(plan, far_spot(s, x_axis, back, left), P.opposite(way(x_axis, back)),
      P.height(plan, far_spot(s, x_axis, back, left)), P.height(plan, P.next(s, across(x_axis, left))))):
  +a = way(x_axis, back)
  +far = far_spot(s, x_axis, back, left)
  Q.if_yes(L.ramp(plan, s, a), If(plan, far, P.opposite(a), P.height(plan, far), P.height(plan, P.next(s, across(x_axis, left)))),
    +yes => %around_along(s, x_axis, back, left, inside(plan, s, a, yes)) : If(plan, far, P.opposite(a), P.height(plan, far), P.height(plan, _))
      ramp_if(plan, far, P.opposite(a)))

# ---------------- The corner itself ----------------

def one_way(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool) -> Nat:
  C.twice(plan, s, way(x_axis, back), across(x_axis, left))

def other_way(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool) -> Nat:
  C.twice(plan, s, across(x_axis, left), way(x_axis, back))

def capped(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool) ->
    Q.Capped(L.ramp(plan, s, way(x_axis, back)), P.height(plan, s), P.height(plan, P.next(s, way(x_axis, back))), D.most(plan),
      one_way(plan, s, x_axis, back, left), other_way(plan, s, x_axis, back, left)):
  +a = way(x_axis, back)
  +b = across(x_axis, left)
  +k = P.height(plan, s)
  +h = P.height(plan, P.next(s, a))
  +q = P.height(plan, P.next(s, b))
  +f = P.height(plan, far_spot(s, x_axis, back, left))
  %Equal.sym(P.Spot, P.next(P.next(s, b), a), P.next(P.next(s, a), b), commute(s, x_axis, back, left)) :
    Q.Capped(L.ramp(plan, s, a), k, h, D.most(plan), one_way(plan, s, x_axis, back, left),
      Q.corner(k, q, h, P.height(plan, _), L.leads_beside(plan, s, b, a), L.leads_beside(plan, s, a, b), L.leads_across(plan, s, b, a)))
  Q.ruled(k, h, q, f, D.most(plan), L.ramp(plan, s, a), L.ramp(plan, s, b), L.ramp(plan, P.next(s, b), a), L.ramp(plan, P.next(P.next(s, b), a), P.opposite(b)),
    L.ramp(plan, P.next(s, a), b), L.ramp(plan, P.next(P.next(s, a), b), P.opposite(a)),
    ramp_if(plan, s, b), third(plan, s, x_axis, back, left), fourth(plan, s, x_axis, back, left), ramp_if(plan, P.next(s, a), b), sixth(plan, s, x_axis, back, left))

# The corner in the tile's view along the way.
def corner_is(+plan: P.Plan, +s: P.Spot, x_axis: Bool, back: Bool, left: Bool) ->
    {Bool.pick(Nat, Bool.not(x_axis), other_way(plan, s, x_axis, back, left), one_way(plan, s, x_axis, back, left)) == T.corner(C.seen(plan, s, x_axis), back, left) : Nat}:
  match x_axis back left:
    case True{} True{} True{}:
      {==}
    case True{} True{} False{}:
      {==}
    case True{} False{} True{}:
      {==}
    case True{} False{} False{}:
      {==}
    case False{} True{} True{}:
      {==}
    case False{} True{} False{}:
      {==}
    case False{} False{} True{}:
      {==}
    case False{} False{} False{}:
      {==}

def end_is(+plan: P.Plan, +s: P.Spot, x_axis: Bool, back: Bool) -> {L.toward(plan, s, way(x_axis, back)) == T.end(C.seen(plan, s, x_axis), back) : Nat}:
  match x_axis back:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def cap(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool) ->
    Q.Cap(L.ramp(plan, s, way(x_axis, back)), P.height(plan, s), P.height(plan, P.next(s, way(x_axis, back))), D.most(plan), T.corner(C.seen(plan, s, x_axis), back, left)):
  +a = way(x_axis, back)
  +k = P.height(plan, s)
  +h = P.height(plan, P.next(s, a))
  %corner_is(plan, s, x_axis, back, left) : Q.Cap(L.ramp(plan, s, a), k, h, D.most(plan), _)
  Q.one_cap(L.ramp(plan, s, a), k, h, D.most(plan), one_way(plan, s, x_axis, back, left), other_way(plan, s, x_axis, back, left), Bool.not(x_axis), capped(plan, s, x_axis, back, left))
