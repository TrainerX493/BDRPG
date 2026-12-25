import Base

# A painted map: one floor in each column, walls between tiles, Smooth uphill choices.
# Columns count east from 0 and rows count south from 0, from any corner that is far
# enough out. Heights count whole steps of one shared unit, from any low enough level.
type Spot is Data:
  Spot{x: Nat, z: Nat}

type Side is Data:
  East{}
  South{}
  West{}
  North{}

type Tile is Data:
  Tile{spot: Spot, height: Nat, smooth: Bool}

# A wall on the east side of this spot, or else on its south side.
type Wall is Data:
  Wall{spot: Spot, east: Bool}

# `reach` is the most that two joined tiles can differ in height (0.7 in the game).
# `steep` is the most that a ramp can rise over one tile (one tile's width in the game).
type Plan is Data:
  Plan{tiles: List<&2, Tile>, walls: List<&2, Wall>, reach: Nat, steep: Nat}

def same_spot(a: Spot, b: Spot) -> Bool:
  match a b:
    case Spot{x, z} Spot{u, v}:
      Nat.is_eq(x, u) && Nat.is_eq(z, v)

# The tile painted at this spot. The first one counts if a list has two.
def find(tiles: List<&2, Tile>, +s: Spot) -> Maybe<&2, Tile>:
  match tiles:
    case Nil{}:
      None{}
    case Con{Tile{+at, h, smooth}, rest}:
      Bool.pick(Maybe<&2, Tile>, same_spot(at, s), Some{Tile{at, h, smooth}}, find(rest, s))

def painted.of(t: Maybe<&2, Tile>) -> Bool:
  Maybe.is_some(&2, Tile, t)

def height.of(t: Maybe<&2, Tile>) -> Nat:
  match t:
    case None{}:
      0n
    case Some{Tile{_, h, _}}:
      h

def smooth.of(t: Maybe<&2, Tile>) -> Bool:
  match t:
    case None{}:
      False{}
    case Some{Tile{_, _, on}}:
      on

def painted(plan: Plan, +s: Spot) -> Bool:
  Plan{tiles, _, _, _} = plan
  painted.of(find(tiles, s))

def height(plan: Plan, +s: Spot) -> Nat:
  Plan{tiles, _, _, _} = plan
  height.of(find(tiles, s))

def smooth(plan: Plan, +s: Spot) -> Bool:
  Plan{tiles, _, _, _} = plan
  smooth.of(find(tiles, s))

def has_wall(walls: List<&2, Wall>, +s: Spot, +east: Bool) -> Bool:
  match walls:
    case Nil{}:
      False{}
    case Con{Wall{at, e}, rest}:
      (same_spot(at, s) && Bool.not(Bool.xor(e, east))) || has_wall(rest, s, east)

# `k` steps away on this side.
def shift(s: Spot, side: Side, k: Nat) -> Spot:
  match s side:
    case Spot{x, z} East{}:
      Spot{Nat.add(k, x), z}
    case Spot{x, z} South{}:
      Spot{x, Nat.add(k, z)}
    case Spot{x, z} West{}:
      Spot{Nat.sub(x, k), z}
    case Spot{x, z} North{}:
      Spot{x, Nat.sub(z, k)}

def next(s: Spot, side: Side) -> Spot:
  shift(s, side, 1n)

# False at the rim: nothing lies west of column 0 or north of row 0.
def inside(s: Spot, side: Side) -> Bool:
  Spot{x, z} = s
  match side:
    case West{}:
      Nat.is_lt(0n, x)
    case North{}:
      Nat.is_lt(0n, z)
    case _:
      True{}

def opposite(side: Side) -> Side:
  match side:
    case East{}:
      West{}
    case South{}:
      North{}
    case West{}:
      East{}
    case North{}:
      South{}

# Whether a wall is between this spot and the next one on this side.
def walled(plan: Plan, s: Spot, side: Side) -> Bool:
  Plan{_, walls, _, _} = plan
  match side:
    case East{}:
      has_wall(walls, s, True{})
    case South{}:
      has_wall(walls, s, False{})
    case West{}:
      has_wall(walls, next(s, West{}), True{})
    case North{}:
      has_wall(walls, next(s, North{}), False{})

# Where the player is, seen from one tile: at its center, or `gone` steps on the way from
# there to the center of the next tile ahead.
type Place is Data:
  Standing{}
  Walking{ahead: Side, gone: Nat}
