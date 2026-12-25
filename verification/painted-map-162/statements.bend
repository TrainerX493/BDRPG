import Base
import ./map.bend as P
import ./subject.bend as M

def AtMost(a: Nat, b: Nat) -> Type:
  {Nat.is_le(a, b) == True{} : Bool}

# ---------------- Which tiles are joined, and where the ramps are ----------------

# This tile and the next one on this side are joined: both are painted, no wall is
# between them, and neither is more than `reach` higher than the other.
def joined(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  P.Plan{_, _, +reach, _} = plan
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
  P.Plan{_, _, _, steep} = plan
  P.smooth(plan, s) && uphill(plan, s, side) && Nat.is_eq(ways_up(plan, s), 1n)
    && (P.height(plan, P.next(s, side)) <= P.height(plan, s) + steep : Nat)

# One of two joined tiles asks for a ramp between them. Only the lower one can.
def wanted(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  joined(plan, s, side) && (asks(plan, s, side) || asks(plan, P.next(s, side), P.opposite(side)))

# Ramps are wanted here both along x and along z, so they would cross.
def crossed(+plan: P.Plan, +s: P.Spot) -> Bool:
  (wanted(plan, s, P.East{}) || wanted(plan, s, P.West{}))
    && (wanted(plan, s, P.South{}) || wanted(plan, s, P.North{}))

# A ramp joins this tile and the next one on this side.
def ramp(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  wanted(plan, s, side) && Bool.not(crossed(plan, s)) && Bool.not(crossed(plan, P.next(s, side)))

# ---------------- The painted floor ----------------

# Half a tile is `half` steps long, so a whole tile is `half + half`. A place is a tile, and
# how far it is from that tile's west edge (`p`) and north edge (`q`): 0 to a whole tile,
# edges included. An edge belongs to the tiles on both sides of it.

# The height that the floor heads for on this side. A ramp runs straight from this tile's
# center to the next one's. Without a ramp the floor stays level.
def toward(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Nat:
  Bool.pick(Nat, ramp(plan, s, side), P.height(plan, P.next(s, side)), P.height(plan, s))

# The height `p` steps along a tile that is `h` high at its center, on straight lines to
# `low` at the center of the tile before it and `high` at the center of the tile after it.
# This and every height from here on is times a whole tile, to stay in whole numbers.
def line(+half: Nat, +h: Nat, low: Nat, high: Nat, +p: Nat) -> Nat:
  Bool.pick(Nat, (p <= half : Nat),
    (h * (half + p) + low * (half - p) : Nat),
    (h * (half + half + half - p) + high * (p - half) : Nat))

# The height of the painted floor at a place. No tile has ramps along both x and z.
def floor(+plan: P.Plan, +s: P.Spot, +half: Nat, p: Nat, q: Nat) -> Nat:
  +h = P.height(plan, s)
  Bool.pick(Nat, ramp(plan, s, P.East{}) || ramp(plan, s, P.West{}),
    line(half, h, toward(plan, s, P.West{}), toward(plan, s, P.East{}), p),
    line(half, h, toward(plan, s, P.North{}), toward(plan, s, P.South{}), q))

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

# ---------------- A high step on the way ----------------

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

# With the player's center at `c`, an edge of the body touches tile `t`, and that tile at
# `p`, `q` is more than `step` higher than every place under the player on other tiles.
def StepAt(+plan: P.Plan, +half: Nat, +body: Nat, +step: Nat, +c: P.Spot, +t: P.Spot, +p: Nat, +q: Nat) -> Type:
  Pair({touches(half, body, c, t) == True{} : Bool},
    Pair(Under(plan, half, body, c, t, p, q),
      @u: P.Spot -> @i: Nat -> @j: Nat -> {P.same_spot(u, t) == False{} : Bool} ->
        Under(plan, half, body, c, u, i, j) ->
        AtMost((1n + floor(plan, u, half, i, j) + step * (half + half) : Nat), floor(plan, t, half, p, q))))

# There is such a step somewhere on the way from tile `s` to the next one.
def HighStep(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat) -> Type:
  Exists(Nat, gone => Exists(P.Spot, t => Exists(Nat, p => Exists(Nat, q =>
    Pair(AtMost(gone, (half + half : Nat)),
      StepAt(plan, half, body, step, center(s, half, P.Walking{ahead, gone}), t, p, q))))))

# A ramp joins this tile to one of its neighbors.
def on_ramp(+plan: P.Plan, +s: P.Spot) -> Bool:
  ramp(plan, s, P.East{}) || ramp(plan, s, P.South{}) || ramp(plan, s, P.West{}) || ramp(plan, s, P.North{})

# The way from this tile to the next one is blocked: the two are joined, a ramp is on at
# least one of them, and there is a step on the way that is higher than the limit.
def Blocked(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat) -> Type:
  Pair({joined(plan, s, ahead) && (on_ramp(plan, s) || on_ramp(plan, P.next(s, ahead))) == True{} : Bool},
    HighStep(plan, s, ahead, half, body, step))

# ---------------- The two laws ----------------

def Exactly(a: Type, b: Type) -> Type:
  Pair(a -> b, b -> a)

# `fits` in both laws: the body is narrower than a tile.

# The model's answer is the right one, and the only right one.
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

# The model blocks a way exactly when it should be blocked.
law way_is_blocked_by_a_high_step:
  for plan: P.Plan
  for s: P.Spot
  for ahead: P.Side
  for half: Nat
  for body: Nat
  for fits: AtMost(1n+body, half)
  for step: Nat
  Exactly({M.blocked(plan, s, ahead, half, body, step) == True{} : Bool},
    Blocked(plan, s, ahead, half, body, step))
