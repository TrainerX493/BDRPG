import Base
import ../painted-map-162/map.bend as P
import ../painted-map-162/statements.bend as L
import ./map.bend as D
import ./subject.bend as M

# What a door does to a way on a painted map. `joined`, `Highest`, `Lifted`, `center`, `Near`,
# `highest`, `on_ramp`, `AtMost` and `Exactly` are PM1's words, from its signed statements.bend.

# ---------------- The doors on a way ----------------

def same_side(a: P.Side, b: P.Side) -> Bool:
  match a b:
    case P.East{} P.East{}:
      True{}
    case P.South{} P.South{}:
      True{}
    case P.West{} P.West{}:
      True{}
    case P.North{} P.North{}:
      True{}
    case _ _:
      False{}

# This door is on the way from this tile to the next one: it is painted on this tile's side, or
# on the side of the next tile that faces it.
def on_way(door: D.Door, +s: P.Spot, +ahead: P.Side) -> Bool:
  D.Door{+at, +side, _, _} = door
  (P.same_spot(at, s) && same_side(side, ahead))
    || (P.same_spot(at, P.next(s, ahead)) && same_side(side, P.opposite(ahead)))

# `Good` holds for each door on this way. Nothing is asked of the other doors on the map.
def EachDoor(doors: List<&2, D.Door>, +s: P.Spot, +ahead: P.Side, -Good: D.Door -> Type) -> Type:
  match doors:
    case Nil{}:
      Unit
    case Con{+door, rest}:
      Pair({on_way(door, s, ahead) == True{} : Bool} -> Good(door), EachDoor(rest, s, ahead, Good))

# ---------------- What is in the way ----------------

# The height of the higher one of the two tiles.
def higher(+plan: P.Plan, +s: P.Spot, +ahead: P.Side) -> Nat:
  Nat.max(P.height(plan, s), P.height(plan, P.next(s, ahead)))

# This door's frame is in this body's way from `start` up to `end`. A body that isn't wider than
# the doorway meets only the bar over it, one doorway's height above the higher of the two tiles.
# A wider one meets the posts, from the floor that the door is painted on.
def start(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, size: D.Size, door: D.Door) -> Nat:
  D.Size{_, +body, _, +wide, _} = size
  D.Door{at, _, room, _} = door
  Bool.pick(Nat, (body <= wide : Nat), (higher(plan, s, ahead) + room : Nat), P.height(plan, at))

def end(+plan: P.Plan, door: D.Door) -> Nat:
  D.Door{at, _, _, top} = door
  (P.height(plan, at) + top : Nat)

# Nothing of the frame is in this body's way: the door has no bar, and the body isn't too wide.
def NoBar(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +size: D.Size, +door: D.Door) -> Type:
  L.AtMost(end(plan, door), start(plan, s, ahead, size, door))

# ---------------- Fitting through a door ----------------

# With the player's center at `c`, the feet can be at height `y`: where the player stands, or
# anywhere on a lift there.
def Feet(+plan: P.Plan, +half: Nat, +body: Nat, +c: P.Spot, +y: Nat) -> Type:
  Or(L.Highest(plan, half, body, c, y),
    Exists(Nat, low => Exists(Nat, high =>
      Pair(L.Lifted(plan, half, body, c, low, high), Pair(L.AtMost(low, y), L.AtMost(y, high))))))

# `Good` holds for every height of the feet while the player goes through the frame. That is
# from where the front of the body comes to it to where the back of the body leaves it. The edge
# that the frame stands on is `half` steps from the center of the first tile.
def InFrame(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, size: D.Size, -Good: Nat -> Type) -> Type:
  D.Size{+half, +body, _, _, +thick} = size
  @gone: Nat -> L.Near(gone, half, (body + thick : Nat)) -> @y: Nat ->
    Feet(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y) -> Good(y)

# The head never gets above the start of what is in the way.
def Under(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +size: D.Size, +door: D.Door) -> Type:
  D.Size{+half, _, +tall, _, _} = size
  InFrame(plan, s, ahead, size, y => L.AtMost((y + tall * (half + half) : Nat), (start(plan, s, ahead, size, door) * (half + half) : Nat)))

# The feet never get below the top of the frame.
def Over(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +size: D.Size, +door: D.Door) -> Type:
  D.Size{+half, _, _, _, _} = size
  InFrame(plan, s, ahead, size, y => L.AtMost((end(plan, door) * (half + half) : Nat), y))

# The player fits through this door on the way from this tile to the next one.
def Fits(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +size: D.Size, +door: D.Door) -> Type:
  Or(NoBar(plan, s, ahead, size, door), Or(Under(plan, s, ahead, size, door), Over(plan, s, ahead, size, door)))

# ---------------- The rules for painting ----------------

# The door has no bar: one doorway's height above the higher tile is the frame's top, or above it.
# This is written out without `start` and `end`, so that the second and the third law check them.
def Bare(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, door: D.Door) -> Type:
  D.Door{at, _, room, top} = door
  L.AtMost((P.height(plan, at) + top : Nat), (Nat.max(P.height(plan, s), P.height(plan, P.next(s, ahead))) + room : Nat))

# The body is no wider than the doorway. And the door has no bar, or else the player is no taller
# than the doorway, with `more` to spare. `more` is times a tile's width, like the heights in
# PM1's answers. A frame without any height counts as no frame.
def Passes(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +size: D.Size, +more: Nat, +door: D.Door) -> Type:
  D.Size{+half, +body, +tall, +wide, _} = size
  D.Door{_, _, +room, +top} = door
  Or(L.AtMost(top, 0n), Pair(L.AtMost(body, wide),
    Or(Bare(plan, s, ahead, door), L.AtMost((tall * (half + half) + more : Nat), (room * (half + half) : Nat)))))

# A side to the left or right of the way.
def beside(+ahead: P.Side, +side: P.Side) -> Bool:
  Bool.not(same_side(side, ahead) || same_side(side, P.opposite(ahead)))

# Around the corners at the two ends of the door's edge, ramps lead up from the two tiles to none
# that is more than `climb` above the higher one. PM1's `highest` is the highest center among a
# tile and those that ramps lead to around one of its corners.
def Climbs(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +climb: Nat) -> Type:
  +n = P.next(s, ahead)
  +top = (higher(plan, s, ahead) + climb : Nat)
  @side: P.Side -> {beside(ahead, side) == True{} : Bool} ->
    Pair(L.AtMost(L.highest(plan, s, side, ahead), top), L.AtMost(L.highest(plan, n, side, P.opposite(ahead)), top))

# How far such ramps can lift the player above the higher tile: a share of `climb`. The share is
# half the body's width, `body`, over a tile's width.
def share(size: D.Size, +climb: Nat) -> Nat:
  D.Size{_, body, _, _, _} = size
  (climb * body : Nat)

# ---------------- What the laws ask for ----------------

# The body has a width, a frame has a thickness, and the body fits between two walls: its width
# and the thickness of a wall are at most a tile.
def Sound(size: D.Size) -> Type:
  D.Size{half, +body, _, _, +thick} = size
  Pair(L.AtMost(1n, body), Pair(L.AtMost(1n, thick), L.AtMost((body + thick : Nat), half)))

# The player has a height.
def Tall(size: D.Size) -> Type:
  D.Size{_, _, tall, _, _} = size
  L.AtMost(1n, tall)

# The body is so narrow that it reaches past the center of neither tile while it's in the frame.
def Slim(size: D.Size) -> Type:
  D.Size{half, +body, _, _, thick} = size
  L.AtMost((body + body + thick : Nat), half)

# ---------------- The three laws ----------------

# 1. Doors. The model finds a way open exactly when the two tiles are joined and the player fits
# through each door on it, on either side of the step.
law ways_are_open_where_the_player_fits:
  for plan: P.Plan
  for doors: List<&2, D.Door>
  for s: P.Spot
  for ahead: P.Side
  for size: D.Size
  for sound: Sound(size)
  L.Exactly({M.open(plan, doors, s, ahead, size) == True{} : Bool},
    Pair({L.joined(plan, s, ahead) == True{} : Bool}, EachDoor(doors, s, ahead, door => Fits(plan, s, ahead, size, door))))

# 2. Without ramps. If neither tile has a ramp, a doorway as big as the player is enough on any
# step, whichever of the two tiles the door is painted on. A lower doorway is open only where the
# door has no bar.
law plain_doors_are_open_by_size:
  for plan: P.Plan
  for doors: List<&2, D.Door>
  for s: P.Spot
  for ahead: P.Side
  for size: D.Size
  for sound: Sound(size)
  for tall: Tall(size)
  for level: {L.on_ramp(plan, s) || L.on_ramp(plan, P.next(s, ahead)) == False{} : Bool}
  L.Exactly({M.open(plan, doors, s, ahead, size) == True{} : Bool},
    Pair({L.joined(plan, s, ahead) == True{} : Bool}, EachDoor(doors, s, ahead, door => Passes(plan, s, ahead, size, 0n, door))))

# 3. With ramps. Only ramps that lead up beside the way can lift the player into the bar, and by no
# more than a share of how far they climb. So with that much to spare the way is open, with a ramp
# through the door or without one.
law ramps_shut_no_door_with_a_share_to_spare:
  for plan: P.Plan
  for doors: List<&2, D.Door>
  for s: P.Spot
  for ahead: P.Side
  for size: D.Size
  for slim: Slim(size)
  for joined: {L.joined(plan, s, ahead) == True{} : Bool}
  for climb: Nat
  for climbs: Climbs(plan, s, ahead, climb)
  for passes: EachDoor(doors, s, ahead, door => Passes(plan, s, ahead, size, share(size, climb), door))
  {M.open(plan, doors, s, ahead, size) == True{} : Bool}
