import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./ramps.bend as R
import ./tile.bend as T
import ./face.bend as C
import ./world.bend as W
import ./under.bend as U
import ./way.bend as V
import ./walk.bend as K
import ./jump.bend as J
import ./touch.bend as D

# ---------------- The two tiles of a way ----------------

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

def two_same(-s: P.Spot, -t: P.Spot, e: {s == t : P.Spot}) -> Pair({s == t : P.Spot}, {s == t : P.Spot}):
  %e : Pair({s == _ : P.Spot}, {s == _ : P.Spot})
  ({==}, {==})

def this_one.on(+x_axis: Bool, +second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    same: Pair({t == V.tile_spot(x_axis, second, a, b) : P.Spot}, {t == V.tile_spot(x_axis, second, a, b) : P.Spot}), seen: U.Seen(x_axis, half, body, a, b, m, t, p, q)) ->
    U.OnTile(x_axis, second, half, body, a, b, m, t, p, q):
  (one, other) = same
  %Equal.sym(P.Spot, t, V.tile_spot(x_axis, second, a, b), one) : U.OnTile(x_axis, second, half, body, a, b, m, _, p, q)
  this_tile(x_axis, second, half, body, a, b, m, p, q, %other : U.Seen(x_axis, half, body, a, b, m, _, p, q)
    seen)

def this_one(+x_axis: Bool, +second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    same: B.Yes(P.same_spot(t, V.tile_spot(x_axis, second, a, b))), seen: U.Seen(x_axis, half, body, a, b, m, t, p, q)) -> U.OnTile(x_axis, second, half, body, a, b, m, t, p, q):
  this_one.on(x_axis, second, half, body, a, b, m, t, p, q, two_same(t, V.tile_spot(x_axis, second, a, b), B.same_spot(t, V.tile_spot(x_axis, second, a, b), same)), seen)

# ---------------- Where the tile's highest floor is ----------------

def Spot(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +y: Nat) -> Type:
  Exists(Nat, p => Exists(Nat, q => Pair(
    L.Under(plan, half, body, U.center(x_axis, a, b, half, m), V.tile_spot(x_axis, second, a, b), p, q),
    {L.floor(plan, V.tile_spot(x_axis, second, a, b), half, p, q) == y : Nat})))

def top_spot.at(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +y: Nat, +u: Nat, +v: Nat,
    painted: B.Yes(P.painted(plan, V.tile_spot(x_axis, second, a, b))), room: V.Room(half, body, m),
    along: T.Along(U.start(second, half), half, body, Nat.sub(m, body), u), near: Pair(L.Near(v, half, body), L.Near(v, half, body)),
    high: {T.at(C.face(plan, V.tile_spot(x_axis, second, a, b), x_axis), half, u, v) == y : Nat}) -> Spot(plan, x_axis, second, a, b, half, body, m, y):
  (wide, (_, (_, fits))) = room
  (one, other) = near
  (Bool.pick(Nat, x_axis, u, v), (Bool.pick(Nat, x_axis, v, u),
    (U.place(plan, x_axis, second, half, body, a, b, m, u, v, painted, wide, along, (one, W.across_on(v, half, body, other, V.narrow(half, body, fits)))),
      %C.floor(plan, V.tile_spot(x_axis, second, a, b), x_axis, half, u, v) : {_ == y : Nat}
        high)))

def top_spot(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +y: Nat,
    painted: B.Yes(P.painted(plan, V.tile_spot(x_axis, second, a, b))), room: V.Room(half, body, m),
    top: V.Tops(plan, x_axis, second, a, b, half, body, m, Some{y})) -> Spot(plan, x_axis, second, a, b, half, body, m, y):
  ((+u, (+v, ((along, near), high))), _) = top
  top_spot.at(plan, x_axis, second, a, b, half, body, m, y, u, v, painted, room, along, V.near_pair(v, half, body, near), high)

# ---------------- With facts that can be used again ----------------

def room(+half: Nat, +body: Nat, +g: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half)) -> V.Room(half, body, Nat.add(half, g)):
  K.room_at(half, body, g, F.true(Nat.is_le(g, Nat.add(half, half)), on), (F.true(Nat.is_le(1n+body, half), fits), F.true(Nat.is_le(1n+body, half), fits)))

# This tile's highest floor under the body is at `h`.
def Top(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +h: Nat) -> Data:
  J.Is(V.top_height(plan, x_axis, second, a, b, half, body, Nat.add(half, g)), h)

def tops_as(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +h: Nat, y: Maybe<&2, Nat>, same: J.Is(y, h),
    tops: V.Tops(plan, x_axis, second, a, b, half, body, m, y)) -> V.Tops(plan, x_axis, second, a, b, half, body, m, Some{h}):
  match y:
    case None{}:
      Empty.absurd(V.Tops(plan, x_axis, second, a, b, half, body, m, Some{h}), same)
    case Some{+x}:
      %A.equal(x, h, same) : V.Tops(plan, x_axis, second, a, b, half, body, m, Some{_})
      tops

def tops(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +h: Nat, +fits: F.Le(1n+body, half),
    +top: Top(plan, x_axis, second, a, b, half, body, g, h)) -> V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), Some{h}):
  +m = Nat.add(half, g)
  tops_as(plan, x_axis, second, a, b, half, body, m, h, V.top_height(plan, x_axis, second, a, b, half, body, m), top,
    V.tops(plan, x_axis, second, a, b, half, body, m, V.narrow(half, body, F.true(Nat.is_le(1n+body, half), fits))))

def spot(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +h: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half),
    +painted: F.Yes(P.painted(plan, V.tile_spot(x_axis, second, a, b))), +top: Top(plan, x_axis, second, a, b, half, body, g, h)) ->
    Spot(plan, x_axis, second, a, b, half, body, Nat.add(half, g), h):
  top_spot(plan, x_axis, second, a, b, half, body, Nat.add(half, g), h, F.true(P.painted(plan, V.tile_spot(x_axis, second, a, b)), painted),
    room(half, body, g, on, fits), tops(plan, x_axis, second, a, b, half, body, g, h, fits, top))

def above.on(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +h: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    on: U.OnTile(x_axis, second, half, body, a, b, Nat.add(half, g), t, p, q), tops: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), Some{h})) ->
    F.Le(L.floor(plan, t, half, p, q), h):
  (_, over) = tops
  F.yes(Nat.is_le(L.floor(plan, t, half, p, q), h), V.under_top(plan, x_axis, second, half, body, a, b, Nat.add(half, g), h, t, p, q, on, over))

def above(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +h: Nat, +fits: F.Le(1n+body, half),
    +top: Top(plan, x_axis, second, a, b, half, body, g, h), +t: P.Spot, +p: Nat, +q: Nat, on: U.OnTile(x_axis, second, half, body, a, b, Nat.add(half, g), t, p, q)) ->
    F.Le(L.floor(plan, t, half, p, q), h):
  above.on(plan, x_axis, second, a, b, half, body, g, h, t, p, q, on, tops(plan, x_axis, second, a, b, half, body, g, h, fits, top))

# ---------------- From the model to the statements ----------------

def Center(+x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +g: Nat) -> P.Spot:
  U.center(x_axis, a, b, half, Nat.add(half, g))

# Every place under the body on this tile or the other one is no higher than `high`.
def under_both(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half),
    +this: Top(plan, x_axis, second, a, b, half, body, g, high), +that: Top(plan, x_axis, Bool.not(second), a, b, half, body, g, low), +less: F.Le(1n+low, high),
    +t: P.Spot, +p: Nat, +q: Nat, seen: U.Seen(x_axis, half, body, a, b, Nat.add(half, g), t, p, q),
    c: Or(B.Yes(P.same_spot(t, V.tile_spot(x_axis, second, a, b))), B.No(P.same_spot(t, V.tile_spot(x_axis, second, a, b))))) ->
    F.Le(L.floor(plan, t, half, p, q), high):
  match c:
    case Inl{yes}:
      above(plan, x_axis, second, a, b, half, body, g, high, fits, this, t, p, q, this_one(x_axis, second, half, body, a, b, Nat.add(half, g), t, p, q, yes, seen))
    case Inr{no}:
      +y = L.floor(plan, t, half, p, q)
      +below = above(plan, x_axis, Bool.not(second), a, b, half, body, g, low, fits, that, t, p, q, other_tile(x_axis, second, half, body, a, b, Nat.add(half, g), t, p, q, seen, no))
      A.le([high, y, low], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{1n}, (below, (less, Unit{})),
        {==})

def beside_place(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +low: Nat,
    spot: Spot(plan, x_axis, Bool.not(second), a, b, half, body, m, low)) ->
    Exists(P.Spot, u => Exists(Nat, p => Exists(Nat, q => Pair(B.No(P.same_spot(u, V.tile_spot(x_axis, second, a, b))),
      Pair(L.Under(plan, half, body, U.center(x_axis, a, b, half, m), u, p, q), {L.floor(plan, u, half, p, q) == low : Nat}))))):
  (p, (q, (under, high))) = spot
  (V.tile_spot(x_axis, Bool.not(second), a, b), (p, (q, (two_tiles(x_axis, second, a, b), (under, high)))))

def high_place(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +high: Nat,
    spot: Spot(plan, x_axis, second, a, b, half, body, m, high)) -> V.Found(plan, half, body, U.center(x_axis, a, b, half, m), high):
  (p, (q, (under, high))) = spot
  (V.tile_spot(x_axis, second, a, b), (p, (q, (under, high))))

def lifted(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half),
    touch: B.Yes(L.touches(half, body, Center(x_axis, a, b, half, g), V.tile_spot(x_axis, second, a, b))),
    +here: F.Yes(P.painted(plan, V.tile_spot(x_axis, second, a, b))), +there: F.Yes(P.painted(plan, V.tile_spot(x_axis, Bool.not(second), a, b))),
    +this: Top(plan, x_axis, second, a, b, half, body, g, high), +that: Top(plan, x_axis, Bool.not(second), a, b, half, body, g, low), +less: F.Le(1n+low, high)) ->
    L.Lifted(plan, half, body, Center(x_axis, a, b, half, g), low, high):
  +m = Nat.add(half, g)
  +t = V.tile_spot(x_axis, second, a, b)
  (t, (touch, (F.true(Nat.is_le(1n+low, high), less),
    ((beside_place(plan, x_axis, second, a, b, half, body, m, low, spot(plan, x_axis, Bool.not(second), a, b, half, body, g, low, on, fits, there, that)),
        +u => +p => +q => no => under => F.true(Nat.is_le(L.floor(plan, u, half, p, q), low),
          above(plan, x_axis, Bool.not(second), a, b, half, body, g, low, fits, that, u, p, q,
            other_tile(x_axis, second, half, body, a, b, m, u, p, q, V.seen(plan, x_axis, half, body, a, b, m, u, p, q, room(half, body, g, on, fits), under), no)))),
      (high_place(plan, x_axis, second, a, b, half, body, m, high, spot(plan, x_axis, second, a, b, half, body, g, high, on, fits, here, this)),
        +u => +p => +q => under => F.true(Nat.is_le(L.floor(plan, u, half, p, q), high),
          under_both(plan, x_axis, second, a, b, half, body, g, low, high, on, fits, this, that, less, u, p, q,
            V.seen(plan, x_axis, half, body, a, b, m, u, p, q, room(half, body, g, on, fits), under), B.either(P.same_spot(u, t)))))))))

# ---------------- And back ----------------

def tight.low(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +h: Nat, +w: Nat, spot: Spot(plan, x_axis, second, a, b, half, body, Nat.add(half, g), w),
    bound: @p: Nat -> @q: Nat -> L.Under(plan, half, body, Center(x_axis, a, b, half, g), V.tile_spot(x_axis, second, a, b), p, q) ->
      L.AtMost(L.floor(plan, V.tile_spot(x_axis, second, a, b), half, p, q), h)) -> F.Le(w, h):
  (+p, (+q, (under, high))) = spot
  F.yes(Nat.is_le(w, h), %high : L.AtMost(_, h)
    bound(p, q, under))

# The highest floor of a tile is at `h` if some place of it under the body is at `h` and none is higher.
def tight(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +h: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half),
    +painted: F.Yes(P.painted(plan, V.tile_spot(x_axis, second, a, b))), y: Maybe<&2, Nat>,
    one: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), y), other: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), y),
    +t: P.Spot, +p: Nat, +q: Nat, here: U.OnTile(x_axis, second, half, body, a, b, Nat.add(half, g), t, p, q), same: {L.floor(plan, t, half, p, q) == h : Nat},
    bound: @p: Nat -> @q: Nat -> L.Under(plan, half, body, Center(x_axis, a, b, half, g), V.tile_spot(x_axis, second, a, b), p, q) ->
      L.AtMost(L.floor(plan, V.tile_spot(x_axis, second, a, b), half, p, q), h)) -> J.Is(y, h):
  match y:
    case None{}:
      V.not_there(plan, x_axis, second, half, body, a, b, Nat.add(half, g), t, p, q, here, one)
    case Some{+w}:
      A.both(w, h, tight.low(plan, x_axis, second, a, b, half, body, g, h, w,
          top_spot(plan, x_axis, second, a, b, half, body, Nat.add(half, g), w, F.true(P.painted(plan, V.tile_spot(x_axis, second, a, b)), painted), room(half, body, g, on, fits), one), bound),
        %same : F.Le(_, w)
          above.on(plan, x_axis, second, a, b, half, body, g, w, t, p, q, here, other))

def Bounded(+plan: P.Plan, +half: Nat, +body: Nat, +c: P.Spot, +y: Nat) -> Type:
  @t: P.Spot -> @p: Nat -> @q: Nat -> L.Under(plan, half, body, c, t, p, q) -> L.AtMost(L.floor(plan, t, half, p, q), y)

def Rest(+plan: P.Plan, +half: Nat, +body: Nat, +c: P.Spot, +low: Nat, +high: Nat, +t: P.Spot) -> Type:
  Pair(B.Yes(L.touches(half, body, c, t)), Pair(L.AtMost(1n+low, high), Pair(L.HighestBeside(plan, half, body, c, t, low), Bounded(plan, half, body, c, high))))

# The body is at the right place for this tile, and the two heights are the two ends.
def Ends(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat) -> Data:
  F.Both(F.Same(g, D.meet(second, half, body)), F.Both(Top(plan, x_axis, Bool.not(second), a, b, half, body, g, low),
    F.Both(Top(plan, x_axis, second, a, b, half, body, g, high), F.Le(1n+low, high))))

def Paints(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat) -> Data:
  F.Both(F.Yes(P.painted(plan, V.tile_spot(x_axis, False{}, a, b))), F.Yes(P.painted(plan, V.tile_spot(x_axis, True{}, a, b))))

def paint_of(+plan: P.Plan, +x_axis: Bool, second: Bool, +a: Nat, +b: Nat, both: Paints(plan, x_axis, a, b)) -> F.Yes(P.painted(plan, V.tile_spot(x_axis, second, a, b))):
  match second:
    case True{}:
      (_, other) = both
      other
    case False{}:
      (one, _) = both
      one

def beside_low(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: Paints(plan, x_axis, a, b),
    beside: L.HighestBeside(plan, half, body, Center(x_axis, a, b, half, g), V.tile_spot(x_axis, second, a, b), low)) -> Top(plan, x_axis, Bool.not(second), a, b, half, body, g, low):
  ((+u, (+p, (+q, (no, (under, same))))), others) = beside
  +m = Nat.add(half, g)
  +narrow = F.yes(Nat.is_le(body, half), V.narrow(half, body, F.true(Nat.is_le(1n+body, half), fits)))
  tight(plan, x_axis, Bool.not(second), a, b, half, body, g, low, on, fits, paint_of(plan, x_axis, Bool.not(second), a, b, paints), V.top_height(plan, x_axis, Bool.not(second), a, b, half, body, m),
    V.tops(plan, x_axis, Bool.not(second), a, b, half, body, m, F.true(Nat.is_le(body, half), narrow)), V.tops(plan, x_axis, Bool.not(second), a, b, half, body, m, F.true(Nat.is_le(body, half), narrow)),
    u, p, q, other_tile(x_axis, second, half, body, a, b, m, u, p, q, V.seen(plan, x_axis, half, body, a, b, m, u, p, q, room(half, body, g, on, fits), under), no), same,
    p => q => others(V.tile_spot(x_axis, Bool.not(second), a, b), p, q, two_tiles(x_axis, second, a, b)))

def back.on(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: Paints(plan, x_axis, a, b),
    rest: Rest(plan, half, body, Center(x_axis, a, b, half, g), low, high, V.tile_spot(x_axis, second, a, b)),
    +t: P.Spot, +p: Nat, +q: Nat, here: U.OnTile(x_axis, second, half, body, a, b, Nat.add(half, g), t, p, q), same: {L.floor(plan, t, half, p, q) == high : Nat}) ->
    Ends(plan, x_axis, second, a, b, half, body, g, low, high):
  (touch, (less, (beside, all))) = rest
  +m = Nat.add(half, g)
  +narrow = F.yes(Nat.is_le(body, half), V.narrow(half, body, F.true(Nat.is_le(1n+body, half), fits)))
  (A.is_same(g, D.meet(second, half, body), D.touched(x_axis, second, a, b, half, body, g, F.true(Nat.is_le(g, Nat.add(half, half)), on), F.true(Nat.is_le(1n+body, half), fits), touch)),
    (beside_low(plan, x_axis, second, a, b, half, body, g, low, on, fits, paints, beside),
      (tight(plan, x_axis, second, a, b, half, body, g, high, on, fits, paint_of(plan, x_axis, second, a, b, paints), V.top_height(plan, x_axis, second, a, b, half, body, m),
          V.tops(plan, x_axis, second, a, b, half, body, m, F.true(Nat.is_le(body, half), narrow)), V.tops(plan, x_axis, second, a, b, half, body, m, F.true(Nat.is_le(body, half), narrow)),
          t, p, q, here, same, p => q => all(V.tile_spot(x_axis, second, a, b), p, q)),
        F.yes(Nat.is_le(1n+low, high), less))))

def Ledge(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat) -> Data:
  F.One(Ends(plan, x_axis, True{}, a, b, half, body, g, low, high), Ends(plan, x_axis, False{}, a, b, half, body, g, low, high))

def moved(-plan: P.Plan, -half: Nat, -body: Nat, -c: P.Spot, -low: Nat, -high: Nat, -t1: P.Spot, -t: P.Spot, -to: P.Spot, one: {t1 == t : P.Spot}, two: {t1 == to : P.Spot},
    rest: Rest(plan, half, body, c, low, high, t)) -> Rest(plan, half, body, c, low, high, to):
  %two : Rest(plan, half, body, c, low, high, _)
  %Equal.sym(P.Spot, t1, t, one) : Rest(plan, half, body, c, low, high, _)
  rest

def OnBody(+x_axis: Bool, +second: Bool, +half: Nat, +body: Nat, +m: Nat, +p: Nat, +q: Nat) -> Type:
  Pair(T.Along(U.start(second, half), half, body, Nat.sub(m, body), Bool.pick(Nat, x_axis, p, q)), L.Near(Bool.pick(Nat, x_axis, q, p), half, body))

def back.at(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: Paints(plan, x_axis, a, b),
    +t: P.Spot, +t1: P.Spot, +p: Nat, +q: Nat, rest: Rest(plan, half, body, Center(x_axis, a, b, half, g), low, high, t), yes: B.Yes(P.same_spot(t1, t)),
    at: Pair({t1 == V.tile_spot(x_axis, second, a, b) : P.Spot}, {t1 == V.tile_spot(x_axis, second, a, b) : P.Spot}),
    place: OnBody(x_axis, second, half, body, Nat.add(half, g), p, q), same: {L.floor(plan, t1, half, p, q) == high : Nat}) ->
    Ends(plan, x_axis, second, a, b, half, body, g, low, high):
  (one, other) = at
  back.on(plan, x_axis, second, a, b, half, body, g, low, high, on, fits, paints,
    moved(plan, half, body, Center(x_axis, a, b, half, g), low, high, t1, t, V.tile_spot(x_axis, second, a, b), B.same_spot(t1, t, yes), one, rest),
    t1, p, q, (other, place), same)

def back.tile(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: Paints(plan, x_axis, a, b),
    +t: P.Spot, +t1: P.Spot, +p: Nat, +q: Nat, rest: Rest(plan, half, body, Center(x_axis, a, b, half, g), low, high, t), yes: B.Yes(P.same_spot(t1, t)),
    here: U.OnTile(x_axis, second, half, body, a, b, Nat.add(half, g), t1, p, q), same: {L.floor(plan, t1, half, p, q) == high : Nat}) ->
    Ends(plan, x_axis, second, a, b, half, body, g, low, high):
  (at, place) = here
  back.at(plan, x_axis, second, a, b, half, body, g, low, high, on, fits, paints, t, t1, p, q, rest, yes, two_same(t1, V.tile_spot(x_axis, second, a, b), at), place, same)

def back.seen(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: Paints(plan, x_axis, a, b),
    +t: P.Spot, +t1: P.Spot, +p: Nat, +q: Nat, rest: Rest(plan, half, body, Center(x_axis, a, b, half, g), low, high, t),
    yes: B.Yes(P.same_spot(t1, t)), seen: U.Seen(x_axis, half, body, a, b, Nat.add(half, g), t1, p, q), same: {L.floor(plan, t1, half, p, q) == high : Nat}) ->
    Ledge(plan, x_axis, a, b, half, body, g, low, high):
  match seen:
    case Inl{here}:
      Inr{back.tile(plan, x_axis, False{}, a, b, half, body, g, low, high, on, fits, paints, t, t1, p, q, rest, yes, here, same)}
    case Inr{here}:
      Inl{back.tile(plan, x_axis, True{}, a, b, half, body, g, low, high, on, fits, paints, t, t1, p, q, rest, yes, here, same)}

def back.or(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: Paints(plan, x_axis, a, b),
    +t: P.Spot, +t1: P.Spot, +p: Nat, +q: Nat, c: Or(B.Yes(P.same_spot(t1, t)), B.No(P.same_spot(t1, t))), rest: Rest(plan, half, body, Center(x_axis, a, b, half, g), low, high, t),
    under: L.Under(plan, half, body, Center(x_axis, a, b, half, g), t1, p, q), same: {L.floor(plan, t1, half, p, q) == high : Nat}) -> Ledge(plan, x_axis, a, b, half, body, g, low, high):
  match c:
    case Inl{yes}:
      back.seen(plan, x_axis, a, b, half, body, g, low, high, on, fits, paints, t, t1, p, q, rest, yes,
        V.seen(plan, x_axis, half, body, a, b, Nat.add(half, g), t1, p, q, room(half, body, g, on, fits), under), same)
    case Inr{no}:
      (_, (less, ((_, others), _))) = rest
      Empty.absurd(Ledge(plan, x_axis, a, b, half, body, g, low, high), N.not_less(low, O.trans(1n+low, high, low, less,
        %same : L.AtMost(_, low)
          others(t1, p, q, no, under))))

def ends(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: Paints(plan, x_axis, a, b),
    lift: L.Lifted(plan, half, body, Center(x_axis, a, b, half, g), low, high)) -> Ledge(plan, x_axis, a, b, half, body, g, low, high):
  (+t, (touch, (less, (beside, ((+t1, (+p, (+q, (under, same)))), all))))) = lift
  back.or(plan, x_axis, a, b, half, body, g, low, high, on, fits, paints, t, t1, p, q, B.either(P.same_spot(t1, t)), (touch, (less, (beside, all))), under, same)
