import Base
import ../painted-map-162/map.bend as P
import ../painted-map-162/subject.bend as M
import ../highest-support-162/subject.bend as S
import ./map.bend as D

# How the game decides whether a way is open on a map with doors, step by step. Links, ramps,
# heights and lifts are PM1's model as it is, which knows nothing of doors. In the Rust code,
# `boundary_blocks` in src/navigation.rs builds the frames, and src/navigation/collision.rs and
# src/navigation/exact.rs look for them along the route.

# ---------------- The frames ----------------

# A solid block of the map: from `west` to `east` and from `north` to `south` in steps from the
# map's corner, and from `low` to `top`. Heights are times a whole tile here, as in PM1.
type Block is Data:
  Block{west: Nat, east: Nat, north: Nat, south: Nat, low: Nat, top: Nat}

# The first end of a tile's side. Sides go south or east from there, for a whole tile.
def corner(spot: P.Spot, side: P.Side, +tile: Nat) -> P.Spot:
  match spot side:
    case P.Spot{x, z} P.East{}:
      P.Spot{Nat.mul(1n+x, tile), Nat.mul(z, tile)}
    case P.Spot{x, z} P.South{}:
      P.Spot{Nat.mul(x, tile), Nat.mul(1n+z, tile)}
    case P.Spot{x, z} _:
      P.Spot{Nat.mul(x, tile), Nat.mul(z, tile)}

# The part of a frame between `from` and `to` steps along the side, `thick` to each side of it.
# Doors on an east or west side stand on an edge that goes south. A part without a height isn't
# there: no bar starts at the top of its frame or above it.
def section(south: Bool, corner: P.Spot, +thick: Nat, from: Nat, to: Nat, +low: Nat, +top: Nat) -> List<&2, Block>:
  match south corner:
    case True{} P.Spot{+x, +z}:
      Bool.pick(List<&2, Block>, Nat.is_lt(low, top), [Block{Nat.sub(x, thick), Nat.add(x, thick), Nat.add(z, from), Nat.add(z, to), low, top}], Nil{})
    case False{} P.Spot{+x, +z}:
      Bool.pick(List<&2, Block>, Nat.is_lt(low, top), [Block{Nat.add(x, from), Nat.add(x, to), Nat.sub(z, thick), Nat.add(z, thick), low, top}], Nil{})

# The highest floor that a door on this side joins: the higher one of its two tiles if the player
# can try to walk there, or else the floor that it's painted on.
def highest_joined(+plan: P.Plan, +spot: P.Spot, +side: P.Side) -> Nat:
  +h = P.height(plan, spot)
  Bool.pick(Nat, M.link(plan, spot, side), Nat.max(P.height(plan, P.next(spot, side)), h), h)

def join(a: List<&2, Block>, b: List<&2, Block>) -> List<&2, Block>:
  List.append(&2, Block, a, b)

# Two posts from the floor of the door's tile up, and between them the bar over the opening. It
# starts one doorway's height above the highest floor joined, and ends at the frame's top too.
def frame(+plan: P.Plan, door: D.Door, size: D.Size) -> List<&2, Block>:
  D.Door{+spot, +side, room, top} = door
  D.Size{+half, _, _, wide, +thick} = size
  +tile = Nat.add(half, half)
  +post = Nat.sub(half, wide)
  +south = M.along_x(side)
  +at = corner(spot, side, tile)
  +base = P.height(plan, spot)
  +low = Nat.mul(base, tile)
  +high = Nat.mul(Nat.add(base, top), tile)
  join(section(south, at, thick, 0n, post, low, high), join(section(south, at, thick, Nat.sub(tile, post), tile, low, high),
    section(south, at, thick, post, Nat.sub(tile, post), Nat.mul(Nat.add(highest_joined(plan, spot, side), room), tile), high)))

# The frames of all doors on the map.
def frames(+plan: P.Plan, doors: List<&2, D.Door>, +size: D.Size) -> List<&2, Block>:
  match doors:
    case Nil{}:
      Nil{}
    case Con{door, rest}:
      join(frame(plan, door, size), frames(plan, rest, size))

# ---------------- Moving the body ----------------

# The body's center goes from `from` to `to`, which is the same place or one step farther east or
# south. Its feet go from `low` to `high` meanwhile, or back, and its head is at `head` with the
# feet at `high`. The block doesn't get inside the body. Touching it is no harm.
def misses(block: Block, from: P.Spot, to: P.Spot, +body: Nat, low: Nat, head: Nat) -> Bool:
  match block from to:
    case Block{west, east, north, south, bottom, top} P.Spot{x, z} P.Spot{u, v}:
      Bool.not(Nat.is_lt(west, Nat.add(u, body)) && Nat.is_lt(x, Nat.add(east, body))
        && Nat.is_lt(north, Nat.add(v, body)) && Nat.is_lt(z, Nat.add(south, body))
        && Nat.is_lt(low, top) && Nat.is_lt(bottom, head))

def misses_all(blocks: List<&2, Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +low: Nat, +head: Nat) -> Bool:
  match blocks:
    case Nil{}:
      True{}
    case Con{block, rest}:
      misses(block, from, to, body, low, head) && misses_all(rest, from, to, body, low, head)

# One move of the body, with its feet between these two heights.
def move(blocks: List<&2, Block>, +from: P.Spot, +to: P.Spot, +body: Nat, tall: Nat, heights: Maybe<&2, P.Lift>) -> Bool:
  match heights:
    case Some{P.Lift{+low, +high}}:
      misses_all(blocks, from, to, body, low, Nat.add(high, tall))
    case None{}:
      False{}

# The body at one place, `at` steps past the center of the first tile. It may go straight up or
# down there.
def stop(+blocks: List<&2, Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat, +at: Nat) -> Bool:
  +center = M.body_at(start, x_axis, half, at)
  move(blocks, center, center, body, tall, M.heights_at(one, two, half, body, at))

# One step on from there: from the height just after that place to the one just before the next.
def stride(+blocks: List<&2, Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat, +at: Nat) -> Bool:
  move(blocks, M.body_at(start, x_axis, half, at), M.body_at(start, x_axis, half, 1n+at), body, tall,
    M.heights(M.after(one, two, half, body, at), M.before(one, two, half, body, 1n+at)))

# The whole way up to `n` steps past the center of the first tile.
def sweep(+n: Nat, +blocks: List<&2, Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat) -> Bool:
  match n:
    case 0n:
      stop(blocks, start, x_axis, one, two, half, body, tall, 0n)
    case 1n+k:
      stop(blocks, start, x_axis, one, two, half, body, tall, 1n+k) && stride(blocks, start, x_axis, one, two, half, body, tall, k)
        && sweep(k, blocks, start, x_axis, one, two, half, body, tall)

# ---------------- The answer ----------------

# No frame on the map is in the way from this tile to the next one. As in PM1's model, a way west
# or north is worked out from its other end.
def through(clear: Bool, +plan: P.Plan, +ramps: List<&2, M.Ramp>, +doors: List<&2, D.Door>, +s: P.Spot, +ahead: P.Side, +size: D.Size) -> Bool:
  match clear:
    case True{}:
      D.Size{+half, +body, tall, _, _} = size
      sweep(Nat.add(half, half), frames(plan, doors, size), Bool.pick(P.Spot, M.forward(ahead), s, P.next(s, ahead)), M.along_x(ahead),
        M.first(plan, ramps, s, ahead, half, body), M.second(plan, ramps, s, ahead, half, body), half, body, M.level(half, tall))
    case False{}:
      False{}

def open.on(+plan: P.Plan, +ramps: List<&2, M.Ramp>, +doors: List<&2, D.Door>, +s: P.Spot, +ahead: P.Side, +size: D.Size) -> Bool:
  D.Size{+half, +body, +tall, _, _} = size
  through(M.open.on(plan, ramps, s, ahead, half, body, tall), plan, ramps, doors, s, ahead, size)

# Whether the body can walk from this tile to the next one on this side: the way is open without
# the doors (PM1's model), and no frame is in the way.
def open(+plan: P.Plan, +doors: List<&2, D.Door>, +s: P.Spot, +ahead: P.Side, +size: D.Size) -> Bool:
  open.on(plan, M.ramps(plan), doors, s, ahead, size)
