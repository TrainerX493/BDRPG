import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/statements.bend as H
import ../../highest-support-162/order.bend as O
import ../../highest-support-162/proof.bend as Q
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./tile.bend as T
import ./shape.bend as C
import ./face.bend as F
import ./world.bend as W
import ./under.bend as U

# This is where HS1's signed theorem `H.body_rests_on_highest_floor` is used. Nothing below
# names Q, but the law has no proof without that import.

# ---------------- The highest floor of each tile ----------------

def tile_spot(x_axis: Bool, second: Bool, +a: Nat, b: Nat) -> P.Spot:
  U.spot(x_axis, U.nth(second, a), b)

def floors(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, b: Nat, +half: Nat, body: Nat) -> List<&2, S.Patch>:
  M.tile(plan, M.ramps(plan), tile_spot(x_axis, second, a, b), x_axis, U.start(second, half), half, body)

def top_height(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, b: Nat, +half: Nat, +body: Nat, m: Nat) -> Maybe<&2, Nat>:
  S.body_base(floors(plan, x_axis, second, a, b, half, body), Nat.sub(m, body), Nat.add(body, body))

def Tops(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, y: Maybe<&2, Nat>) -> Type:
  T.Top(F.face(plan, tile_spot(x_axis, second, a, b), x_axis), U.start(second, half), half, body, Nat.sub(m, body), y)

def tops(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, fits: L.AtMost(body, half)) ->
    Tops(plan, x_axis, second, a, b, half, body, m, top_height(plan, x_axis, second, a, b, half, body, m)):
  T.top_of(F.face(plan, tile_spot(x_axis, second, a, b), x_axis), floors(plan, x_axis, second, a, b, half, body), U.start(second, half), half, body, Nat.sub(m, body),
    top_height(plan, x_axis, second, a, b, half, body, m),
    F.shape(plan, tile_spot(x_axis, second, a, b), x_axis, U.start(second, half), half, body, fits),
    H.body_rests_on_highest_floor(floors(plan, x_axis, second, a, b, half, body), Nat.sub(m, body), Nat.add(body, body)))

# ---------------- In the words of the law ----------------

def Found(+plan: P.Plan, +half: Nat, +body: Nat, +c: P.Spot, +y: Nat) -> Type:
  Exists(P.Spot, t => Exists(Nat, p => Exists(Nat, q =>
    Pair(L.Under(plan, half, body, c, t, p, q), {L.floor(plan, t, half, p, q) == y : Nat}))))

def narrow(+half: Nat, +body: Nat, fits: L.AtMost(1n+body, half)) -> L.AtMost(body, half):
  O.trans(body, 1n+body, half, O.step_up(body), fits)

def found.at(+plan: P.Plan, +x_axis: Bool, +second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +y: Nat, +u: Nat, +v: Nat,
    painted: B.Yes(P.painted(plan, tile_spot(x_axis, second, a, b))), wide: L.AtMost(body, m), fits: L.AtMost(body, half),
    along: T.Along(U.start(second, half), half, body, Nat.sub(m, body), u), near: Pair(L.Near(v, half, body), L.Near(v, half, body)),
    high: {T.at(F.face(plan, tile_spot(x_axis, second, a, b), x_axis), half, u, v) == y : Nat}) ->
    Found(plan, half, body, U.center(x_axis, a, b, half, m), y):
  (one, other) = near
  (tile_spot(x_axis, second, a, b), (Bool.pick(Nat, x_axis, u, v), (Bool.pick(Nat, x_axis, v, u),
    (U.place(plan, x_axis, second, half, body, a, b, m, u, v, painted, wide, along, (one, C.across_on(v, half, body, other, fits))),
      %F.floor(plan, tile_spot(x_axis, second, a, b), x_axis, half, u, v) : {_ == y : Nat}
        high))))

def near_pair(-v: Nat, -half: Nat, -body: Nat, near: L.Near(v, half, body)) -> Pair(L.Near(v, half, body), L.Near(v, half, body)):
  (one, other) = near
  %one : Pair(Pair({Nat.is_le(v, Nat.add(half, body)) == _ : Bool}, L.AtMost(half, Nat.add(v, body))),
    Pair({Nat.is_le(v, Nat.add(half, body)) == _ : Bool}, L.AtMost(half, Nat.add(v, body))))
  %other : Pair(Pair({Nat.is_le(v, Nat.add(half, body)) == Nat.is_le(v, Nat.add(half, body)) : Bool}, {Nat.is_le(half, Nat.add(v, body)) == _ : Bool}),
    Pair({Nat.is_le(v, Nat.add(half, body)) == Nat.is_le(v, Nat.add(half, body)) : Bool}, {Nat.is_le(half, Nat.add(v, body)) == _ : Bool}))
  (({==}, {==}), ({==}, {==}))

def found(+plan: P.Plan, +x_axis: Bool, +second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +y: Nat,
    painted: B.Yes(P.painted(plan, tile_spot(x_axis, second, a, b))), wide: L.AtMost(body, m), fits: L.AtMost(body, half),
    reach: T.Reach(F.face(plan, tile_spot(x_axis, second, a, b), x_axis), U.start(second, half), half, body, Nat.sub(m, body), y)) ->
    Found(plan, half, body, U.center(x_axis, a, b, half, m), y):
  (+u, (+v, ((along, near), high))) = reach
  found.at(plan, x_axis, second, half, body, a, b, m, y, u, v, painted, wide, fits, along, near_pair(v, half, body, near), high)

def Above(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +y: Nat) -> Type:
  @u: Nat -> @v: Nat -> T.Along(U.start(second, half), half, body, Nat.sub(m, body), u) -> L.Near(v, half, body) ->
    L.AtMost(T.at(F.face(plan, tile_spot(x_axis, second, a, b), x_axis), half, u, v), y)

# A place of this tile under the body is no higher than the tile's answer.
def under_top(+plan: P.Plan, +x_axis: Bool, +second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +y: Nat,
    -t: P.Spot, +p: Nat, +q: Nat, on: U.OnTile(x_axis, second, half, body, a, b, m, t, p, q),
    above: Above(plan, x_axis, second, a, b, half, body, m, y)) -> L.AtMost(L.floor(plan, t, half, p, q), y):
  (same, (along, near)) = on
  %Equal.sym(P.Spot, t, tile_spot(x_axis, second, a, b), same) : L.AtMost(L.floor(plan, _, half, p, q), y)
  %U.floor(plan, tile_spot(x_axis, second, a, b), x_axis, half, p, q) : L.AtMost(_, y)
  above(Bool.pick(Nat, x_axis, p, q), Bool.pick(Nat, x_axis, q, p), along, near)

def not_there(+plan: P.Plan, +x_axis: Bool, +second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat,
    -t: P.Spot, +p: Nat, +q: Nat, on: U.OnTile(x_axis, second, half, body, a, b, m, t, p, q),
    top: Tops(plan, x_axis, second, a, b, half, body, m, None{})) -> Empty:
  (_, (along, near)) = on
  top(Bool.pick(Nat, x_axis, p, q), Bool.pick(Nat, x_axis, q, p), along, near)

# ---------------- Both tiles together ----------------

def max_assoc(+x: Nat, +y: Nat, +z: Nat) -> {Nat.max(Nat.max(x, y), z) == Nat.max(x, Nat.max(y, z)) : Nat}:
  match x y z:
    case 0n _ _:
      {==}
    case 1n+a 0n z:
      {==}
    case 1n+a 1n+b 0n:
      {==}
    case 1n+a 1n+b 1n+c:
      Equal.cong(Nat, Nat, h => 1n+h, Nat.max(Nat.max(a, b), c), Nat.max(a, Nat.max(b, c)), max_assoc(a, b, c))

def none_higher(b: Maybe<&2, Nat>) -> {b == S.higher(None{}, b) : Maybe<&2, Nat>}:
  match b:
    case None{}:
      {==}
    case Some{_}:
      {==}

def higher_assoc(a: Maybe<&2, Nat>, b: Maybe<&2, Nat>, c: Maybe<&2, Nat>) ->
    {S.higher(S.higher(a, b), c) == S.higher(a, S.higher(b, c)) : Maybe<&2, Nat>}:
  match a b c:
    case None{} None{} None{}:
      {==}
    case None{} None{} Some{_}:
      {==}
    case None{} Some{_} None{}:
      {==}
    case None{} Some{_} Some{_}:
      {==}
    case Some{_} None{} None{}:
      {==}
    case Some{_} None{} Some{_}:
      {==}
    case Some{_} Some{_} None{}:
      {==}
    case Some{+x} Some{+y} Some{+z}:
      Equal.cong(Nat, Maybe<&2, Nat>, h => Some{h}, Nat.max(Nat.max(x, y), z), Nat.max(x, Nat.max(y, z)), max_assoc(x, y, z))

def scan_append(xs: List<&2, S.Patch>, +ys: List<&2, S.Patch>, +back: Nat, +front: Nat) ->
    {S.scan(List.append(&2, S.Patch, xs, ys), back, front) == S.higher(S.scan(xs, back, front), S.scan(ys, back, front)) : Maybe<&2, Nat>}:
  match xs:
    case Nil{}:
      none_higher(S.scan(ys, back, front))
    case Con{+r, +rest}:
      %Equal.sym(Maybe<&2, Nat>, S.higher(S.higher(S.one(r, back, front), S.scan(rest, back, front)), S.scan(ys, back, front)),
        S.higher(S.one(r, back, front), S.higher(S.scan(rest, back, front), S.scan(ys, back, front))),
        higher_assoc(S.one(r, back, front), S.scan(rest, back, front), S.scan(ys, back, front))) :
        {S.higher(S.one(r, back, front), S.scan(List.append(&2, S.Patch, rest, ys), back, front)) == _ : Maybe<&2, Nat>}
      Equal.cong(Maybe<&2, Nat>, Maybe<&2, Nat>, h => S.higher(S.one(r, back, front), h), S.scan(List.append(&2, S.Patch, rest, ys), back, front),
        S.higher(S.scan(rest, back, front), S.scan(ys, back, front)), scan_append(rest, ys, back, front))

# ---------------- The highest floor on a way ----------------

# The body is over the way: its center is between the centers of the two tiles.
def Room(-half: Nat, -body: Nat, -m: Nat) -> Type:
  Pair(L.AtMost(body, m), Pair(L.AtMost(half, m), Pair(L.AtMost(m, Nat.add(half, Nat.add(half, half))), L.AtMost(1n+body, half))))

def two_rooms.on(-half: Nat, -body: Nat, -m: Nat, wide: Pair(L.AtMost(body, m), L.AtMost(body, m)), long: Pair(L.AtMost(half, m), L.AtMost(half, m)),
    short: Pair(L.AtMost(m, Nat.add(half, Nat.add(half, half))), L.AtMost(m, Nat.add(half, Nat.add(half, half)))),
    fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) -> Pair(Room(half, body, m), Room(half, body, m)):
  (wide1, wide2) = wide
  (long1, long2) = long
  (short1, short2) = short
  (fits1, fits2) = fits
  ((wide1, (long1, (short1, fits1))), (wide2, (long2, (short2, fits2))))

def two_rooms(-half: Nat, -body: Nat, -m: Nat, room: Room(half, body, m)) -> Pair(Room(half, body, m), Room(half, body, m)):
  (wide, (long, (short, fits))) = room
  two_rooms.on(half, body, m, N.two(Bool, Nat.is_le(body, m), True{}, wide), N.two(Bool, Nat.is_le(half, m), True{}, long),
    N.two(Bool, Nat.is_le(m, Nat.add(half, Nat.add(half, half))), True{}, short), N.two(Bool, Nat.is_le(1n+body, half), True{}, fits))

def seen(+plan: P.Plan, +x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    room: Room(half, body, m), under: L.Under(plan, half, body, U.center(x_axis, a, b, half, m), t, p, q)) ->
    U.Seen(x_axis, half, body, a, b, m, t, p, q):
  (wide, (long, (short, fits))) = room
  U.seen(plan, x_axis, half, body, a, b, m, t, p, q, under, wide, long, short, fits)

def found_in(+plan: P.Plan, +x_axis: Bool, +second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +y: Nat,
    painted: B.Yes(P.painted(plan, tile_spot(x_axis, second, a, b))), room: Room(half, body, m),
    reach: T.Reach(F.face(plan, tile_spot(x_axis, second, a, b), x_axis), U.start(second, half), half, body, Nat.sub(m, body), y)) ->
    Found(plan, half, body, U.center(x_axis, a, b, half, m), y):
  (wide, (_, (_, fits))) = room
  found(plan, x_axis, second, half, body, a, b, m, y, painted, wide, narrow(half, body, fits), reach)

# Every place under the body is no higher than `y`, tile by tile.
def bound_two(+plan: P.Plan, +x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +y: Nat, +z: Nat, +top: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    on: U.Seen(x_axis, half, body, a, b, m, t, p, q), yt: L.AtMost(y, top), zt: L.AtMost(z, top),
    above0: Above(plan, x_axis, False{}, a, b, half, body, m, y), above1: Above(plan, x_axis, True{}, a, b, half, body, m, z)) ->
    L.AtMost(L.floor(plan, t, half, p, q), top):
  match on:
    case Inl{one}:
      O.trans(L.floor(plan, t, half, p, q), y, top, under_top(plan, x_axis, False{}, half, body, a, b, m, y, t, p, q, one, above0), yt)
    case Inr{other}:
      O.trans(L.floor(plan, t, half, p, q), z, top, under_top(plan, x_axis, True{}, half, body, a, b, m, z, t, p, q, other, above1), zt)

def bound_first(+plan: P.Plan, +x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +y: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    on: U.Seen(x_axis, half, body, a, b, m, t, p, q), above: Above(plan, x_axis, False{}, a, b, half, body, m, y),
    none: Tops(plan, x_axis, True{}, a, b, half, body, m, None{})) -> L.AtMost(L.floor(plan, t, half, p, q), y):
  match on:
    case Inl{one}:
      under_top(plan, x_axis, False{}, half, body, a, b, m, y, t, p, q, one, above)
    case Inr{other}:
      Empty.absurd(L.AtMost(L.floor(plan, t, half, p, q), y), not_there(plan, x_axis, True{}, half, body, a, b, m, t, p, q, other, none))

def bound_second(+plan: P.Plan, +x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +y: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    on: U.Seen(x_axis, half, body, a, b, m, t, p, q), above: Above(plan, x_axis, True{}, a, b, half, body, m, y),
    none: Tops(plan, x_axis, False{}, a, b, half, body, m, None{})) -> L.AtMost(L.floor(plan, t, half, p, q), y):
  match on:
    case Inl{one}:
      Empty.absurd(L.AtMost(L.floor(plan, t, half, p, q), y), not_there(plan, x_axis, False{}, half, body, a, b, m, t, p, q, one, none))
    case Inr{other}:
      under_top(plan, x_axis, True{}, half, body, a, b, m, y, t, p, q, other, above)

# ---------------- There is always some floor ----------------

def no_floor.first(+plan: P.Plan, +x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, wide: L.AtMost(body, m), on: L.AtMost(m, Nat.add(half, half)),
    none: Tops(plan, x_axis, False{}, a, b, half, body, m, None{})) -> Empty:
  none(m, half, (on, W.stretch(m, m, body, wide, (O.le_add(m, body), O.le_add(m, body)))), (O.le_add(half, body), O.le_add(half, body)))

def no_floor.second(+plan: P.Plan, +x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +e: Nat, wide: L.AtMost(body, m),
    gap: Pair({Nat.add(Nat.add(half, half), e) == m : Nat}, {Nat.add(Nat.add(half, half), e) == m : Nat}), short: L.AtMost(m, Nat.add(half, Nat.add(half, half))),
    none: Tops(plan, x_axis, True{}, a, b, half, body, m, None{})) -> Empty:
  (one, other) = gap
  +w = Nat.add(half, half)
  none(e, half,
    (O.trans(e, half, w, N.cancel(w, e, half,
        %G.add_comm(half, w) : L.AtMost(Nat.add(w, e), _)
        %Equal.sym(Nat, Nat.add(w, e), m, one) : L.AtMost(_, Nat.add(half, w))
          short), O.le_add(half, half)),
      %Equal.sym(Nat, Nat.add(w, e), m, other) : W.Stretch(_, m, body)
        W.stretch(m, m, body, wide, (O.le_add(m, body), O.le_add(m, body)))),
    (O.le_add(half, body), O.le_add(half, body)))

def no_floor.on(+plan: P.Plan, +x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, room: Room(half, body, m),
    c: Or(B.Yes(Nat.is_le(m, Nat.add(half, half))), B.No(Nat.is_le(m, Nat.add(half, half)))),
    none0: Tops(plan, x_axis, False{}, a, b, half, body, m, None{}), none1: Tops(plan, x_axis, True{}, a, b, half, body, m, None{})) -> Empty:
  match room:
    case (wide, (_, (short, _))):
      match c:
        case Inl{yes}:
          no_floor.first(plan, x_axis, half, body, a, b, m, wide, yes, none0)
        case Inr{no}:
          no_floor.second(plan, x_axis, half, body, a, b, m, Nat.sub(m, Nat.add(half, half)), wide,
            N.two(Nat, Nat.add(Nat.add(half, half), Nat.sub(m, Nat.add(half, half))), m, N.gap(Nat.add(half, half), m, O.total(m, Nat.add(half, half), no))), short, none1)

# ---------------- The answer for the way ----------------

def OnWay(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, y: Maybe<&2, Nat>) -> Type:
  match y:
    case None{}:
      Empty
    case Some{+y}:
      L.Highest(plan, half, body, U.center(x_axis, a, b, half, m), y)

def found_max(+plan: P.Plan, +half: Nat, +body: Nat, -c: P.Spot, +y: Nat, +z: Nat, +top: Nat, pick: Or({top == y : Nat}, {top == z : Nat}),
    one: Found(plan, half, body, c, y), other: Found(plan, half, body, c, z)) -> Found(plan, half, body, c, top):
  match pick:
    case Inl{e}:
      %Equal.sym(Nat, top, y, e) : Found(plan, half, body, c, _)
      one
    case Inr{e}:
      %Equal.sym(Nat, top, z, e) : Found(plan, half, body, c, _)
      other

def on_way.on(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat,
    y0: Maybe<&2, Nat>, y1: Maybe<&2, Nat>, rooms: Pair(Pair(Room(half, body, m), Room(half, body, m)), Room(half, body, m)),
    painted0: B.Yes(P.painted(plan, tile_spot(x_axis, False{}, a, b))), painted1: B.Yes(P.painted(plan, tile_spot(x_axis, True{}, a, b))),
    top0: Tops(plan, x_axis, False{}, a, b, half, body, m, y0), top1: Tops(plan, x_axis, True{}, a, b, half, body, m, y1)) ->
    OnWay(plan, x_axis, a, b, half, body, m, S.higher(y0, y1)):
  match y0 y1:
    case None{} None{}:
      (_, room) = rooms
      no_floor.on(plan, x_axis, half, body, a, b, m, room, B.either(Nat.is_le(m, Nat.add(half, half))), top0, top1)
    case Some{+y} None{}:
      ((room, _), other) = rooms
      (reach, above) = top0
      (found_in(plan, x_axis, False{}, half, body, a, b, m, y, painted0, room, reach),
        +t => +p => +q => under => bound_first(plan, x_axis, half, body, a, b, m, y, t, p, q, seen(plan, x_axis, half, body, a, b, m, t, p, q, other, under), above, top1))
    case None{} Some{+z}:
      ((room, _), other) = rooms
      (reach, above) = top1
      (found_in(plan, x_axis, True{}, half, body, a, b, m, z, painted1, room, reach),
        +t => +p => +q => under => bound_second(plan, x_axis, half, body, a, b, m, z, t, p, q, seen(plan, x_axis, half, body, a, b, m, t, p, q, other, under), above, top0))
    case Some{+y} Some{+z}:
      ((room, room2), other) = rooms
      (reach0, above0) = top0
      (reach1, above1) = top1
      +top = Nat.max(y, z)
      (found_max(plan, half, body, U.center(x_axis, a, b, half, m), y, z, top, O.max_pick(y, z),
          found_in(plan, x_axis, False{}, half, body, a, b, m, y, painted0, room, reach0),
          found_in(plan, x_axis, True{}, half, body, a, b, m, z, painted1, room2, reach1)),
        +t => +p => +q => under => bound_two(plan, x_axis, half, body, a, b, m, y, z, top, t, p, q,
          seen(plan, x_axis, half, body, a, b, m, t, p, q, other, under), O.le_max_l(y, z), O.le_max_r(y, z), above0, above1))
