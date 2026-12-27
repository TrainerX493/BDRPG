import Base
import ./map.bend as P
import ./subject.bend as M

def AtMost(a: Nat, b: Nat) -> Type:
  {Nat.is_le(a, b) == True{} : Bool}

# ---------------- Which tiles are joined, and where the ramps are ----------------

# This tile and the next one on this side are joined: both are painted, no wall is
# between them, and neither is more than `reach` higher than the other.
def joined(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  P.Plan{_, _, _, +reach, _} = plan
  +h = P.height(plan, s)
  +k = P.height(plan, P.next(s, side))
  P.inside(s, side) && P.painted(plan, s) && P.painted(plan, P.next(s, side))
    && Bool.not(P.walled(plan, s, side)) && (h <= k + reach : Nat) && (k <= h + reach : Nat)

# This side leads up to a higher joined tile.
def uphill(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  joined(plan, s, side) && (P.height(plan, s) < P.height(plan, P.next(s, side)) : Nat)

def one(yes: Bool) -> Nat:
  Bool.pick(Nat, yes, 1n, 0n)

# How many of the four sides lead up.
def ways_up(+plan: P.Plan, +s: P.Spot) -> Nat:
  (one(uphill(plan, s, P.East{})) + one(uphill(plan, s, P.South{}))
    + one(uphill(plan, s, P.West{})) + one(uphill(plan, s, P.North{})) : Nat)

# Smooth uphill on this tile asks for a ramp up this side: it is the only way up, and
# the rise is no more than `steep`.
def asks(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  P.Plan{_, _, _, _, steep} = plan
  P.smooth(plan, s) && uphill(plan, s, side) && Nat.is_eq(ways_up(plan, s), 1n)
    && (P.height(plan, P.next(s, side)) <= P.height(plan, s) + steep : Nat)

# One of two joined tiles asks for a ramp between them. Only the lower one can.
def wanted(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  joined(plan, s, side) && (asks(plan, s, side) || asks(plan, P.next(s, side), P.opposite(side)))

# Ramps are asked for here both along x and along z, so they would cross.
def crossed(+plan: P.Plan, +s: P.Spot) -> Bool:
  (wanted(plan, s, P.East{}) || wanted(plan, s, P.West{}))
    && (wanted(plan, s, P.South{}) || wanted(plan, s, P.North{}))

# The ramp that Smooth uphill makes between this tile and the next one, where no finish is
# painted. Painted finishes change nothing here, on this side or on any other.
def smoothed(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  wanted(plan, s, side) && Bool.not(crossed(plan, s)) && Bool.not(crossed(plan, P.next(s, side)))

# A painted Ramp makes a ramp between two joined tiles at different heights, if the rise is
# no more than `steep`.
def slopes(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  P.Plan{_, _, _, _, +steep} = plan
  +h = P.height(plan, s)
  +k = P.height(plan, P.next(s, side))
  joined(plan, s, side) && Bool.not(Nat.is_eq(h, k)) && (h <= k + steep : Nat) && (k <= h + steep : Nat)

def chosen(finish: Maybe<&2, Bool>, sloped: Bool, unpainted: Bool) -> Bool:
  match finish:
    case Some{True{}}:
      sloped
    case Some{False{}}:
      False{}
    case None{}:
      unpainted

# A ramp joins this tile and the next one on this side. A painted finish decides, or else
# Smooth uphill does.
def ramp(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  chosen(P.finish(plan, s, side), slopes(plan, s, side), smoothed(plan, s, side))

# ---------------- The painted floor ----------------

# Half a tile is `half` steps long, so a whole tile is `half + half`. A place is a tile, and
# how far it is from that tile's west edge (`p`) and north edge (`q`): 0 to a whole tile,
# edges included. An edge belongs to the tiles on both sides of it.

# The height that the floor heads for on this side. A ramp runs straight from this tile's
# center to the next one's. Without a ramp the floor stays level.
def toward(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Nat:
  Bool.pick(Nat, ramp(plan, s, side), P.height(plan, P.next(s, side)), P.height(plan, s))

# Four tiles meet at the corner between sides `a` and `b` of this one. Ramps lead from this
# tile to the next one on side `a`: straight there, or around the corner through the others.
def leads_beside(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side) -> Bool:
  +t = P.next(s, b)
  +far = P.next(t, a)
  ramp(plan, s, a) || (ramp(plan, s, b) && ramp(plan, t, a) && ramp(plan, far, P.opposite(b)))

# Ramps lead from this tile to the one across the corner, one way around or the other.
def leads_across(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side) -> Bool:
  (ramp(plan, s, a) && ramp(plan, P.next(s, a), b)) || (ramp(plan, s, b) && ramp(plan, P.next(s, b), a))

# The lowest and the highest center among this tile and those that ramps lead to around the
# corner between sides `a` and `b`.
def lowest(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side) -> Nat:
  +h = P.height(plan, s)
  Nat.min(Nat.min(h, Bool.pick(Nat, leads_beside(plan, s, a, b), P.height(plan, P.next(s, a)), h)),
    Nat.min(Bool.pick(Nat, leads_beside(plan, s, b, a), P.height(plan, P.next(s, b)), h),
      Bool.pick(Nat, leads_across(plan, s, a, b), P.height(plan, P.next(P.next(s, a), b)), h)))

def highest(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side) -> Nat:
  +h = P.height(plan, s)
  Nat.max(Nat.max(h, Bool.pick(Nat, leads_beside(plan, s, a, b), P.height(plan, P.next(s, a)), h)),
    Nat.max(Bool.pick(Nat, leads_beside(plan, s, b, a), P.height(plan, P.next(s, b)), h),
      Bool.pick(Nat, leads_across(plan, s, a, b), P.height(plan, P.next(P.next(s, a), b)), h)))

# How far a place is from the middle of its tile, along one axis.
def off_center(+half: Nat, +p: Nat) -> Nat:
  ((half - p) + (p - half) : Nat)

# A tile is eight flat triangles. Each one runs from the center of the tile to the middle of a
# side and on to a corner of that side. Here the center is `h` high, the middle of the side is
# halfway from `h` to `side`, and the corner is halfway between `low` and `high`. The place is `u`
# steps from the center toward the side and `v` steps toward the corner, and `v` is at most `u`.
# This and every height from here on is times a whole tile, to stay in whole numbers.
def triangle(+half: Nat, +h: Nat, +side: Nat, +low: Nat, +high: Nat, +u: Nat, +v: Nat) -> Nat:
  (h * (half + half - (u + v)) + side * (u - v) + (low + high) * v : Nat)

# The height of the painted floor at a place.
def floor(+plan: P.Plan, +s: P.Spot, +half: Nat, +p: Nat, +q: Nat) -> Nat:
  +x = Bool.pick(P.Side, (p <= half : Nat), P.West{}, P.East{})
  +z = Bool.pick(P.Side, (q <= half : Nat), P.North{}, P.South{})
  +h = P.height(plan, s)
  +low = lowest(plan, s, x, z)
  +high = highest(plan, s, x, z)
  +a = off_center(half, p)
  +b = off_center(half, q)
  Bool.pick(Nat, (b <= a : Nat),
    triangle(half, h, toward(plan, s, x), low, high, a, b),
    triangle(half, h, toward(plan, s, z), low, high, b, a))

# ---------------- The highest floor under the player ----------------

# The player can be there: on a painted tile, or on the way between two joined tiles.
def there(+plan: P.Plan, +s: P.Spot, +half: Nat, place: P.Place) -> Bool:
  match place:
    case P.Standing{}:
      P.painted(plan, s)
    case P.Walking{ahead, gone}:
      joined(plan, s, ahead) && (gone <= half + half : Nat)

# The center of a tile, in steps east and south of the map's corner.
def middle(s: P.Spot, +half: Nat) -> P.Spot:
  P.Spot{x, z} = s
  P.Spot{(x * (half + half) + half : Nat), (z * (half + half) + half : Nat)}

# The player's center.
def center(s: P.Spot, +half: Nat, place: P.Place) -> P.Spot:
  match place:
    case P.Standing{}:
      middle(s, half)
    case P.Walking{ahead, gone}:
      P.shift(middle(s, half), ahead, gone)

# At most `body` steps apart.
def Near(+a: Nat, +b: Nat, +body: Nat) -> Type:
  Pair(AtMost(a, (b + body : Nat)), AtMost(b, (a + body : Nat)))

# The place `p`, `q` of tile `t` is painted and under the player. The body is a square around
# its center `c` that reaches `body` steps each way, edges included.
def Under(+plan: P.Plan, +half: Nat, +body: Nat, c: P.Spot, +t: P.Spot, +p: Nat, +q: Nat) -> Type:
  P.Spot{+cx, +cz} = c
  P.Spot{+x, +z} = t
  +tile = (half + half : Nat)
  Pair({P.painted(plan, P.Spot{x, z}) == True{} : Bool},
    Pair(Pair(AtMost(p, tile), AtMost(q, tile)),
      Pair(Near((x * tile + p : Nat), cx, body), Near((z * tile + q : Nat), cz, body))))

# `y` is the height of the highest painted floor under the player: some place under the
# player is that high, and no place under the player is higher.
def Highest(+plan: P.Plan, +half: Nat, +body: Nat, +c: P.Spot, +y: Nat) -> Type:
  Pair(
    Exists(P.Spot, t => Exists(Nat, p => Exists(Nat, q =>
      Pair(Under(plan, half, body, c, t, p, q), {floor(plan, t, half, p, q) == y : Nat})))),
    @t: P.Spot -> @p: Nat -> @q: Nat -> Under(plan, half, body, c, t, p, q) ->
      AtMost(floor(plan, t, half, p, q), y))

# The right answer to "how high does the player stand there?". None means that the player
# can't be there.
def Stands(+plan: P.Plan, +s: P.Spot, +place: P.Place, +half: Nat, +body: Nat, answer: Maybe<&2, Nat>) -> Type:
  match answer:
    case None{}:
      {there(plan, s, half, place) == False{} : Bool}
    case Some{+y}:
      Pair({there(plan, s, half, place) == True{} : Bool},
        Highest(plan, half, body, center(s, half, place), y))

# ---------------- Lifts ----------------

# Where the body comes to a tile, or leaves one, its height can change at once: a lift.

# Only an edge of the body is on tile `t`: the player has just come to that tile, or is
# just leaving it. The lines ask for its west, east, north and south edge.
def touches(+half: Nat, +body: Nat, c: P.Spot, t: P.Spot) -> Bool:
  P.Spot{+cx, +cz} = c
  P.Spot{+x, +z} = t
  +tile = (half + half : Nat)
  Nat.is_eq((cx + body : Nat), (x * tile : Nat))
    || Nat.is_eq(cx, (x * tile + tile + body : Nat))
    || Nat.is_eq((cz + body : Nat), (z * tile : Nat))
    || Nat.is_eq(cz, (z * tile + tile + body : Nat))

# `y` is the height of the highest painted floor under the player on the tiles other than `t`.
def HighestBeside(+plan: P.Plan, +half: Nat, +body: Nat, +c: P.Spot, +t: P.Spot, +y: Nat) -> Type:
  Pair(
    Exists(P.Spot, u => Exists(Nat, p => Exists(Nat, q =>
      Pair({P.same_spot(u, t) == False{} : Bool},
        Pair(Under(plan, half, body, c, u, p, q), {floor(plan, u, half, p, q) == y : Nat}))))),
    @u: P.Spot -> @p: Nat -> @q: Nat -> {P.same_spot(u, t) == False{} : Bool} ->
      Under(plan, half, body, c, u, p, q) -> AtMost(floor(plan, u, half, p, q), y))

# With the player's center at `c`, the body is lifted from `low` to `high`, or let down from
# `high` to `low`. Only an edge of the body is on some tile `t`. With that tile the highest
# floor under the player is at `high`, and without it at `low`, which is lower.
def Lifted(+plan: P.Plan, +half: Nat, +body: Nat, +c: P.Spot, +low: Nat, +high: Nat) -> Type:
  Exists(P.Spot, t => Pair({touches(half, body, c, t) == True{} : Bool},
    Pair(AtMost(1n+low, high),
      Pair(HighestBeside(plan, half, body, c, t, low), Highest(plan, half, body, c, high)))))

# There is such a lift on the way from tile `s` to the next one, `gone` steps from its center.
def LiftAt(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, lift: P.Lift) -> Type:
  P.Lift{+low, +high} = lift
  Pair({there(plan, s, half, P.Walking{ahead, gone}) == True{} : Bool},
    Lifted(plan, half, body, center(s, half, P.Walking{ahead, gone}), low, high))

# ---------------- Nothing in the way ----------------

# Less than `body` steps apart.
def Within(+a: Nat, +b: Nat, +body: Nat) -> Type:
  Pair(AtMost((1n + a : Nat), (b + body : Nat)), AtMost((1n + b : Nat), (a + body : Nat)))

# The place `p`, `q` of tile `t` is painted and inside the body's square, not only at its edge.
def Inside(+plan: P.Plan, +half: Nat, +body: Nat, c: P.Spot, +t: P.Spot, +p: Nat, +q: Nat) -> Type:
  P.Spot{+cx, +cz} = c
  P.Spot{+x, +z} = t
  +tile = (half + half : Nat)
  Pair({P.painted(plan, P.Spot{x, z}) == True{} : Bool},
    Pair(Pair(AtMost(p, tile), AtMost(q, tile)),
      Pair(Within((x * tile + p : Nat), cx, body), Within((z * tile + q : Nat), cz, body))))

# With the player's center at `c`, the feet are at height `y`: where the player stands, or
# anywhere on a lift there.
def Feet(+plan: P.Plan, +half: Nat, +body: Nat, +c: P.Spot, +y: Nat) -> Type:
  Or(Highest(plan, half, body, c, y),
    Exists(Nat, low => Exists(Nat, high =>
      Pair(Lifted(plan, half, body, c, low, high), Pair(AtMost(low, y), AtMost(y, high))))))

# Some floor is inside the space of a player who is `tall` high and whose feet are at `y`:
# inside the body's square, above the feet and below the top of the head.
def InTheWay(+plan: P.Plan, +half: Nat, +body: Nat, +tall: Nat, +c: P.Spot, +y: Nat) -> Type:
  Exists(P.Spot, t => Exists(Nat, p => Exists(Nat, q =>
    Pair(Inside(plan, half, body, c, t, p, q),
      Pair(AtMost((1n + y : Nat), floor(plan, t, half, p, q)),
        AtMost((1n + floor(plan, t, half, p, q) : Nat), (y + tall * (half + half) : Nat)))))))

# From the center of this tile to the center of the next one, at every place and at every
# height of the feet there, no floor is in the way.
def Clear(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat) -> Type:
  @gone: Nat -> AtMost(gone, (half + half : Nat)) -> @y: Nat ->
    Feet(plan, half, body, center(s, half, P.Walking{ahead, gone}), y) ->
    InTheWay(plan, half, body, tall, center(s, half, P.Walking{ahead, gone}), y) -> Empty

# ---------------- How high a lift can be ----------------

# A ramp joins this tile to one of its neighbors.
def on_ramp(+plan: P.Plan, +s: P.Spot) -> Bool:
  ramp(plan, s, P.East{}) || ramp(plan, s, P.South{}) || ramp(plan, s, P.West{}) || ramp(plan, s, P.North{})

# The lift is at most `reach`, and a share of `reach` more, or of `steep` if that is less. The
# share is the body's width, `body + body`, over a tile's width, `half + half`. All of it is
# times a tile's width here, like every height.
def Low(plan: P.Plan, +half: Nat, +body: Nat, lift: P.Lift) -> Type:
  P.Plan{_, _, _, +reach, +steep} = plan
  P.Lift{low, high} = lift
  AtMost(high, (low + reach * (half + half) + Nat.min(reach, steep) * (body + body) : Nat))

# From the height of the lower tile to the height of the higher one.
def Plain(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, lift: P.Lift) -> Type:
  P.Lift{low, high} = lift
  +h = P.height(plan, s)
  +k = P.height(plan, P.next(s, ahead))
  Pair({low == (Nat.min(h, k) * (half + half) : Nat) : Nat}, {high == (Nat.max(h, k) * (half + half) : Nat) : Nat})

# ---------------- The three laws ----------------

def Exactly(a: Type, b: Type) -> Type:
  Pair(a -> b, b -> a)

# `fits` in every law: the body is narrower than a tile.

# 1. Height. The model's answer is the right one, and the only right one.
law player_stands_on_the_highest_floor:
  for plan: P.Plan
  for s: P.Spot
  for place: P.Place
  for half: Nat
  for body: Nat
  for fits: AtMost(1n+body, half)
  for answer: Maybe<&2, Nat>
  Exactly({M.player(plan, s, place, half, body) == answer : Maybe<&2, Nat>},
    Stands(plan, s, place, half, body, answer))

# 2. Open ways. The model finds a way open exactly when the two tiles are joined, whatever is
# painted anywhere. And on such a way no floor is ever in the way.
law joined_ways_are_open:
  for plan: P.Plan
  for s: P.Spot
  for ahead: P.Side
  for half: Nat
  for body: Nat
  for fits: AtMost(1n+body, half)
  for tall: Nat
  Pair(Exactly({M.open(plan, s, ahead, half, body, tall) == True{} : Bool}, {joined(plan, s, ahead) == True{} : Bool}),
    {joined(plan, s, ahead) == True{} : Bool} -> Clear(plan, s, ahead, half, body, tall))

# 3. Step size. The model's lifts are the right ones. None is higher than `Low` says, and with
# no ramp on either tile a lift is just the difference in height.
law lifts_are_low:
  for plan: P.Plan
  for s: P.Spot
  for ahead: P.Side
  for gone: Nat
  for half: Nat
  for body: Nat
  for fits: AtMost(1n+body, half)
  for lift: P.Lift
  Pair(Exactly({M.lift(plan, s, ahead, gone, half, body) == Some{lift} : Maybe<&2, P.Lift>},
      LiftAt(plan, s, ahead, gone, half, body, lift)),
    LiftAt(plan, s, ahead, gone, half, body, lift) ->
      Pair(Low(plan, half, body, lift),
        {on_ramp(plan, s) || on_ramp(plan, P.next(s, ahead)) == False{} : Bool} -> Plain(plan, s, ahead, half, lift)))
