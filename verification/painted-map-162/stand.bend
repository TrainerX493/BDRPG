import Base
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./subject.bend as M
import ./statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./raise.bend as R
import ./tile.bend as T
import ./shape.bend as C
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

def mid(+half: Nat, +body: Nat) -> L.Near(half, half, body):
  (O.le_add(half, body), O.le_add(half, body))

def center_along(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, hit: R.Hit(half, body, h, back, front, R.lifted(half, h, back, front, body)),
    fits: L.AtMost(body, half)) -> Center(T.Face{True{}, h, back, front}, half, body, R.lifted(half, h, back, front, body)):
  (u, (near, high)) = hit
  ((u, (half, ((near, mid(half, body)), high))), +u => +v => near => _ => R.high(half, body, h, back, front, u, near, fits))

def center_across(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, hit: R.Hit(half, body, h, back, front, R.lifted(half, h, back, front, body)),
    fits: L.AtMost(body, half)) -> Center(T.Face{False{}, h, back, front}, half, body, R.lifted(half, h, back, front, body)):
  (v, (near, high)) = hit
  ((half, (v, ((mid(half, body), near), high))), +u => +v => _ => near => R.high(half, body, h, back, front, v, near, fits))

def center_level(+half: Nat, +body: Nat, +h: Nat, -north: Nat, -south: Nat, level: Pair({north == h : Nat}, {south == h : Nat}), fits: L.AtMost(body, half)) ->
    Center(T.Face{False{}, h, north, south}, half, body, M.level(half, h)):
  (n, s) = level
  %Equal.sym(Nat, north, h, n) : Center(T.Face{False{}, h, _, south}, half, body, M.level(half, h))
  %Equal.sym(Nat, south, h, s) : Center(T.Face{False{}, h, h, _}, half, body, M.level(half, h))
  ((half, (half, ((mid(half, body), mid(half, body)), C.level_at(half, h, half, O.le_add(half, half))))),
    +u => +v => _ => near => N.same_le(L.line(half, h, h, h, v), M.level(half, h), C.level_at(half, h, v, C.across_on(v, half, body, near, fits))))

def center.on(rx: Bool, rz: Bool, +half: Nat, +body: Nat, +h: Nat, +west: Nat, +east: Nat, +north: Nat, +south: Nat,
    level: F.LevelZ(rz, h, north, south), fits: Pair(L.AtMost(body, half), L.AtMost(body, half))) ->
    Center(F.view(rx, True{}, h, west, east, north, south), half, body, M.standing(F.profile_of(rx, rz, west, east, north, south), half, body, h)):
  match rx rz:
    case True{} _:
      (one, other) = fits
      center_along(half, body, h, west, east, R.hit(half, body, h, west, east, one), other)
    case False{} True{}:
      (one, other) = fits
      center_across(half, body, h, north, south, R.hit(half, body, h, north, south, one), other)
    case False{} False{}:
      (one, _) = fits
      center_level(half, body, h, north, south, level({==}), one)

def center(+plan: P.Plan, +s: P.Spot, +half: Nat, +body: Nat, fits: Pair(L.AtMost(body, half), L.AtMost(body, half))) ->
    Center(F.face(plan, s, True{}), half, body, M.standing(M.profile(plan, M.ramps(plan), s), half, body, P.height(plan, s))):
  %Equal.sym(Maybe<&2, M.Profile>, M.profile(plan, M.ramps(plan), s), F.painted_profile(plan, s), F.profile(plan, s)) :
    Center(F.face(plan, s, True{}), half, body, M.standing(_, half, body, P.height(plan, s)))
  center.on(F.ramp_x(plan, s), F.ramp_z(plan, s), half, body, P.height(plan, s), L.toward(plan, s, P.West{}), L.toward(plan, s, P.East{}),
    L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{}), F.level_z(plan, s), fits)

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
    (C.across_on(u, half, body, near1, three), W.stretch(u, half, body, four, near2)), V.near_pair(v, half, body, beside), high)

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
    L.Highest(plan, half, body, L.middle(s, half), M.standing(M.profile(plan, M.ramps(plan), s), half, body, P.height(plan, s))):
  match s:
    case P.Spot{+a, +b}:
      (two, (one, _)) = more
      stand.on(plan, a, b, half, body, M.standing(M.profile(plan, M.ramps(plan), P.Spot{a, b}), half, body, P.height(plan, P.Spot{a, b})), painted, fits, two,
        center(plan, P.Spot{a, b}, half, body, N.two(Bool, Nat.is_le(body, half), True{}, V.narrow(half, body, one))))
