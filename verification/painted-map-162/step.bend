import Base
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./statements.bend as L
import ./numbers.bend as N
import ./logic.bend as B
import ./ramps.bend as R
import ./tile.bend as T
import ./shape.bend as C
import ./face.bend as F
import ./world.bend as W
import ./under.bend as U
import ./way.bend as V
import ./jump.bend as J

# ---------------- A step from one tile of the way to the other ----------------

# On this tile, some place under the body is over the limit above every place on other tiles.
def Step(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +limit: Nat) -> Type:
  Exists(Nat, p => Exists(Nat, q =>
    Pair(L.Under(plan, half, body, U.center(x_axis, a, b, half, m), V.tile_spot(x_axis, second, a, b), p, q),
      @u: P.Spot -> @i: Nat -> @j: Nat -> B.No(P.same_spot(u, V.tile_spot(x_axis, second, a, b))) ->
        L.Under(plan, half, body, U.center(x_axis, a, b, half, m), u, i, j) ->
        J.Over(L.floor(plan, u, half, i, j), L.floor(plan, V.tile_spot(x_axis, second, a, b), half, p, q), limit))))

def not_next(a: Nat) -> B.No(Nat.is_eq(a, 1n+a)):
  match a:
    case 0n:
      {==}
    case 1n+p:
      not_next(p)

def not_last(a: Nat) -> B.No(Nat.is_eq(1n+a, a)):
  match a:
    case 0n:
      {==}
    case 1n+p:
      not_last(p)

# The two tiles of a way are different tiles.
def two_tiles(x_axis: Bool, second: Bool, +a: Nat, +b: Nat) ->
    B.No(P.same_spot(V.tile_spot(x_axis, Bool.not(second), a, b), V.tile_spot(x_axis, second, a, b))):
  match x_axis second:
    case True{} True{}:
      %Equal.sym(Bool, Nat.is_eq(a, 1n+a), False{}, not_next(a)) : B.No(_ && Nat.is_eq(b, b))
      {==}
    case True{} False{}:
      %Equal.sym(Bool, Nat.is_eq(1n+a, a), False{}, not_last(a)) : B.No(_ && Nat.is_eq(b, b))
      {==}
    case False{} True{}:
      %Equal.sym(Bool, Nat.is_eq(a, 1n+a), False{}, not_next(a)) : B.No(Nat.is_eq(b, b) && _)
      R.and_false(Nat.is_eq(b, b))
    case False{} False{}:
      %Equal.sym(Bool, Nat.is_eq(1n+a, a), False{}, not_last(a)) : B.No(Nat.is_eq(b, b) && _)
      R.and_false(Nat.is_eq(b, b))

# A place under the body that isn't on this tile is on the other one.
def other_tile(+x_axis: Bool, second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    seen: U.Seen(x_axis, half, body, a, b, m, t, p, q), no: B.No(P.same_spot(t, V.tile_spot(x_axis, second, a, b)))) ->
    U.OnTile(x_axis, Bool.not(second), half, body, a, b, m, t, p, q):
  match second seen:
    case True{} Inl{on}:
      on
    case False{} Inr{on}:
      on
    case True{} Inr{(same, _)}:
      Empty.absurd(U.OnTile(x_axis, False{}, half, body, a, b, m, t, p, q),
        O.clash(P.same_spot(t, V.tile_spot(x_axis, True{}, a, b)), no, B.spots_same(t, V.tile_spot(x_axis, True{}, a, b), same)))
    case False{} Inl{(same, _)}:
      Empty.absurd(U.OnTile(x_axis, True{}, half, body, a, b, m, t, p, q),
        O.clash(P.same_spot(t, V.tile_spot(x_axis, False{}, a, b)), no, B.spots_same(t, V.tile_spot(x_axis, False{}, a, b), same)))

# And a place on this tile is on this tile.
def this_tile(+x_axis: Bool, second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +p: Nat, +q: Nat,
    seen: U.Seen(x_axis, half, body, a, b, m, V.tile_spot(x_axis, second, a, b), p, q)) ->
    U.OnTile(x_axis, second, half, body, a, b, m, V.tile_spot(x_axis, second, a, b), p, q):
  match second seen:
    case True{} Inr{on}:
      on
    case False{} Inl{on}:
      on
    case True{} Inl{(same, _)}:
      Empty.absurd(U.OnTile(x_axis, True{}, half, body, a, b, m, V.tile_spot(x_axis, True{}, a, b), p, q),
        O.clash(P.same_spot(V.tile_spot(x_axis, True{}, a, b), V.tile_spot(x_axis, False{}, a, b)), two_tiles(x_axis, False{}, a, b),
          B.spots_same(V.tile_spot(x_axis, True{}, a, b), V.tile_spot(x_axis, False{}, a, b), same)))
    case False{} Inr{(same, _)}:
      Empty.absurd(U.OnTile(x_axis, False{}, half, body, a, b, m, V.tile_spot(x_axis, False{}, a, b), p, q),
        O.clash(P.same_spot(V.tile_spot(x_axis, False{}, a, b), V.tile_spot(x_axis, True{}, a, b)), two_tiles(x_axis, True{}, a, b),
          B.spots_same(V.tile_spot(x_axis, False{}, a, b), V.tile_spot(x_axis, True{}, a, b), same)))

# ---------------- Where the tile's highest floor is ----------------

def Spot(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +y: Nat) -> Type:
  Exists(Nat, p => Exists(Nat, q => Pair(
    L.Under(plan, half, body, U.center(x_axis, a, b, half, m), V.tile_spot(x_axis, second, a, b), p, q),
    {L.floor(plan, V.tile_spot(x_axis, second, a, b), half, p, q) == y : Nat})))

def top_spot.at(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +y: Nat, +u: Nat, +v: Nat,
    painted: B.Yes(P.painted(plan, V.tile_spot(x_axis, second, a, b))), room: V.Room(half, body, m),
    along: T.Along(U.start(second, half), half, body, Nat.sub(m, body), u), near: Pair(L.Near(v, half, body), L.Near(v, half, body)),
    high: {T.at(F.face(plan, V.tile_spot(x_axis, second, a, b), x_axis), half, u, v) == y : Nat}) -> Spot(plan, x_axis, second, a, b, half, body, m, y):
  (wide, (_, (_, fits))) = room
  (one, other) = near
  (Bool.pick(Nat, x_axis, u, v), (Bool.pick(Nat, x_axis, v, u),
    (U.place(plan, x_axis, second, half, body, a, b, m, u, v, painted, wide, along, (one, C.across_on(v, half, body, other, V.narrow(half, body, fits)))),
      %F.floor(plan, V.tile_spot(x_axis, second, a, b), x_axis, half, u, v) : {_ == y : Nat}
        high)))

def top_spot(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +y: Nat,
    painted: B.Yes(P.painted(plan, V.tile_spot(x_axis, second, a, b))), room: V.Room(half, body, m),
    top: V.Tops(plan, x_axis, second, a, b, half, body, m, Some{y})) -> Spot(plan, x_axis, second, a, b, half, body, m, y):
  ((+u, (+v, ((along, near), high))), _) = top
  top_spot.at(plan, x_axis, second, a, b, half, body, m, y, u, v, painted, room, along, V.near_pair(v, half, body, near), high)

# ---------------- The step is the difference of the two heights ----------------

def step_to.others(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +limit: Nat, +y: Nat, +z: Nat, +h: Nat,
    +u: P.Spot, +i: Nat, +j: Nat, over: J.Over(z, y, limit), high: {h == y : Nat}, on: U.OnTile(x_axis, Bool.not(second), half, body, a, b, m, u, i, j),
    low: V.Tops(plan, x_axis, Bool.not(second), a, b, half, body, m, Some{z})) -> J.Over(L.floor(plan, u, half, i, j), h, limit):
  (_, above) = low
  %Equal.sym(Nat, h, y, high) : J.Over(L.floor(plan, u, half, i, j), _, limit)
  O.trans(1n+Nat.add(L.floor(plan, u, half, i, j), limit), 1n+Nat.add(z, limit), y,
    N.add_both(L.floor(plan, u, half, i, j), z, limit, limit, V.under_top(plan, x_axis, Bool.not(second), half, body, a, b, m, z, u, i, j, on, above), O.refl(limit)), over)

def step_to(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +limit: Nat, +y: Nat, +z: Nat,
    spot: Spot(plan, x_axis, second, a, b, half, body, m, y), room: V.Room(half, body, m), over: J.Over(z, y, limit),
    low: V.Tops(plan, x_axis, Bool.not(second), a, b, half, body, m, Some{z})) -> Step(plan, x_axis, second, a, b, half, body, m, limit):
  (+p, (+q, (under, high))) = spot
  (p, (q, (under, +u => +i => +j => no => on => step_to.others(plan, x_axis, second, a, b, half, body, m, limit, y, z,
    L.floor(plan, V.tile_spot(x_axis, second, a, b), half, p, q), u, i, j, over, high,
    other_tile(x_axis, second, half, body, a, b, m, u, i, j, V.seen(plan, x_axis, half, body, a, b, m, u, i, j, room, on), no), low))))

def step_from.on(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +limit: Nat, +y: Nat, +z: Nat, +p: Nat, +q: Nat,
    spot: Spot(plan, x_axis, Bool.not(second), a, b, half, body, m, z), on: U.OnTile(x_axis, second, half, body, a, b, m, V.tile_spot(x_axis, second, a, b), p, q),
    top: V.Tops(plan, x_axis, second, a, b, half, body, m, Some{y}),
    others: @u: P.Spot -> @i: Nat -> @j: Nat -> B.No(P.same_spot(u, V.tile_spot(x_axis, second, a, b))) ->
        L.Under(plan, half, body, U.center(x_axis, a, b, half, m), u, i, j) ->
        J.Over(L.floor(plan, u, half, i, j), L.floor(plan, V.tile_spot(x_axis, second, a, b), half, p, q), limit)) -> J.Over(z, y, limit):
  (+i, (+j, (under, low))) = spot
  (_, above) = top
  +h = L.floor(plan, V.tile_spot(x_axis, second, a, b), half, p, q)
  O.trans(1n+Nat.add(z, limit), h, y,
    %low : J.Over(_, h, limit)
      others(V.tile_spot(x_axis, Bool.not(second), a, b), i, j, two_tiles(x_axis, second, a, b), under),
    V.under_top(plan, x_axis, second, half, body, a, b, m, y, V.tile_spot(x_axis, second, a, b), p, q, on, above))

def step_from(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +limit: Nat, +y: Nat, +z: Nat,
    step: Step(plan, x_axis, second, a, b, half, body, m, limit), room: V.Room(half, body, m), spot: Spot(plan, x_axis, Bool.not(second), a, b, half, body, m, z),
    top: V.Tops(plan, x_axis, second, a, b, half, body, m, Some{y})) -> J.Over(z, y, limit):
  (+p, (+q, (under, others))) = step
  step_from.on(plan, x_axis, second, a, b, half, body, m, limit, y, z, p, q, spot,
    this_tile(x_axis, second, half, body, a, b, m, p, q, V.seen(plan, x_axis, half, body, a, b, m, V.tile_spot(x_axis, second, a, b), p, q, room, under)), top, others)
