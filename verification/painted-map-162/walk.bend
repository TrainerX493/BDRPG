import Base
import ../highest-support-162/subject.bend as S
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./subject.bend as M
import ./statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./sides.bend as D
import ./under.bend as U
import ./way.bend as V

# ---------------- The four directions ----------------

# The model's answer on the way, wherever the player's center is.
def Is(+plan: P.Plan, +half: Nat, +body: Nat, +c: P.Spot, y: Maybe<&2, Nat>) -> Type:
  match y:
    case None{}:
      Empty
    case Some{+y}:
      L.Highest(plan, half, body, c, y)

def three_rooms.on(-half: Nat, -body: Nat, -m: Nat, rooms: Pair(V.Room(half, body, m), V.Room(half, body, m))) ->
    Pair(Pair(V.Room(half, body, m), V.Room(half, body, m)), V.Room(half, body, m)):
  (one, other) = rooms
  (V.two_rooms(half, body, m, one), other)

def three_rooms(-half: Nat, -body: Nat, -m: Nat, room: V.Room(half, body, m)) ->
    Pair(Pair(V.Room(half, body, m), V.Room(half, body, m)), V.Room(half, body, m)):
  three_rooms.on(half, body, m, V.two_rooms(half, body, m, room))

def is_way(+plan: P.Plan, -x_axis: Bool, -a: Nat, -b: Nat, +half: Nat, +body: Nat, -m: Nat, y: Maybe<&2, Nat>, on: V.OnWay(plan, x_axis, a, b, half, body, m, y)) ->
    Is(plan, half, body, U.center(x_axis, a, b, half, m), y):
  match y:
    case None{}:
      on
    case Some{_}:
      on

def both_floors(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat) -> List<&2, S.Patch>:
  List.append(&2, S.Patch, V.floors(plan, x_axis, False{}, a, b, half, body), V.floors(plan, x_axis, True{}, a, b, half, body))

def way(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat,
    painted0: B.Yes(P.painted(plan, V.tile_spot(x_axis, False{}, a, b))), painted1: B.Yes(P.painted(plan, V.tile_spot(x_axis, True{}, a, b))),
    room: V.Room(half, body, m), fits: Pair(L.AtMost(body, half), L.AtMost(body, half))) ->
    Is(plan, half, body, U.center(x_axis, a, b, half, m), S.body_base(both_floors(plan, x_axis, a, b, half, body), Nat.sub(m, body), Nat.add(body, body))):
  (one, other) = fits
  +back = Nat.sub(m, body)
  %Equal.sym(Maybe<&2, Nat>, S.body_base(both_floors(plan, x_axis, a, b, half, body), back, Nat.add(body, body)),
    S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, m), V.top_height(plan, x_axis, True{}, a, b, half, body, m)),
    V.scan_append(V.floors(plan, x_axis, False{}, a, b, half, body), V.floors(plan, x_axis, True{}, a, b, half, body), back, Nat.add(back, Nat.add(body, body)))) :
    Is(plan, half, body, U.center(x_axis, a, b, half, m), _)
  is_way(plan, x_axis, a, b, half, body, m, S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, m), V.top_height(plan, x_axis, True{}, a, b, half, body, m)),
    V.on_way.on(plan, x_axis, a, b, half, body, m, V.top_height(plan, x_axis, False{}, a, b, half, body, m), V.top_height(plan, x_axis, True{}, a, b, half, body, m),
      three_rooms(half, body, m, room), painted0, painted1,
      V.tops(plan, x_axis, False{}, a, b, half, body, m, one), V.tops(plan, x_axis, True{}, a, b, half, body, m, other)))

# `g` past the center of the first tile there is room on the way.
def room_at(+half: Nat, +body: Nat, +g: Nat, on: L.AtMost(g, Nat.add(half, half)), fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) ->
    V.Room(half, body, Nat.add(half, g)):
  (one, other) = fits
  (O.trans(body, half, Nat.add(half, g), V.narrow(half, body, one), O.le_add(half, g)), (O.le_add(half, g), (O.add_left(half, g, Nat.add(half, half), on), other)))

# The body's center on the map, east or south of the tile it left, or west or north of it.
def onward(+aw: Nat, +half: Nat, +gone: Nat) -> {Nat.add(aw, Nat.add(half, gone)) == Nat.add(gone, Nat.add(aw, half)) : Nat}:
  G.same_value([aw, half, gone], G.A{G.a(), G.A{G.b(), G.c()}}, G.A{G.c(), G.A{G.a(), G.b()}}, {==})

def backward(+aw: Nat, +half: Nat, +gone: Nat, +r: Nat, gap: {Nat.add(gone, r) == Nat.add(half, half) : Nat}) ->
    {Nat.add(aw, Nat.add(half, r)) == Nat.sub(Nat.add(Nat.add(Nat.add(half, half), aw), half), gone) : Nat}:
  %gap : {Nat.add(aw, Nat.add(half, r)) == Nat.sub(Nat.add(Nat.add(_, aw), half), gone) : Nat}
  %G.same_value([gone, r, aw, half], G.A{G.a(), G.A{G.c(), G.A{G.d(), G.b()}}}, G.A{G.A{G.A{G.a(), G.b()}, G.c()}, G.d()}, {==}) :
    {Nat.add(aw, Nat.add(half, r)) == Nat.sub(_, gone) : Nat}
  Equal.sym(Nat, Nat.sub(Nat.add(gone, Nat.add(aw, Nat.add(half, r))), gone), Nat.add(aw, Nat.add(half, r)), O.add_sub(gone, Nat.add(aw, Nat.add(half, r))))

# The way ahead of tile `s` runs along x or z, from tile number `count(s, ahead)` of row `line_of(s, ahead)`.
def less_one(n: Nat) -> Nat:
  match n:
    case 0n:
      0n
    case 1n+p:
      p

def count(s: P.Spot, ahead: P.Side) -> Nat:
  match s ahead:
    case P.Spot{x, _} P.East{}:
      x
    case P.Spot{_, z} P.South{}:
      z
    case P.Spot{x, _} P.West{}:
      less_one(x)
    case P.Spot{_, z} P.North{}:
      less_one(z)

def line_of(s: P.Spot, ahead: P.Side) -> Nat:
  P.Spot{x, z} = s
  Bool.pick(Nat, M.along_x(ahead), z, x)

def first_spot(+s: P.Spot, +ahead: P.Side) -> P.Spot:
  Bool.pick(P.Spot, M.forward(ahead), s, P.next(s, ahead))

def second_spot(+s: P.Spot, +ahead: P.Side) -> P.Spot:
  Bool.pick(P.Spot, M.forward(ahead), P.next(s, ahead), s)

def first_is(s: P.Spot, ahead: P.Side, inside: B.Yes(P.inside(s, ahead))) ->
    {first_spot(s, ahead) == V.tile_spot(M.along_x(ahead), False{}, count(s, ahead), line_of(s, ahead)) : P.Spot}:
  match s ahead:
    case P.Spot{x, z} P.East{}:
      {==}
    case P.Spot{x, z} P.South{}:
      {==}
    case P.Spot{0n, z} P.West{}:
      Empty.absurd({first_spot(P.Spot{0n, z}, P.West{}) == P.Spot{0n, z} : P.Spot}, O.false_not_true(inside))
    case P.Spot{1n+x, +z} P.West{}:
      B.spot_eq(Nat.sub(x, 0n), z, x, z, O.sub_zero(x), {==})
    case P.Spot{x, 0n} P.North{}:
      Empty.absurd({first_spot(P.Spot{x, 0n}, P.North{}) == P.Spot{x, 0n} : P.Spot}, O.false_not_true(inside))
    case P.Spot{+x, 1n+z} P.North{}:
      B.spot_eq(x, Nat.sub(z, 0n), x, z, {==}, O.sub_zero(z))

def second_is(s: P.Spot, ahead: P.Side, inside: B.Yes(P.inside(s, ahead))) ->
    {second_spot(s, ahead) == V.tile_spot(M.along_x(ahead), True{}, count(s, ahead), line_of(s, ahead)) : P.Spot}:
  match s ahead:
    case P.Spot{x, z} P.East{}:
      {==}
    case P.Spot{x, z} P.South{}:
      {==}
    case P.Spot{0n, z} P.West{}:
      Empty.absurd({P.Spot{0n, z} == P.Spot{1n, z} : P.Spot}, O.false_not_true(inside))
    case P.Spot{1n+x, z} P.West{}:
      {==}
    case P.Spot{x, 0n} P.North{}:
      Empty.absurd({P.Spot{x, 0n} == P.Spot{x, 1n} : P.Spot}, O.false_not_true(inside))
    case P.Spot{x, 1n+z} P.North{}:
      {==}

# How far the center is past the center of the first tile.
def past(ahead: P.Side, +half: Nat, +gone: Nat) -> Nat:
  Bool.pick(Nat, M.forward(ahead), gone, Nat.sub(Nat.add(half, half), gone))

def center_is(s: P.Spot, ahead: P.Side, +half: Nat, +gone: Nat, inside: B.Yes(P.inside(s, ahead)), on: L.AtMost(gone, Nat.add(half, half))) ->
    {U.center(M.along_x(ahead), count(s, ahead), line_of(s, ahead), half, Nat.add(half, past(ahead, half, gone))) ==
      L.center(s, half, P.Walking{ahead, gone}) : P.Spot}:
  match s ahead:
    case P.Spot{+x, +z} P.East{}:
      B.spot_eq(Nat.add(Nat.mul(x, Nat.add(half, half)), Nat.add(half, gone)), Nat.add(Nat.mul(z, Nat.add(half, half)), half),
        Nat.add(gone, Nat.add(Nat.mul(x, Nat.add(half, half)), half)), Nat.add(Nat.mul(z, Nat.add(half, half)), half),
        onward(Nat.mul(x, Nat.add(half, half)), half, gone), {==})
    case P.Spot{+x, +z} P.South{}:
      B.spot_eq(Nat.add(Nat.mul(x, Nat.add(half, half)), half), Nat.add(Nat.mul(z, Nat.add(half, half)), Nat.add(half, gone)),
        Nat.add(Nat.mul(x, Nat.add(half, half)), half), Nat.add(gone, Nat.add(Nat.mul(z, Nat.add(half, half)), half)),
        {==}, onward(Nat.mul(z, Nat.add(half, half)), half, gone))
    case P.Spot{0n, +z} P.West{}:
      Empty.absurd({U.center(True{}, 0n, z, half, Nat.add(half, past(P.West{}, half, gone))) == L.center(P.Spot{0n, z}, half, P.Walking{P.West{}, gone}) : P.Spot},
        O.false_not_true(inside))
    case P.Spot{1n+x, +z} P.West{}:
      +x = x
      +r = Nat.sub(Nat.add(half, half), gone)
      B.spot_eq(Nat.add(Nat.mul(x, Nat.add(half, half)), Nat.add(half, r)), Nat.add(Nat.mul(z, Nat.add(half, half)), half),
        Nat.sub(Nat.add(Nat.add(Nat.add(half, half), Nat.mul(x, Nat.add(half, half))), half), gone), Nat.add(Nat.mul(z, Nat.add(half, half)), half),
        backward(Nat.mul(x, Nat.add(half, half)), half, gone, r, N.gap(gone, Nat.add(half, half), on)), {==})
    case P.Spot{+x, 0n} P.North{}:
      Empty.absurd({U.center(False{}, 0n, x, half, Nat.add(half, past(P.North{}, half, gone))) == L.center(P.Spot{x, 0n}, half, P.Walking{P.North{}, gone}) : P.Spot},
        O.false_not_true(inside))
    case P.Spot{+x, 1n+z} P.North{}:
      +z = z
      +r = Nat.sub(Nat.add(half, half), gone)
      B.spot_eq(Nat.add(Nat.mul(x, Nat.add(half, half)), half), Nat.add(Nat.mul(z, Nat.add(half, half)), Nat.add(half, r)),
        Nat.add(Nat.mul(x, Nat.add(half, half)), half), Nat.sub(Nat.add(Nat.add(Nat.add(half, half), Nat.mul(z, Nat.add(half, half))), half), gone),
        {==}, backward(Nat.mul(z, Nat.add(half, half)), half, gone, r, N.gap(gone, Nat.add(half, half), on)))

# ---------------- The height on the way ----------------

def walk_height(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat) -> Maybe<&2, Nat>:
  M.base(List.append(&2, S.Patch, M.first(plan, M.ramps(plan), s, ahead, half, body), M.second(plan, M.ramps(plan), s, ahead, half, body)),
    half, body, past(ahead, half, gone))

def past_on(ahead: P.Side, +half: Nat, +gone: Nat, on: L.AtMost(gone, Nat.add(half, half))) -> L.AtMost(past(ahead, half, gone), Nat.add(half, half)):
  match ahead:
    case P.East{}:
      on
    case P.South{}:
      on
    case P.West{}:
      O.sub_le(Nat.add(half, half), gone)
    case P.North{}:
      O.sub_le(Nat.add(half, half), gone)

def Painted(+plan: P.Plan, +a: P.Spot, +b: P.Spot) -> Type:
  Pair(B.Yes(P.painted(plan, a)), B.Yes(P.painted(plan, b)))

def order(-plan: P.Plan, -s: P.Spot, ahead: P.Side, here: B.Yes(P.painted(plan, s)), there: B.Yes(P.painted(plan, P.next(s, ahead)))) ->
    Painted(plan, first_spot(s, ahead), second_spot(s, ahead)):
  match ahead:
    case P.East{}:
      (here, there)
    case P.South{}:
      (here, there)
    case P.West{}:
      (there, here)
    case P.North{}:
      (there, here)

def Six(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Type:
  D.Joined(plan, s, P.next(s, side), P.inside(s, side), P.walled(plan, s, side))

def painted.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, parts: Six(plan, s, ahead), insides: Pair(B.Yes(P.inside(s, ahead)), B.Yes(P.inside(s, ahead)))) ->
    Painted(plan, V.tile_spot(M.along_x(ahead), False{}, count(s, ahead), line_of(s, ahead)), V.tile_spot(M.along_x(ahead), True{}, count(s, ahead), line_of(s, ahead))):
  (_, (here, (there, _))) = parts
  (one, other) = insides
  %first_is(s, ahead, one) : Painted(plan, _, V.tile_spot(M.along_x(ahead), True{}, count(s, ahead), line_of(s, ahead)))
  %second_is(s, ahead, other) : Painted(plan, first_spot(s, ahead), _)
  order(plan, s, ahead, here, there)

# Both tiles of the way are painted.
def painted(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, joined: Pair(B.Yes(L.joined(plan, s, ahead)), B.Yes(L.joined(plan, s, ahead)))) ->
    Painted(plan, V.tile_spot(M.along_x(ahead), False{}, count(s, ahead), line_of(s, ahead)), V.tile_spot(M.along_x(ahead), True{}, count(s, ahead), line_of(s, ahead))):
  (one, other) = joined
  painted.on(plan, s, ahead, D.joined_parts(plan, s, ahead, one), N.two(Bool, P.inside(s, ahead), True{}, D.inside_of(plan, s, ahead, other)))

def tile_at(+plan: P.Plan, +at: P.Spot, +x_axis: Bool, +start: Nat, +half: Nat, +body: Nat) -> List<&2, S.Patch>:
  M.tile(plan, M.ramps(plan), at, x_axis, start, half, body)

def walk_is(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, insides: Pair(B.Yes(P.inside(s, ahead)), B.Yes(P.inside(s, ahead)))) ->
    {walk_height(plan, s, ahead, gone, half, body) ==
      S.body_base(both_floors(plan, M.along_x(ahead), count(s, ahead), line_of(s, ahead), half, body), Nat.sub(Nat.add(half, past(ahead, half, gone)), body), Nat.add(body, body)) : Maybe<&2, Nat>}:
  (one, other) = insides
  +w = Nat.add(half, half)
  +x = M.along_x(ahead)
  %first_is(s, ahead, one) : {walk_height(plan, s, ahead, gone, half, body) ==
    S.body_base(List.append(&2, S.Patch, tile_at(plan, _, x, 0n, half, body), V.floors(plan, x, True{}, count(s, ahead), line_of(s, ahead), half, body)),
      Nat.sub(Nat.add(half, past(ahead, half, gone)), body), Nat.add(body, body)) : Maybe<&2, Nat>}
  %second_is(s, ahead, other) : {walk_height(plan, s, ahead, gone, half, body) ==
    S.body_base(List.append(&2, S.Patch, tile_at(plan, first_spot(s, ahead), x, 0n, half, body), tile_at(plan, _, x, w, half, body)),
      Nat.sub(Nat.add(half, past(ahead, half, gone)), body), Nat.add(body, body)) : Maybe<&2, Nat>}
  {==}

def walk.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat,
    painted: Painted(plan, V.tile_spot(M.along_x(ahead), False{}, count(s, ahead), line_of(s, ahead)), V.tile_spot(M.along_x(ahead), True{}, count(s, ahead), line_of(s, ahead))),
    insides: Pair(Pair(B.Yes(P.inside(s, ahead)), B.Yes(P.inside(s, ahead))), B.Yes(P.inside(s, ahead))),
    on: Pair(L.AtMost(gone, Nat.add(half, half)), L.AtMost(gone, Nat.add(half, half))),
    fits: Pair(Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)), L.AtMost(1n+body, half))) ->
    Is(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), walk_height(plan, s, ahead, gone, half, body)):
  (painted0, painted1) = painted
  (two, one) = insides
  (on1, on2) = on
  (fits2, fits1) = fits
  +m = Nat.add(half, past(ahead, half, gone))
  %center_is(s, ahead, half, gone, one, on1) : Is(plan, half, body, _, walk_height(plan, s, ahead, gone, half, body))
  %Equal.sym(Maybe<&2, Nat>, walk_height(plan, s, ahead, gone, half, body),
      S.body_base(both_floors(plan, M.along_x(ahead), count(s, ahead), line_of(s, ahead), half, body), Nat.sub(m, body), Nat.add(body, body)),
      walk_is(plan, s, ahead, gone, half, body, two)) :
    Is(plan, half, body, U.center(M.along_x(ahead), count(s, ahead), line_of(s, ahead), half, m), _)
  way(plan, M.along_x(ahead), count(s, ahead), line_of(s, ahead), half, body, m, painted0, painted1,
    room_at(half, body, past(ahead, half, gone), past_on(ahead, half, gone, on2), fits2),
    N.two(Bool, Nat.is_le(body, half), True{}, V.narrow(half, body, fits1)))
