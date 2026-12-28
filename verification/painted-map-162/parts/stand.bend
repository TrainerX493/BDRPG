import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as Z
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./tile.bend as T
import ./spot.bend as X
import ./turn.bend as D
import ./lift.bend as C
import ./face.bend as F
import ./world.bend as W
import ./under.bend as U
import ./way.bend as V

# ---------------- Standing at the center of a tile ----------------

# `y` is the highest floor within reach of the center of the tile.
def Center(-f: T.Face, -half: Nat, -body: Nat, -y: Nat) -> Type:
  Pair(
    Exists(Nat, u => Exists(Nat, v => Pair(Pair(L.Near(u, half, body), L.Near(v, half, body)), {T.at(f, half, u, v) == y : Nat}))),
    @u: Nat -> @v: Nat -> L.Near(u, half, body) -> L.Near(v, half, body) -> L.AtMost(T.at(f, half, u, v), y))

def center_some(+view: M.View, +half: Nat, +body: Nat, +h: Nat, +fits: Z.Le(body, half), top: C.Top(half, body, h, view)) ->
    Exists(Nat, u => Exists(Nat, v => Pair(Pair(L.Near(u, half, body), L.Near(v, half, body)), {T.at(T.Face{h, view}, half, u, v) == C.lifted(half, body, h, view) : Nat}))):
  (+behind, (+left, (+a, (+b, (+as, (+bs, +high)))))) = top
  +u = X.place(behind, half, a)
  +v = X.place(left, half, b)
  +one = T.at(T.Face{h, view}, half, u, v)
  +two = T.part(view, behind, left, half, h, a, b)
  +y = C.lifted(half, body, h, view)
  (u, (v, ((D.place_near(behind, half, body, a, as, fits), D.place_near(left, half, body, b, bs, fits)),
    A.equal(one, y, A.same([y, one, two], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n,
      (X.at_place(view, behind, left, half, h, a, b, A.trans(a, body, half, as, fits), A.trans(b, body, half, bs, fits)), (high, Unit{})), {==})))))

def center_all(+view: M.View, +half: Nat, +body: Nat, +h: Nat, +u: Nat, +v: Nat, +fits: Z.Le(body, half), us: D.Steps(half, body, u), vs: D.Steps(half, body, v)) ->
    L.AtMost(T.at(T.Face{h, view}, half, u, v), C.lifted(half, body, h, view)):
  (+behind, (+a, (+as, +eu))) = us
  (+left, (+b, (+bs, +ev))) = vs
  +y = C.lifted(half, body, h, view)
  +one = T.at(T.Face{h, view}, half, X.place(behind, half, a), X.place(left, half, b))
  +two = T.part(view, behind, left, half, h, a, b)
  %A.equal(X.place(behind, half, a), u, eu) : L.AtMost(T.at(T.Face{h, view}, half, _, v), y)
  %A.equal(X.place(left, half, b), v, ev) : L.AtMost(T.at(T.Face{h, view}, half, X.place(behind, half, a), _), y)
  Z.true(Nat.is_le(one, y), A.le([y, one, two], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
    (A.up(one, two, X.at_place(view, behind, left, half, h, a, b, A.trans(a, body, half, as, fits), A.trans(b, body, half, bs, fits))),
    (C.under_top(half, body, h, view, behind, left, a, b, as, bs, fits), Unit{})), {==}))

def center_of(+view: M.View, +half: Nat, +body: Nat, +h: Nat, +fits: Z.Le(body, half)) -> Center(T.Face{h, view}, half, body, C.lifted(half, body, h, view)):
  (center_some(view, half, body, h, fits, C.top(half, body, h, view, fits)),
    +u => +v => near => beside => center_all(view, half, body, h, u, v, fits, D.steps_near(half, body, u, near), D.steps_near(half, body, v, beside)))

# With or without a ramp, the model lifts the body that far.
def standing_is.on(any: Bool, +shape: M.Shape, +half: Nat, +body: Nat, +h: Nat, level: Z.No(any) -> {shape == F.level_shape(h) : M.Shape}) ->
    {M.standing(Bool.pick(Maybe<&2, M.Shape>, any, Some{shape}, None{}), half, body, h) == C.lifted(half, body, h, M.view(shape, True{})) : Nat}:
  match any:
    case True{}:
      {==}
    case False{}:
      %Equal.sym(M.Shape, shape, F.level_shape(h), level(Unit{})) : {M.level(half, h) == C.lifted(half, body, h, M.view(_, True{})) : Nat}
      Equal.sym(Nat, C.lifted(half, body, h, C.level_view(h)), M.level(half, h), A.equal(C.lifted(half, body, h, C.level_view(h)), M.level(half, h), C.level_top(half, body, h)))

def standing_is(+plan: P.Plan, +s: P.Spot, +half: Nat, +body: Nat) ->
    {M.standing(M.shape(plan, M.ramps(plan), s), half, body, P.height(plan, s)) == C.lifted(half, body, P.height(plan, s), F.seen(plan, s, True{})) : Nat}:
  +h = P.height(plan, s)
  %Equal.sym(Maybe<&2, M.Shape>, M.shape(plan, M.ramps(plan), s), Bool.pick(Maybe<&2, M.Shape>, F.any_ramp(plan, s), Some{F.painted_shape(plan, s)}, None{}), F.modeled(plan, s)) :
    {M.standing(_, half, body, h) == C.lifted(half, body, h, F.seen(plan, s, True{})) : Nat}
  standing_is.on(F.any_ramp(plan, s), F.painted_shape(plan, s), half, body, h, no => F.level_shapes(plan, s, no))

def center(+plan: P.Plan, +s: P.Spot, +half: Nat, +body: Nat, fits: L.AtMost(body, half)) ->
    Center(F.face(plan, s, True{}), half, body, M.standing(M.shape(plan, M.ramps(plan), s), half, body, P.height(plan, s))):
  %Equal.sym(Nat, M.standing(M.shape(plan, M.ramps(plan), s), half, body, P.height(plan, s)), C.lifted(half, body, P.height(plan, s), F.seen(plan, s, True{})), standing_is(plan, s, half, body)) :
    Center(F.face(plan, s, True{}), half, body, _)
  center_of(F.seen(plan, s, True{}), half, body, P.height(plan, s), Z.yes(Nat.is_le(body, half), fits))

# ---------------- In the words of the law ----------------

def home_room(+half: Nat, +body: Nat, fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) -> V.Room(half, body, half):
  (one, other) = fits
  (V.narrow(half, body, one), (O.refl(half), (O.le_add(half, Nat.add(half, half)), other)))

# The next tile is out of reach from the center of this one.
def next_away(+half: Nat, +body: Nat, +u: Nat, on: L.Near(Nat.add(Nat.add(half, half), u), half, body), fits: L.AtMost(1n+body, half)) -> Empty:
  (one, _) = on
  W.too_wide(half, body, fits, N.cancel(half, half, body,
    O.trans(Nat.add(half, half), Nat.add(Nat.add(half, half), u), Nat.add(half, body), O.le_add(Nat.add(half, half), u), one)))

def stand_bound(+plan: P.Plan, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +y: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    on: U.Seen(True{}, half, body, a, b, half, t, p, q), fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)),
    above: @u: Nat -> @v: Nat -> L.Near(u, half, body) -> L.Near(v, half, body) -> L.AtMost(T.at(F.face(plan, P.Spot{a, b}, True{}), half, u, v), y)) ->
    L.AtMost(L.floor(plan, t, half, p, q), y):
  match on:
    case Inl{(same, ((_, stretch), near))}:
      (one, _) = fits
      %Equal.sym(P.Spot, t, P.Spot{a, b}, same) : L.AtMost(L.floor(plan, _, half, p, q), y)
      %F.floor(plan, P.Spot{a, b}, True{}, half, p, q) : L.AtMost(_, y)
      above(p, q, W.unstretch(p, half, body, V.narrow(half, body, one), stretch), near)
    case Inr{(_, ((_, stretch), _))}:
      (one, other) = fits
      Empty.absurd(L.AtMost(L.floor(plan, t, half, p, q), y),
        next_away(half, body, p, W.unstretch(Nat.add(Nat.add(half, half), p), half, body, V.narrow(half, body, one), stretch), other))

def stand_found.at(+plan: P.Plan, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +y: Nat, +u: Nat, +v: Nat, painted: B.Yes(P.painted(plan, P.Spot{a, b})),
    fits: Pair(L.AtMost(body, half), L.AtMost(body, half)), more: Pair(L.AtMost(body, half), L.AtMost(body, half)), near: Pair(L.Near(u, half, body), L.Near(u, half, body)), beside: L.Near(v, half, body),
    high: {T.at(F.face(plan, P.Spot{a, b}, True{}), half, u, v) == y : Nat}) -> V.Found(plan, half, body, U.center(True{}, a, b, half, half), y):
  (one, other) = fits
  (three, four) = more
  (near1, near2) = near
  V.found.at(plan, True{}, False{}, half, body, a, b, half, y, u, v, painted, one, other,
    (W.across_on(u, half, body, near1, three), W.stretch(u, half, body, four, near2)), V.near_pair(v, half, body, beside), high)

def stand_found(+plan: P.Plan, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +y: Nat, painted: B.Yes(P.painted(plan, P.Spot{a, b})), fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)),
    some: Exists(Nat, u => Exists(Nat, v => Pair(Pair(L.Near(u, half, body), L.Near(v, half, body)), {T.at(F.face(plan, P.Spot{a, b}, True{}), half, u, v) == y : Nat})))) ->
    V.Found(plan, half, body, U.center(True{}, a, b, half, half), y):
  (one, other) = fits
  (+u, (+v, ((near, beside), high))) = some
  stand_found.at(plan, a, b, half, body, y, u, v, painted, N.two(Bool, Nat.is_le(body, half), True{}, V.narrow(half, body, one)), N.two(Bool, Nat.is_le(body, half), True{}, V.narrow(half, body, other)),
    V.near_pair(u, half, body, near), beside, high)

def stand.on(+plan: P.Plan, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +y: Nat, painted: B.Yes(P.painted(plan, P.Spot{a, b})),
    fits: Pair(Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)), Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))),
    fits2: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)), top: Center(F.face(plan, P.Spot{a, b}, True{}), half, body, y)) ->
    L.Highest(plan, half, body, U.center(True{}, a, b, half, half), y):
  (one, two) = fits
  (some, above) = top
  (stand_found(plan, a, b, half, body, y, painted, one, some),
    +t => +p => +q => under => stand_bound(plan, a, b, half, body, y, t, p, q,
      V.seen(plan, True{}, half, body, a, b, half, t, p, q, home_room(half, body, two), under), fits2, above))

def standing(+plan: P.Plan, s: P.Spot, +half: Nat, +body: Nat, painted: B.Yes(P.painted(plan, s)),
    fits: Pair(Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)), Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))),
    more: Pair(Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)), Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)))) ->
    L.Highest(plan, half, body, L.middle(s, half), M.standing(M.shape(plan, M.ramps(plan), s), half, body, P.height(plan, s))):
  match s:
    case P.Spot{+a, +b}:
      (two, (one, _)) = more
      stand.on(plan, a, b, half, body, M.standing(M.shape(plan, M.ramps(plan), P.Spot{a, b}), half, body, P.height(plan, P.Spot{a, b})), painted, fits, two,
        center(plan, P.Spot{a, b}, half, body, V.narrow(half, body, one)))
