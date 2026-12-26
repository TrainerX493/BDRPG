import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./sides.bend as I
import ./at.bend as Q
import ./tile.bend as T
import ./spot.bend as X
import ./turn.bend as W
import ./face.bend as C
import ./way.bend as V
import ./walk.bend as K
import ./near.bend as D
import ./jump.bend as J
import ./ledge.bend as E
import ./rise.bend as R
import ./fan.bend as Z
import ./edge.bend as H

# No lift is higher than the statements say.

# ---------------- Without a ramp on either tile ----------------

def level_quarter(+half: Nat, +h: Nat, +a: Nat, +b: Nat, +as: F.Le(a, half), +bs: F.Le(b, half), c: F.One(F.Le(a, b), F.No(Nat.is_le(a, b)))) ->
    F.Same(Q.quarter(half, h, h, h, Nat.add(h, h), a, b), Nat.mul(h, Nat.add(half, half))):
  match c:
    case Inl{+ab}:
      +y = Q.quarter(half, h, h, h, Nat.add(h, h), a, b)
      A.same([h, half, y, b, a], [A.Even{G.L{1n}, G.L{0n}, G.A{G.V{2n}, G.A{G.M{G.V{0n}, G.A{G.V{3n}, G.V{4n}}}, G.M{G.V{0n}, G.V{4n}}}},
        G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{0n}, G.V{3n}}}, G.M{G.A{G.V{0n}, G.V{0n}}, G.V{4n}}}}], G.V{2n}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n,
        (Q.beside(half, h, h, h, Nat.add(h, h), a, b, ab, bs), Unit{}), {==})
    case Inr{+no}:
      +y = Q.quarter(half, h, h, h, Nat.add(h, h), a, b)
      A.same([h, half, y, a, b], [A.Even{G.L{1n}, G.L{0n}, G.A{G.V{2n}, G.A{G.M{G.V{0n}, G.A{G.V{3n}, G.V{4n}}}, G.M{G.V{0n}, G.V{4n}}}},
        G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{0n}, G.V{3n}}}, G.M{G.A{G.V{0n}, G.V{0n}}, G.V{4n}}}}], G.V{2n}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n,
        (Q.out(half, h, h, h, Nat.add(h, h), a, b, Z.later(a, b, no), as), Unit{}), {==})

def level_part(x_axis: Bool, behind: Bool, left: Bool, +half: Nat, +h: Nat, +a: Nat, +b: Nat) ->
    {Q.quarter(half, h, h, h, Nat.add(h, h), a, b) == T.part(M.view(C.level_shape(h), x_axis), behind, left, half, h, a, b) : Nat}:
  match x_axis behind left:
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

def level_place(+x_axis: Bool, +half: Nat, +h: Nat, +behind: Bool, +left: Bool, +a: Nat, +b: Nat, +as: F.Le(a, half), +bs: F.Le(b, half)) ->
    F.Same(T.at(T.Face{h, M.view(C.level_shape(h), x_axis)}, half, X.place(behind, half, a), X.place(left, half, b)), Nat.mul(h, Nat.add(half, half))):
  +view = M.view(C.level_shape(h), x_axis)
  +y = T.at(T.Face{h, view}, half, X.place(behind, half, a), X.place(left, half, b))
  +z = T.part(view, behind, left, half, h, a, b)
  +q = Q.quarter(half, h, h, h, Nat.add(h, h), a, b)
  +one = X.at_place(view, behind, left, half, h, a, b, as, bs)
  +two = A.is_same(q, z, level_part(x_axis, behind, left, half, h, a, b))
  +three = level_quarter(half, h, a, b, as, bs, F.order(a, b))
  A.same([h, half, y, z, q], [A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{3n}}, A.Even{G.L{0n}, G.L{1n}, G.V{4n}, G.V{3n}},
    A.Even{G.L{1n}, G.L{0n}, G.V{4n}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}}], G.V{2n}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, (one, (two, (three, Unit{}))), {==})

def level_at.on(+x_axis: Bool, +half: Nat, +body: Nat, +h: Nat, +u: Nat, +v: Nat, +fits: F.Le(1n+body, half), us: W.Steps(half, half, u), vs: W.Steps(half, body, v)) ->
    F.Same(T.at(T.Face{h, M.view(C.level_shape(h), x_axis)}, half, u, v), Nat.mul(h, Nat.add(half, half))):
  (+behind, (+a, (+as, +eu))) = us
  (+left, (+b, (+bs, +ev))) = vs
  +view = M.view(C.level_shape(h), x_axis)
  %A.equal(X.place(behind, half, a), u, eu) : F.Same(T.at(T.Face{h, view}, half, _, v), Nat.mul(h, Nat.add(half, half)))
  %A.equal(X.place(left, half, b), v, ev) : F.Same(T.at(T.Face{h, view}, half, X.place(behind, half, a), _), Nat.mul(h, Nat.add(half, half)))
  level_place(x_axis, half, h, behind, left, a, b, as, A.le([half, b, body], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}],
    G.V{1n}, G.V{0n}, 0n, G.L{1n}, (bs, (fits, Unit{})), {==}))

def level_top.on(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +y: Nat, +fits: F.Le(1n+body, half), +no: F.No(C.any_ramp(plan, H.tile(x_axis, second, a, b))),
    tops: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), Some{y})) -> F.Same(y, Nat.mul(H.tall(plan, x_axis, second, a, b), Nat.add(half, half))):
  ((+u, (+v, (((on, _), near), same))), _) = tops
  +n = H.tile(x_axis, second, a, b)
  +h = P.height(plan, n)
  +top = Nat.mul(h, Nat.add(half, half))
  +w = Nat.add(half, half)
  +us = F.yes(Nat.is_le(u, w), on)
  +one = A.is_same(T.at(C.face(plan, n, x_axis), half, u, v), y, same)
  +z = T.at(C.face(plan, n, x_axis), half, u, v)
  +two = {%Equal.sym(M.Shape, C.painted_shape(plan, n), C.level_shape(h), C.level_shapes(plan, n, no)) : F.Same(T.at(T.Face{h, M.view(_, x_axis)}, half, u, v), top)
      level_at.on(x_axis, half, body, h, u, v, fits, W.steps(half, half, u, A.le([u, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), us),
        W.steps_near(half, body, v, near)) : F.Same(z, top)}
  A.same([h, half, y, z], [A.Even{G.L{0n}, G.L{1n}, G.V{3n}, G.V{2n}}, A.Even{G.L{1n}, G.L{0n}, G.V{3n}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}}], G.V{2n},
    G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, (one, (two, Unit{})), {==})

# A tile without a ramp is level.
def level_top(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +y: Nat, +fits: F.Le(1n+body, half), +no: F.No(C.any_ramp(plan, H.tile(x_axis, second, a, b))),
    +top: E.Top(plan, x_axis, second, a, b, half, body, g, y)) -> F.Same(y, Nat.mul(H.tall(plan, x_axis, second, a, b), Nat.add(half, half))):
  level_top.on(plan, x_axis, second, a, b, half, body, g, y, fits, no, E.tops(plan, x_axis, second, a, b, half, body, g, y, fits, top))

# ---------------- This tile and the next one ----------------

def spot(+s: P.Spot, +ahead: P.Side, second: Bool) -> P.Spot:
  match second:
    case True{}:
      K.second_spot(s, ahead)
    case False{}:
      K.first_spot(s, ahead)

def tile_of(+s: P.Spot, +ahead: P.Side, second: Bool) -> P.Spot:
  H.tile(M.along_x(ahead), second, K.count(s, ahead), K.line_of(s, ahead))

def spot_is(+s: P.Spot, +ahead: P.Side, second: Bool, +inside: F.Yes(P.inside(s, ahead))) -> {spot(s, ahead, second) == tile_of(s, ahead, second) : P.Spot}:
  match second:
    case True{}:
      K.second_is(s, ahead, F.true(P.inside(s, ahead), inside))
    case False{}:
      K.first_is(s, ahead, F.true(P.inside(s, ahead), inside))

# `t` and `u` are this tile and the next one, in one order or the other.
def These(+s: P.Spot, +ahead: P.Side, -t: P.Spot, -u: P.Spot) -> Type:
  Or(Pair({s == t : P.Spot}, {P.next(s, ahead) == u : P.Spot}), Pair({P.next(s, ahead) == t : P.Spot}, {s == u : P.Spot}))

def these.on(+s: P.Spot, ahead: P.Side, second: Bool) -> These(s, ahead, spot(s, ahead, second), spot(s, ahead, Bool.not(second))):
  match ahead second:
    case P.East{} True{}:
      Inr{({==}, {==})}
    case P.East{} False{}:
      Inl{({==}, {==})}
    case P.South{} True{}:
      Inr{({==}, {==})}
    case P.South{} False{}:
      Inl{({==}, {==})}
    case P.West{} True{}:
      Inl{({==}, {==})}
    case P.West{} False{}:
      Inr{({==}, {==})}
    case P.North{} True{}:
      Inl{({==}, {==})}
    case P.North{} False{}:
      Inr{({==}, {==})}

def these(+s: P.Spot, +ahead: P.Side, +second: Bool, +inside: F.Yes(P.inside(s, ahead))) -> These(s, ahead, tile_of(s, ahead, second), tile_of(s, ahead, Bool.not(second))):
  %spot_is(s, ahead, second, inside) : These(s, ahead, _, tile_of(s, ahead, Bool.not(second)))
  %spot_is(s, ahead, Bool.not(second), inside) : These(s, ahead, spot(s, ahead, second), _)
  these.on(s, ahead, second)

def near_of(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +t: P.Spot, +u: P.Spot, these: These(s, ahead, t, u), near: D.Within(P.height(plan, s), P.height(plan, P.next(s, ahead)), D.reach_of(plan))) ->
    F.Le(P.height(plan, t), Nat.add(P.height(plan, u), D.reach_of(plan))):
  match these:
    case Inl{(st, nu)}:
      (one, _) = near
      %st : F.Le(P.height(plan, _), Nat.add(P.height(plan, u), D.reach_of(plan)))
      %nu : F.Le(P.height(plan, s), Nat.add(P.height(plan, _), D.reach_of(plan)))
      one
    case Inr{(nt, su)}:
      (_, other) = near
      %nt : F.Le(P.height(plan, _), Nat.add(P.height(plan, u), D.reach_of(plan)))
      %su : F.Le(P.height(plan, P.next(s, ahead)), Nat.add(P.height(plan, _), D.reach_of(plan)))
      other

def Bounds(+plan: P.Plan, +half: Nat, +body: Nat, +low: Nat, +high: Nat) -> Data:
  H.Bound(plan, half, body, low, high)

def ends_low(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +second: Bool, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half), +joined: F.Yes(L.joined(plan, s, ahead)), +inside: F.Yes(P.inside(s, ahead)),
    ends: E.Ends(plan, M.along_x(ahead), second, K.count(s, ahead), K.line_of(s, ahead), half, body, K.past(ahead, half, gone), low, high)) -> Bounds(plan, half, body, low, high):
  H.bound(plan, M.along_x(ahead), second, K.count(s, ahead), K.line_of(s, ahead), half, body, K.past(ahead, half, gone), low, high, fits,
    near_of(plan, s, ahead, tile_of(s, ahead, second), tile_of(s, ahead, Bool.not(second)), these(s, ahead, second, inside), D.joined_near(plan, s, ahead, joined)), ends)

def ledge_low(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half), +joined: F.Yes(L.joined(plan, s, ahead)), +inside: F.Yes(P.inside(s, ahead)),
    ledge: R.LedgeAt(plan, s, ahead, gone, half, body, low, high)) -> Bounds(plan, half, body, low, high):
  match ledge:
    case Inl{ends}:
      ends_low(plan, s, ahead, True{}, gone, half, body, low, high, fits, joined, inside, ends)
    case Inr{ends}:
      ends_low(plan, s, ahead, False{}, gone, half, body, low, high, fits, joined, inside, ends)

# ---------------- The plain step ----------------

def level_sides(a: Bool, b: Bool, c: Bool, d: Bool, no: F.No(a || b || c || d)) -> F.No(c || a || d || b):
  match a b c d:
    case False{} False{} False{} False{}:
      Unit{}
    case True{} b c d:
      Empty.absurd(F.No(c || True{} || d || b), no)
    case False{} True{} c d:
      Empty.absurd(F.No(c || False{} || d || True{}), no)
    case False{} False{} True{} d:
      Empty.absurd(F.No(True{} || False{} || d || False{}), no)
    case False{} False{} False{} True{}:
      Empty.absurd(F.No(False{} || False{} || True{} || False{}), no)

def no_ramp(+plan: P.Plan, +s: P.Spot, no: F.No(L.on_ramp(plan, s))) -> F.No(C.any_ramp(plan, s)):
  level_sides(L.ramp(plan, s, P.East{}), L.ramp(plan, s, P.South{}), L.ramp(plan, s, P.West{}), L.ramp(plan, s, P.North{}), no)

def Flat(+plan: P.Plan, +s: P.Spot, +ahead: P.Side) -> Data:
  F.Both(F.No(L.on_ramp(plan, s)), F.No(L.on_ramp(plan, P.next(s, ahead))))

def flat_first(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, -t: P.Spot, -u: P.Spot, these: These(s, ahead, t, u), flat: Flat(plan, s, ahead)) -> F.No(C.any_ramp(plan, t)):
  match these:
    case Inl{(st, _)}:
      (one, _) = flat
      %st : F.No(C.any_ramp(plan, _))
      no_ramp(plan, s, one)
    case Inr{(nt, _)}:
      (_, other) = flat
      %nt : F.No(C.any_ramp(plan, _))
      no_ramp(plan, P.next(s, ahead), other)

def flat_second(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, -t: P.Spot, -u: P.Spot, these: These(s, ahead, t, u), flat: Flat(plan, s, ahead)) -> F.No(C.any_ramp(plan, u)):
  match these:
    case Inl{(_, nu)}:
      (_, other) = flat
      %nu : F.No(C.any_ramp(plan, _))
      no_ramp(plan, P.next(s, ahead), other)
    case Inr{(_, su)}:
      (one, _) = flat
      %su : F.No(C.any_ramp(plan, _))
      no_ramp(plan, s, one)

# The heights, whichever tile is the higher one.
def Step(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +low: Nat, +high: Nat) -> Data:
  +h = P.height(plan, s)
  +k = P.height(plan, P.next(s, ahead))
  F.Both(F.Same(low, Nat.mul(Nat.min(h, k), Nat.add(half, half))), F.Same(high, Nat.mul(Nat.max(h, k), Nat.add(half, half))))

def lower(+x: Nat, +y: Nat, +low: Nat, +high: Nat, +half: Nat, +lx: F.Same(low, Nat.mul(x, Nat.add(half, half))), +hy: F.Same(high, Nat.mul(y, Nat.add(half, half))), +less: F.Le(1n+low, high),
    c: F.One(F.Le(x, y), F.No(Nat.is_le(x, y)))) -> F.Le(x, y):
  match c:
    case Inl{yes}:
      yes
    case Inr{+no}:
      Empty.absurd(F.Le(x, y), A.le([low, x, half, high, y], [A.Hint{G.L{1n}, G.M{G.V{1n}, G.A{G.V{2n}, G.V{2n}}}, G.V{0n}},
        A.Hint{G.L{1n}, G.V{3n}, G.M{G.V{4n}, G.A{G.V{2n}, G.V{2n}}}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{0n}}, G.V{3n}}, A.Hint{G.M{G.L{2n}, G.V{2n}}, G.V{4n}, G.V{1n}}],
        G.L{1n}, G.L{0n}, 0n, G.L{0n}, (A.down(low, Nat.mul(x, Nat.add(half, half)), lx),
        (A.up(high, Nat.mul(y, Nat.add(half, half)), hy), (less, (Z.later(x, y, no), Unit{})))), {==}))

def step_up(+x: Nat, +y: Nat, +low: Nat, +high: Nat, +half: Nat, +lx: F.Same(low, Nat.mul(x, Nat.add(half, half))), +hy: F.Same(high, Nat.mul(y, Nat.add(half, half))), +less: F.Le(1n+low, high)) ->
    F.Both(F.Same(low, Nat.mul(Nat.min(x, y), Nat.add(half, half))), F.Same(high, Nat.mul(Nat.max(x, y), Nat.add(half, half)))):
  +xy = lower(x, y, low, high, half, lx, hy, less, F.order(x, y))
  +a = Nat.min(x, y)
  +b = Nat.max(x, y)
  (A.same([a, half, low, x], [A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.M{G.V{3n}, G.A{G.V{1n}, G.V{1n}}}}, A.Even{G.L{0n}, G.M{G.L{2n}, G.V{1n}}, G.V{0n}, G.V{3n}}], G.V{2n},
    G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, (lx, (J.min_is(x, y, xy), Unit{})), {==}),
    A.same([b, half, high, y], [A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.M{G.V{3n}, G.A{G.V{1n}, G.V{1n}}}}, A.Even{G.L{0n}, G.M{G.L{2n}, G.V{1n}}, G.V{0n}, G.V{3n}}],
    G.V{2n}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, (hy, (J.max_is(x, y, xy), Unit{})), {==}))

def step_down(+x: Nat, +y: Nat, +low: Nat, +high: Nat, +half: Nat, +lx: F.Same(low, Nat.mul(x, Nat.add(half, half))), +hy: F.Same(high, Nat.mul(y, Nat.add(half, half))), +less: F.Le(1n+low, high)) ->
    F.Both(F.Same(low, Nat.mul(Nat.min(y, x), Nat.add(half, half))), F.Same(high, Nat.mul(Nat.max(y, x), Nat.add(half, half)))):
  +xy = lower(x, y, low, high, half, lx, hy, less, F.order(x, y))
  +a = Nat.min(y, x)
  +b = Nat.max(y, x)
  (A.same([a, half, low, x], [A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.M{G.V{3n}, G.A{G.V{1n}, G.V{1n}}}}, A.Even{G.L{0n}, G.M{G.L{2n}, G.V{1n}}, G.V{0n}, G.V{3n}}], G.V{2n},
    G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, (lx, (J.min_other(x, y, xy), Unit{})), {==}),
    A.same([b, half, high, y], [A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.M{G.V{3n}, G.A{G.V{1n}, G.V{1n}}}}, A.Even{G.L{0n}, G.M{G.L{2n}, G.V{1n}}, G.V{0n}, G.V{3n}}],
    G.V{2n}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, (hy, (J.max_other(x, y, xy), Unit{})), {==}))

# `t` is the higher tile here and `u` the lower one.
def step_of(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +low: Nat, +high: Nat, -t: P.Spot, -u: P.Spot, these: These(s, ahead, t, u),
    +less: F.Le(1n+low, high)) -> F.Same(low, Nat.mul(P.height(plan, u), Nat.add(half, half))) -> F.Same(high, Nat.mul(P.height(plan, t), Nat.add(half, half))) -> Step(plan, s, ahead, half, low, high):
  match these:
    case Inl{(st, nu)}:
      %st : F.Same(low, Nat.mul(P.height(plan, u), Nat.add(half, half))) -> F.Same(high, Nat.mul(P.height(plan, _), Nat.add(half, half))) -> Step(plan, s, ahead, half, low, high)
      %nu : F.Same(low, Nat.mul(P.height(plan, _), Nat.add(half, half))) -> F.Same(high, Nat.mul(P.height(plan, s), Nat.add(half, half))) -> Step(plan, s, ahead, half, low, high)
      +lu => +ht => step_down(P.height(plan, P.next(s, ahead)), P.height(plan, s), low, high, half, lu, ht, less)
    case Inr{(nt, su)}:
      %nt : F.Same(low, Nat.mul(P.height(plan, u), Nat.add(half, half))) -> F.Same(high, Nat.mul(P.height(plan, _), Nat.add(half, half))) -> Step(plan, s, ahead, half, low, high)
      %su : F.Same(low, Nat.mul(P.height(plan, _), Nat.add(half, half))) -> F.Same(high, Nat.mul(P.height(plan, P.next(s, ahead)), Nat.add(half, half))) -> Step(plan, s, ahead, half, low, high)
      +lu => +ht => step_up(P.height(plan, s), P.height(plan, P.next(s, ahead)), low, high, half, lu, ht, less)

def ends_step(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +second: Bool, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half), +inside: F.Yes(P.inside(s, ahead)), +flat: Flat(plan, s, ahead),
    ends: E.Ends(plan, M.along_x(ahead), second, K.count(s, ahead), K.line_of(s, ahead), half, body, K.past(ahead, half, gone), low, high)) -> Step(plan, s, ahead, half, low, high):
  (_, (+that, (+this, +less))) = ends
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +g = K.past(ahead, half, gone)
  +t = tile_of(s, ahead, second)
  +u = tile_of(s, ahead, Bool.not(second))
  step_of(plan, s, ahead, half, low, high, t, u, these(s, ahead, second, inside), less,
    level_top(plan, x, Bool.not(second), a, b, half, body, g, low, fits, flat_second(plan, s, ahead, t, u, these(s, ahead, second, inside), flat), that),
    level_top(plan, x, second, a, b, half, body, g, high, fits, flat_first(plan, s, ahead, t, u, these(s, ahead, second, inside), flat), this))

def ledge_step(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half), +inside: F.Yes(P.inside(s, ahead)), +flat: Flat(plan, s, ahead),
    ledge: R.LedgeAt(plan, s, ahead, gone, half, body, low, high)) -> Step(plan, s, ahead, half, low, high):
  match ledge:
    case Inl{ends}:
      ends_step(plan, s, ahead, True{}, gone, half, body, low, high, fits, inside, flat, ends)
    case Inr{ends}:
      ends_step(plan, s, ahead, False{}, gone, half, body, low, high, fits, inside, flat, ends)

# ---------------- In the words of the law ----------------

def low_as(plan: P.Plan, +half: Nat, +body: Nat, +low: Nat, +high: Nat, bound: Bounds(plan, half, body, low, high)) -> L.Low(plan, half, body, P.Lift{low, high}):
  match plan:
    case P.Plan{_, _, _, +reach, +steep}:
      F.true(Nat.is_le(high, Nat.add(Nat.add(low, Nat.mul(reach, Nat.add(half, half))), Nat.mul(Nat.min(reach, steep), Nat.add(body, body)))), bound)

def plain_as(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +low: Nat, +high: Nat, step: Step(plan, s, ahead, half, low, high)) -> L.Plain(plan, s, ahead, half, P.Lift{low, high}):
  (one, other) = step
  +h = P.height(plan, s)
  +k = P.height(plan, P.next(s, ahead))
  (A.equal(low, Nat.mul(Nat.min(h, k), Nat.add(half, half)), one), A.equal(high, Nat.mul(Nat.max(h, k), Nat.add(half, half)), other))

def both_no(a: Bool, +b: Bool, no: B.No(a || b)) -> F.Both(F.No(a), F.No(b)):
  match a:
    case True{}:
      Empty.absurd(F.Both(F.No(True{}), F.No(b)), O.false_not_true(Equal.sym(Bool, True{}, False{}, no)))
    case False{}:
      (Unit{}, F.yes(Bool.not(b), B.no_yes(b, no)))

def right.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    both: F.Both(F.Yes(R.Way(plan, s, ahead, gone, half)), R.LedgeAt(plan, s, ahead, gone, half, body, low, high))) ->
    Pair(L.Low(plan, half, body, P.Lift{low, high}), B.No(L.on_ramp(plan, s) || L.on_ramp(plan, P.next(s, ahead))) -> L.Plain(plan, s, ahead, half, P.Lift{low, high})):
  (+yes, +ledge) = both
  +joined = F.yes(L.joined(plan, s, ahead), B.and_left(L.joined(plan, s, ahead), Nat.is_le(gone, Nat.add(half, half)), F.true(R.Way(plan, s, ahead, gone, half), yes)))
  +inside = F.yes(P.inside(s, ahead), I.inside_of(plan, s, ahead, F.true(L.joined(plan, s, ahead), joined)))
  (low_as(plan, half, body, low, high, ledge_low(plan, s, ahead, gone, half, body, low, high, fits, joined, inside, ledge)),
    no => plain_as(plan, s, ahead, half, low, high, ledge_step(plan, s, ahead, gone, half, body, low, high, fits, inside, both_no(L.on_ramp(plan, s), L.on_ramp(plan, P.next(s, ahead)), no), ledge)))

def right(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    lift: L.LiftAt(plan, s, ahead, gone, half, body, P.Lift{low, high})) ->
    Pair(L.Low(plan, half, body, P.Lift{low, high}), B.No(L.on_ramp(plan, s) || L.on_ramp(plan, P.next(s, ahead))) -> L.Plain(plan, s, ahead, half, P.Lift{low, high})):
  right.on(plan, s, ahead, gone, half, body, low, high, fits, R.ledge_of(plan, s, ahead, gone, half, body, low, high, fits, lift))

# The third law.
def lifts(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +fits: F.Le(1n+body, half), lift: P.Lift) ->
    Pair(L.Exactly({M.lift(plan, s, ahead, gone, half, body) == Some{lift} : Maybe<&2, P.Lift>}, L.LiftAt(plan, s, ahead, gone, half, body, lift)),
      L.LiftAt(plan, s, ahead, gone, half, body, lift) ->
        Pair(L.Low(plan, half, body, lift), B.No(L.on_ramp(plan, s) || L.on_ramp(plan, P.next(s, ahead))) -> L.Plain(plan, s, ahead, half, lift))):
  match lift:
    case P.Lift{+low, +high}:
      ((e => R.lift_to(plan, s, ahead, gone, half, body, low, high, fits, e), lift => R.lift_from(plan, s, ahead, gone, half, body, low, high, fits, lift)),
        lift => right(plan, s, ahead, gone, half, body, low, high, fits, lift))
