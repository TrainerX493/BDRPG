import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./at.bend as Q
import ./tile.bend as T
import ./spot.bend as X
import ./fan.bend as Z
import ./face.bend as C
import ./low.bend as W

# The height that the model finds at one place of a tile is the height of the painted floor there.

# ---------------- One quarter ----------------

def slope_is(+half: Nat, +h: Nat, +side: Nat, +corner: Nat, +u: Nat, +v: Nat, +y: Nat, +vu: F.Le(v, u),
    +e: F.Same(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(u, v)), Nat.mul(side, v))), Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(side, u)), Nat.mul(corner, v)))) ->
    F.Same(M.slope(half, h, side, corner, u, v), y):
  +d = Nat.sub(u, v)
  +gap = Q.gap(v, u, vu)
  +down = Nat.add(Nat.mul(h, d), Nat.mul(Nat.add(h, h), v))
  +up = Nat.add(Nat.add(M.level(half, h), Nat.mul(side, d)), Nat.mul(corner, v))
  +le = A.le([h, half, side, d, corner, v, y, u], [A.Hint{G.L{1n}, G.A{G.V{6n}, G.A{G.M{G.V{0n}, G.A{G.V{7n}, G.V{5n}}}, G.M{G.V{2n}, G.V{5n}}}},
    G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{7n}}}, G.M{G.V{4n}, G.V{5n}}}}, A.Hint{G.V{0n}, G.A{G.V{5n}, G.V{3n}}, G.V{7n}},
    A.Hint{G.V{2n}, G.V{7n}, G.A{G.V{5n}, G.V{3n}}}], G.A{G.M{G.V{0n}, G.V{3n}}, G.M{G.A{G.V{0n}, G.V{0n}}, G.V{5n}}},
    G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}, 0n, G.V{6n},
    (A.up(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(u, v)), Nat.mul(side, v))), Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(side, u)), Nat.mul(corner, v)), e),
    (A.up(Nat.add(v, d), u, gap), (A.down(Nat.add(v, d), u, gap), Unit{}))), {==})
  +rest = Nat.sub(up, down)
  +back = Q.gap(down, up, le)
  A.same([y, rest, h, d, v, half, side, corner, u], [A.Even{G.L{1n}, G.L{0n}, G.A{G.A{G.M{G.V{2n}, G.V{3n}}, G.M{G.A{G.V{2n}, G.V{2n}}, G.V{4n}}}, G.V{1n}},
    G.A{G.A{G.M{G.V{2n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{6n}, G.V{3n}}}, G.M{G.V{7n}, G.V{4n}}}},
    A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.A{G.M{G.V{2n}, G.A{G.V{8n}, G.V{4n}}}, G.M{G.V{6n}, G.V{4n}}}},
    G.A{G.A{G.M{G.V{2n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{6n}, G.V{8n}}}, G.M{G.V{7n}, G.V{4n}}}}, A.Even{G.V{6n}, G.V{2n}, G.A{G.V{4n}, G.V{3n}}, G.V{8n}}], G.V{1n},
    G.V{0n}, 0n, (back, (e, (gap, Unit{}))), {==})

def quarter_is(+half: Nat, +h: Nat, +end: Nat, +side: Nat, +corner: Nat, +a: Nat, +b: Nat, +as: F.Le(a, half), +bs: F.Le(b, half), c: F.One(F.Le(a, b), F.No(Nat.is_le(a, b)))) ->
    F.Same(M.quarter_floor(half, h, end, side, corner, a, b), Q.quarter(half, h, end, side, corner, a, b)):
  match c:
    case Inl{+ab}:
      +y = Q.quarter(half, h, end, side, corner, a, b)
      +one = M.slope(half, h, side, corner, b, a)
      +other = M.slope(half, h, end, corner, a, b)
      +f = M.quarter_floor(half, h, end, side, corner, a, b)
      A.same([y, f, one], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n,
        (Q.pick_yes(Nat.is_le(a, b), one, other, ab), (slope_is(half, h, side, corner, b, a, y, ab, Q.beside(half, h, end, side, corner, a, b, ab, bs)), Unit{})), {==})
    case Inr{+no}:
      +y = Q.quarter(half, h, end, side, corner, a, b)
      +one = M.slope(half, h, side, corner, b, a)
      +other = M.slope(half, h, end, corner, a, b)
      +f = M.quarter_floor(half, h, end, side, corner, a, b)
      +ba = Z.later(a, b, no)
      A.same([y, f, other], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n,
        (Q.pick_no(Nat.is_le(a, b), one, other, no), (slope_is(half, h, end, corner, a, b, y, ba, Q.out(half, h, end, side, corner, a, b, ba, as)), Unit{})), {==})

# ---------------- The quarter that a place is in ----------------

# Steps from the center line, for a place `p` steps from the tile's edge.
def steps(+half: Nat, +p: Nat, after: Bool) -> Nat:
  Bool.pick(Nat, after, Nat.sub(p, half), Nat.sub(half, p))

def Is(+b: Bool, after: Bool) -> Data:
  F.Yes(Bool.pick(Bool, after, b, Bool.not(b)))

def side_of(+half: Nat, +p: Nat, +pw: F.Le(p, Nat.add(half, half)), after: Bool, +same: Is(Nat.is_le(half, p), after)) -> F.Both(F.Le(steps(half, p, after), half), F.Same(X.place(Bool.not(after), half, steps(half, p, after)), p)):
  match after:
    case True{}:
      +a = Nat.sub(p, half)
      +gap = Q.gap(half, p, same)
      (A.le([half, a, p], [A.Hint{G.L{1n}, G.A{G.V{0n}, G.V{1n}}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{0n}, G.V{0n}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
        (A.up(Nat.add(half, a), p, gap), (pw, Unit{})), {==}), A.same([p, half, a], [A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.V{2n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}},
        G.V{0n}, 0n, (gap, Unit{}), {==}))
    case False{}:
      +a = Nat.sub(half, p)
      +ph = Z.later(half, p, same)
      +gap = Q.gap(p, half, ph)
      +le = A.le([half, a, p], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.V{2n}, (A.up(Nat.add(p, a), half, gap), Unit{}), {==})
      +b = Nat.sub(half, a)
      +gap2 = Q.gap(a, half, le)
      (le, A.same([p, b, a, half], [A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.V{2n}}, G.V{3n}}, A.Even{G.L{1n}, G.L{0n}, G.A{G.V{2n}, G.V{1n}}, G.V{3n}}], G.V{1n}, G.V{0n},
        0n, (gap, (gap2, Unit{})), {==}))

def is_own(b: Bool) -> Is(b, b):
  match b:
    case True{}:
      Unit{}
    case False{}:
      Unit{}

# The quarter of a painted shape, east or west and south or north of the center.
def shape_part(+shape: M.Shape, +half: Nat, +h: Nat, +east: Bool, +south: Bool, +a: Nat, +b: Nat) -> Nat:
  +view = M.view(shape, True{})
  M.quarter_floor(half, h, T.end(view, Bool.not(east)), T.side(view, Bool.not(south)), T.corner(view, Bool.not(east), Bool.not(south)), a, b)

def quarter_picked(shape: M.Shape, east: Bool, +south: Bool, +half: Nat, +h: Nat, +p: Nat, +q: Nat) -> Nat:
  match shape:
    case M.Shape{+west, +back, +north, +front, nw, ne, sw, se}:
      Bool.pick(Nat, east,
        Bool.pick(Nat, south, M.quarter_floor(half, h, back, front, se, Nat.sub(p, half), Nat.sub(q, half)), M.quarter_floor(half, h, back, north, ne, Nat.sub(p, half), Nat.sub(half, q))),
        Bool.pick(Nat, south, M.quarter_floor(half, h, west, front, sw, Nat.sub(half, p), Nat.sub(q, half)), M.quarter_floor(half, h, west, north, nw, Nat.sub(half, p), Nat.sub(half, q))))

def picked_is(shape: M.Shape, east: Bool, south: Bool, +half: Nat, +h: Nat, +p: Nat, +q: Nat) ->
    {quarter_picked(shape, east, south, half, h, p, q) == shape_part(shape, half, h, east, south, steps(half, p, east), steps(half, q, south)) : Nat}:
  match shape east south:
    case M.Shape{_, _, _, _, _, _, _, _} True{} True{}:
      {==}
    case M.Shape{_, _, _, _, _, _, _, _} True{} False{}:
      {==}
    case M.Shape{_, _, _, _, _, _, _, _} False{} True{}:
      {==}
    case M.Shape{_, _, _, _, _, _, _, _} False{} False{}:
      {==}

def surface_is(shape: M.Shape, +half: Nat, +h: Nat, +p: Nat, +q: Nat) ->
    {M.surface(Some{shape}, half, h, p, q) == quarter_picked(shape, Nat.is_le(half, p), Nat.is_le(half, q), half, h, p, q) : Nat}:
  match shape:
    case M.Shape{_, _, _, _, _, _, _, _}:
      {==}

def painted.at(+shape: M.Shape, +half: Nat, +h: Nat, +p: Nat, +q: Nat, +east: Bool, +south: Bool, ps: F.Both(F.Le(steps(half, p, east), half), F.Same(X.place(Bool.not(east), half, steps(half, p, east)), p)),
    qs: F.Both(F.Le(steps(half, q, south), half), F.Same(X.place(Bool.not(south), half, steps(half, q, south)), q))) ->
    F.Same(shape_part(shape, half, h, east, south, steps(half, p, east), steps(half, q, south)), T.at(T.Face{h, M.view(shape, True{})}, half, p, q)):
  (+as, +ep) = ps
  (+bs, +eq) = qs
  +view = M.view(shape, True{})
  +a = steps(half, p, east)
  +b = steps(half, q, south)
  +behind = Bool.not(east)
  +left = Bool.not(south)
  %A.equal(X.place(behind, half, a), p, ep) : F.Same(shape_part(shape, half, h, east, south, a, b), T.at(T.Face{h, view}, half, _, q))
  %A.equal(X.place(left, half, b), q, eq) : F.Same(shape_part(shape, half, h, east, south, a, b), T.at(T.Face{h, view}, half, X.place(behind, half, a), _))
  +one = shape_part(shape, half, h, east, south, a, b)
  +other = T.part(view, behind, left, half, h, a, b)
  +y = T.at(T.Face{h, view}, half, X.place(behind, half, a), X.place(left, half, b))
  A.same([y, one, other], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}}], G.V{1n}, G.V{0n}, 0n,
    (quarter_is(half, h, T.end(view, behind), T.side(view, left), T.corner(view, behind, left), a, b, as, bs, F.order(a, b)),
    (X.at_place(view, behind, left, half, h, a, b, as, bs), Unit{})), {==})

# ---------------- The whole tile ----------------

def tile_height(+plan: P.Plan, +s: P.Spot, +half: Nat, +p: Nat, +q: Nat) -> Nat:
  T.at(C.face(plan, s, True{}), half, p, q)

def ramped(+shape: M.Shape, +half: Nat, +h: Nat, +p: Nat, +q: Nat, +pw: F.Le(p, Nat.add(half, half)), +qw: F.Le(q, Nat.add(half, half))) ->
    F.Same(M.surface(Some{shape}, half, h, p, q), T.at(T.Face{h, M.view(shape, True{})}, half, p, q)):
  +east = Nat.is_le(half, p)
  +south = Nat.is_le(half, q)
  +y = T.at(T.Face{h, M.view(shape, True{})}, half, p, q)
  %Equal.sym(Nat, M.surface(Some{shape}, half, h, p, q), quarter_picked(shape, east, south, half, h, p, q), surface_is(shape, half, h, p, q)) : F.Same(_, y)
  %Equal.sym(Nat, quarter_picked(shape, east, south, half, h, p, q), shape_part(shape, half, h, east, south, steps(half, p, east), steps(half, q, south)), picked_is(shape, east, south, half, h, p, q)) : F.Same(_, y)
  painted.at(shape, half, h, p, q, east, south, side_of(half, p, pw, east, is_own(east)), side_of(half, q, qw, south, is_own(south)))

def level.at(+half: Nat, +h: Nat, +p: Nat, +q: Nat, +east: Bool, +south: Bool, ps: F.Both(F.Le(steps(half, p, east), half), F.Same(X.place(Bool.not(east), half, steps(half, p, east)), p)),
    qs: F.Both(F.Le(steps(half, q, south), half), F.Same(X.place(Bool.not(south), half, steps(half, q, south)), q))) ->
    F.Same(T.at(T.Face{h, M.view(C.level_shape(h), True{})}, half, p, q), Nat.mul(h, Nat.add(half, half))):
  (+as, +ep) = ps
  (+bs, +eq) = qs
  +top = Nat.mul(h, Nat.add(half, half))
  +view = M.view(C.level_shape(h), True{})
  +a = steps(half, p, east)
  +b = steps(half, q, south)
  %A.equal(X.place(Bool.not(east), half, a), p, ep) : F.Same(T.at(T.Face{h, view}, half, _, q), top)
  %A.equal(X.place(Bool.not(south), half, b), q, eq) : F.Same(T.at(T.Face{h, view}, half, X.place(Bool.not(east), half, a), _), top)
  W.level_place(True{}, half, h, Bool.not(east), Bool.not(south), a, b, as, bs)

def level(+half: Nat, +h: Nat, +p: Nat, +q: Nat, +pw: F.Le(p, Nat.add(half, half)), +qw: F.Le(q, Nat.add(half, half))) ->
    F.Same(M.level(half, h), T.at(T.Face{h, M.view(C.level_shape(h), True{})}, half, p, q)):
  +east = Nat.is_le(half, p)
  +south = Nat.is_le(half, q)
  +y = T.at(T.Face{h, M.view(C.level_shape(h), True{})}, half, p, q)
  +top = Nat.mul(h, Nat.add(half, half))
  A.same([y, h, half], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.M{G.V{1n}, G.A{G.V{2n}, G.V{2n}}}}], G.M{G.V{1n}, G.A{G.V{2n}, G.V{2n}}}, G.V{0n}, 0n,
    (level.at(half, h, p, q, east, south, side_of(half, p, pw, east, is_own(east)), side_of(half, q, qw, south, is_own(south))), Unit{}), {==})

def either.on(any: Bool, +shape: M.Shape, +half: Nat, +h: Nat, +p: Nat, +q: Nat, +pw: F.Le(p, Nat.add(half, half)), +qw: F.Le(q, Nat.add(half, half)), flat: F.No(any) -> {shape == C.level_shape(h) : M.Shape}) ->
    F.Same(M.surface(Bool.pick(Maybe<&2, M.Shape>, any, Some{shape}, None{}), half, h, p, q), T.at(T.Face{h, M.view(shape, True{})}, half, p, q)):
  match any:
    case True{}:
      ramped(shape, half, h, p, q, pw, qw)
    case False{}:
      %Equal.sym(M.Shape, shape, C.level_shape(h), flat(Unit{})) : F.Same(M.level(half, h), T.at(T.Face{h, M.view(_, True{})}, half, p, q))
      level(half, h, p, q, pw, qw)

# The model's height at this place is the height of the painted floor.
def surface(+plan: P.Plan, +s: P.Spot, +half: Nat, +p: Nat, +q: Nat, +pw: F.Le(p, Nat.add(half, half)), +qw: F.Le(q, Nat.add(half, half))) ->
    F.Same(M.surface(M.shape(plan, M.ramps(plan), s), half, P.height(plan, s), p, q), L.floor(plan, s, half, p, q)):
  +h = P.height(plan, s)
  %C.floor(plan, s, True{}, half, p, q) : F.Same(M.surface(M.shape(plan, M.ramps(plan), s), half, h, p, q), _)
  %Equal.sym(Maybe<&2, M.Shape>, M.shape(plan, M.ramps(plan), s), Bool.pick(Maybe<&2, M.Shape>, C.any_ramp(plan, s), Some{C.painted_shape(plan, s)}, None{}), C.modeled(plan, s)) :
    F.Same(M.surface(_, half, h, p, q), T.at(C.face(plan, s, True{}), half, p, q))
  either.on(C.any_ramp(plan, s), C.painted_shape(plan, s), half, h, p, q, pw, qw, no => C.level_shapes(plan, s, no))
