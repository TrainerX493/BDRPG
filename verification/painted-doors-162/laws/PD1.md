# PD1: doors on a painted map

**Signed by the owner on 2026-12-30** ([comment](https://github.com/TrainerX493/BDRPG/pull/412#issuecomment-8227614796)), for the Bend model.

All three laws are proved, for the Bend model. The [README](../README.md) says how the proof goes, how to check it again and what else was checked.

## In plain words

A door is painted on one side of one tile. Its frame stands on the floor of that tile, on the edge to the next tile, and is as thick as a wall. It has a post on each side and a bar over the opening. **The opening counts from the higher of the two tiles that the door joins**, whichever of them it's painted on. So on the lower tile of a step the bar starts higher up. Where it would start at the top of the frame or above it, there is no bar, only the two posts. A step can have a door on each of its two tiles. Two level tiles share one.

A door joins two tiles as an opening does. So on a map with doors, the ramps, heights and lifts are what [PM1](../../painted-map-162/laws/PM1.md) says for the same map without them. That isn't a law here. It's how these maps are put together, and [the ordinary test](../README.md#the-model-and-the-game) checks it in the game. What a door can do is shut a way.

1. **Open where the player fits.** The way between two tiles is open exactly when they are joined and the player fits through each door on it. A door without a bar lets every player through who is no wider than the doorway. Under a bar, the head must never get above the start of the bar, all the way through the frame. Every height that the feet pass counts, lifts included (over a low frame, [at whole steps only](#over-the-frame-or-beneath-it)). Touching the frame does no harm. And no door anywhere else on the map closes the way. (A body wider than the doorway meets the posts. It can only go [over the whole frame or beneath it](#over-the-frame-or-beneath-it).)
2. **Without ramps, a doorway as big as the player is enough.** If neither of the two tiles has a ramp, the way is open exactly when they are joined and, for each door on it, the body is no wider than the doorway, and the player is no taller than the doorway or the door has no bar. So a doorway as big as the player is open on any step, whichever of the two tiles the door is painted on. (A frame without any height counts as no frame. The game has none.)
3. **Only ramps beside the way can shut a door, and only if they climb far.** On its own, a ramp through the door, or straight on from it, never does. Look at the two tiles to the left of the way and the two to the right, and at the ramps that lead up to them from the door's own two tiles around the end of the door. How far they get above the higher one of the door's tiles is the climb. They lift the player by at most a share of it: the climb times half the body's width over the width of a tile. That is **an eighth of the climb** at the default sizes. If each door on the way has that much to spare above the player, or no bar, the way between two joined tiles is open for a body no wider than the doorways.

For the sizes that the first law covers, the second and the third follow from it. They are here because they say it in a painter's words, and because they check the first one. Where neither tile has a ramp, the second law says exactly which ways are open. So if the first law and the model both had a frame or its opening at the wrong height there, the second one would be false. But if `on_way` and the model both had a door on the wrong edge, all three would still be true. That is why `on_way` has to be read by itself.

**What the third law means for painting.** The default doorway has 400 mm to spare, so ramps can't shut a default door unless they climb more than 3,200 mm, or **1.28**. One ramp rises by 0.7 at most, so it takes two in a row around a corner. A doorway of 2,237.5 mm or more has room for two of the highest ramps, and ramps never climb farther beside a way. ([any_ramps.bend](../any_ramps.bend) proves that last part.) Such a door stays open whatever ramps are painted, as [at_work.bend](../at_work.bend) proves from the law. If ramps do shut a door, there are three ways out: lower ramps, a higher doorway, or painting the door on the lower tile, if the step is high enough to leave it without a bar.

All three hold for every painted map with any number of doors, each with its own doorway height and frame height, in both directions. They ask for this much, and [the examples](../examples.bend) show why each part is needed:

- **Laws 1 and 2:** the body has a width, a frame has a thickness, and a body and a wall fit on one tile side by side. With 2,000 mm tiles and 200 mm walls that is a body up to 1,800 mm wide. The second law also asks for a player with a height.
- **Law 3:** the body is so narrow that it reaches past the center of neither tile while it's in the frame. With the same tiles and walls that is a body up to 900 mm wide.

**No law here says anything about the game's own check for contact.** The [ordinary test](../README.md#the-model-and-the-game) compares which ways are open in the game and in the model, on generated maps.

## What it comes to at the default sizes

The player is 1,800 mm tall and 500 mm wide. A doorway is 2,200 mm high and 1,200 mm wide, in a frame of 3,000 mm. A step of 0.01 is 25 mm.

| The door | Open | Shut |
| --- | --- | --- |
| On either tile of a step, or on both, without a ramp or with one between them | up to 0.7, the highest step that joins | never |
| On either tile of a step of 0.2 without a ramp, if doorways had another height | from 1,800 mm | up to 1,799 mm |
| On the higher tile of a step of 0.7 with a ramp between the two, if doorways had another height | from 1,450 mm | up to 1,449 mm |
| Between two level tiles, where ramps go on from the second one around the corner, up by `r` and then by `r` more | `r` up to 0.64 | from 0.65 |
| The same on a step of 0.2 without a ramp between the two, with the ramps going on from the higher tile and the door on either | `r` up to 0.64 | from 0.65 |
| Between two level tiles, with ramps up by 0.7 and then by `r` | `r` up to 0.58 | from 0.59 |
| On the lower tile of a step without a ramp between the two, with ramps around the corner from the higher one, up by 0.7 and then by 0.7 more | from 0.32, where there is no bar | at 0.31, where the bar is 25 mm high |
| Between two level tiles, with those two ramps, if doorways had another height | from 2,238 mm | up to 2,237 mm |
| Between two level tiles, with only one ramp of 0.7 beside the way | at the default doorway, and from 2,019 mm | up to 2,018 mm |
| On the first or second of three ramps of 0.7 that wind up around one corner | at the default doorway | |
| Between two level tiles, if the body were another width | up to 1,200 mm | from 1,201 mm |

The test checks these numbers in the game and in the model, there and back.

- **From a step of 0.32 a door on the lower tile has no bar.** The frame is 0.32 higher than its doorway, so the bar would start at the top. No player is too tall for such a door, and no ramp shuts it.
- **A ramp through the door makes room.** The player is still below the higher tile while in the frame. So at the default sizes, with no ramp beside the way, the doorway can be lower than the player by a fifth of that ramp's rise. With ramps beside the way it can also do the opposite. On a step of 0.02 to 0.04, two ramps of 0.7 in a row around the corner from the lower tile shut a default door if a ramp goes through it, and leave it open if none does. They climb more than 1.28, so the third law promises nothing there.
- **The share is all that ramps can do.** With ramps up by `r` and then by `r` more, both numbers come out exactly at the law's limit: two ramps of 0.64 climb 1.28, and an eighth of that is the 400 mm to spare.
- **The limit is exact** when three things hold. The ramps that climb farthest go on from the higher one of the door's tiles, or from one of two level ones. No ramp goes through the door. And around that corner, ramps lead to no tile that is lower than the higher one of the door's tiles. Ramps from the lower tile lift the player less above the higher one. On a step of 0.02 or more they never shut a default door without a ramp through it, and on a step of 0.05 or more they never shut one at all.
- **One corner can lift less than the third law allows for.** Where three ramps wind up around a corner, the corner is halfway between the lowest and the highest of the four tiles, and the door's own tiles are among them. The law promises an open way only up to its limit. Past it, the first law decides.

### Over the frame, or beneath it

A body no wider than the doorway never meets the posts. A wider one can't go through the opening, so for it the whole frame is in the way, from the floor of the door's tile up. It still gets past in two odd cases, which the first law covers. The walls can be so low that a ramp takes the feet over the whole frame. Or a ramp goes down from the door's tile, so that the frame hangs above it, and a short player goes beneath. The default sizes have neither. The game does the same, and the test has both.

**One limit here.** For a player who goes over a frame, the model looks at the feet at whole steps only. Where the body goes over from a falling floor to a rising one between two of them, the feet can dip a little below the frame's top. Then the model says open and the game says shut, until the steps are made shorter. The default sizes never have it.

## The rules the laws rest on

The laws take these as given. The proof shows what follows from them, not that they are good rules.

- **Where a frame stands:** on the floor of the tile it's painted on. Its top is one frame's height above that floor. On a step only the opening moves up. That is the owner's decision of 2026-12-29 ("Only the opening.").
- **Where the opening starts and ends:** the bar starts one doorway's height above the higher of the two tiles, and ends at the frame's top. That is the owner's decision of 2026-12-28 ("Count from higher tile"). Both are in [#126 in the decision register](../../../docs/DESIGN-DECISIONS.md).
- **How it's shaped:** a post at each end of the side, and the doorway in the middle.
- **What shuts a way:** some part of a frame inside the moving body, between its feet and its head and between its sides. Touching isn't inside.
- **Joined, ramps, heights and lifts** are PM1's, signed.

### Where the two decisions are pinned

- **"Count from higher tile"** is `higher` in `start`. The second law says it once more on its own: a doorway as big as the player is open on any step. A game that counts from the door's own tile breaks all three laws.
- **"Only the opening"** is `end`, the top of the frame, and the last line of `start`, the foot of the posts. Both count from the door's own tile. No bar from a step of 0.32 follows from `end` and `start` at the default sizes. A game that moves the whole frame or its top up breaks all three laws. One that moves only the posts breaks the first two, but only for a body wider than the doorway, so nobody notices it by walking at the default sizes.
- **These definitions are what the signature covers.** The proof can't tell whether they are the rule that was meant. It shows that the model follows them.
- **What a door looks like isn't in the laws.** They are about walking. That a door without a bar shows two posts and an open top is checked by an ordinary test, [door_openings.rs](../../../tests/door_openings.rs), on the same blocks that the game draws.

## Exact statements

From [statements.bend](../statements.bend). `P` is [PM1's map](../../painted-map-162/map.bend), `L` [PM1's statements](../../painted-map-162/statements.bend), `D` [map.bend](../map.bend), and `M` the model, [subject.bend](../subject.bend).

```python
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
```

A door and the sizes:

```python
# A door painted on this side of this tile. Its frame stands on the floor of that tile and is
# `top` high. In the frame is a doorway, `room` high. That height counts from the higher of the
# two tiles that the door joins, whichever of them it is painted on.
type Door is Data:
  Door{spot: P.Spot, side: P.Side, room: Nat, top: Nat}

# Half a tile is `half` steps long. The body reaches `body` steps to each side of its center, and
# is `tall` high. A doorway reaches `wide` steps to each side of its middle, which is the middle
# of the tile's side. A frame is as thick as a wall: `thick` steps to each side of the edge
# between the two tiles.
type Size is Data:
  Size{half: Nat, body: Nat, tall: Nat, wide: Nat, thick: Nat}
```

The words in the laws. `joined`, `Highest`, `Lifted`, `center`, `Near`, `highest`, `on_ramp`, `AtMost` and `Exactly` are in PM1's statements.

```python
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
```

The signature covers exactly these files:

| File | SHA-256 | Holds |
| --- | --- | --- |
| [statements.bend](../statements.bend) | `47b70b08b709cc4a29d3d49b0ad4ba74dd6d3166590fbfcc959a70672d4c2dec` | The meaning, and the three laws |
| [map.bend](../map.bend) | `8b699e98a664fda49a43470edb952b2005b5deb8d0859f50f491979156a1b37f` | What a door is, and the sizes |
| [subject.bend](../subject.bend) | `f9c4a1c3a2bc89b03a00158d3ff9825229a0166d5eb6becfa1d298b4b634d009` | The model |
| PM1's [statements.bend](../../painted-map-162/statements.bend), unchanged | `8ca98746a63769651db7f2834d8589b338feefb9ea77c559a9d5fca7452de707` | Joined tiles, ramps, the painted floor, heights and lifts |
| PM1's [map.bend](../../painted-map-162/map.bend), unchanged | `b6d32ac76931fa678cda25f3c27142c67cf4561f0213b9e432e6cf0b3b16c364` | What a painted map is |
| PM1's [subject.bend](../../painted-map-162/subject.bend), unchanged | `8fb4b197dd8f8980efa3f97ddda1f1015bfc5c979d18ed7775c5b0f7ac2a0574` | The part of the model that PM1 signed |
| HS1's [subject.bend](../../highest-support-162/subject.bend), unchanged | `ac5f12737b9bccb926316371473c5e73a73e3f3dcf99b69478c7e6f5d78ce353` | The part of the model that HS1 signed |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` | Numbers and lists |

The checker itself, `bend` and `bendtt.lean`, is pinned in the [toolchain lock](../../toolchains/bend-2.0.41/README.md).

## What the words mean

These are the definitions in `statements.bend`, in order. They mention no blocks and no way of looking for them.

- **On the way** (`on_way`, `EachDoor`). The doors on the edge between the two tiles, on either tile's side. The laws ask nothing of the other doors.
- **What is in the way** (`higher`, `start`, `end`). The part of a frame that this body meets, from `start` up to `end`. For a body no wider than the doorway that is the bar: it starts one doorway's height above the higher tile. For a wider body it's the posts, from the floor of the door's own tile. Both end at the frame's top.
- **No bar** (`NoBar`). The end isn't above the start, so nothing of the frame is in this body's way. (A frame without any height counts as no frame, here and in `Passes`. The game has none.)
- **Feet** (`Feet`). Where the player stands at a place, by PM1, or any height on a lift there.
- **In the frame** (`InFrame`). From the place where the front of the body comes to the frame to the place where its back leaves it. The edge between the tiles is halfway, and the frame reaches half its thickness to each side of it.
- **Fits** (`Under`, `Over`, `Fits`). Nothing is in the way, or the head never gets above its start, or the feet never get below its end.
- **Passes** (`Bare`, `Passes`). The frame has no height. Or the body is no wider than the doorway, and the door has no bar, or the player is no taller than the doorway, with `more` to spare. In the second law `more` is 0. In the third it's the share. `Bare` says when there is no bar: one doorway's height above the higher tile is the frame's top, or above it. That is written out here once more, without `start` and `end`, so that the second and the third law check those two.
- **Climb** (`beside`, `Climbs`, `share`). Around the corner at each end of the door's edge, on the left and on the right, PM1's `highest` gives the highest of the four tiles there that ramps lead to from one of the door's two tiles. `climb` is at least as much as any of them is above the higher one of those two. The share is `climb` times half the body's width over a tile's width.
- **What the laws ask for** (`Sound`, `Tall`, `Slim`). See the top of this page.

**Why the first and the last place count.** There the body only touches the frame, in front or behind. But the player is on the way through. One hair further on, or one hair before, the frame is over the player's front or back. A lift never happens at just those two places, because the frame has a thickness. So a head that is too high there is a head that hits the frame.

**Why these are the only ways to fit.** The feet go through the frame without a gap, along slopes and straight up lifts. If the head is above the start of what is in the way at some place in the frame, and the feet are below its end at some place there, then somewhere on the way both are so at once. There a part of the frame is inside the body. The first law shows this for the model.

**Whole units.** Everything is a natural number, as in PM1, and the laws hold for every unit. Sizes in the game are fractions, so a unit exists in which all of them are whole. The model goes from each whole place to the next in a straight line. The highest that the feet get on such a step is at one of its ends, because the floors bend only at whole places and the body rests on the highest one. So how high the head gets in a frame is exact in every such unit. The lowest can be a little less in between, where the body goes over from a falling floor to a rising one. That matters only for a player who goes over a low frame, and with small enough steps it falls on a whole place too. This is an argument and isn't part of the proof.

## What the meaning and the model share

- **`map.bend`:** what a door is, and the sizes.
- **PM1's `map.bend`:** the painted map, how high a tile is and which tile is next.
- **Nothing else.** The meaning takes joined tiles, heights and lifts from PM1's meaning, and the model takes them from PM1's model. PM1's proof shows that the two agree. Doors are written twice. The model goes the way the Rust code does. It finds the highest floor that each door on the whole map joins, makes the two posts and the bar as blocks, and leaves out a bar without a height. Then it moves the body along the way, up and down each lift, and looks for a block inside it. The meaning asks only about the doors on this edge, and only how high the feet get.

If no frame is in the way, the model's answer is PM1's: a way is open when PM1's model says so and no frame is inside the body.

## What it leaves out

- **The Rust code.** This is about the Bend model.
- **Stacked floors.** There is one floor in each column here, as in PM1, so a door joins two tiles at most. Where floors are stacked, the game counts the opening from the highest floor that is joined through the door.
- **Custom surfaces and portals,** as in PM1.
- **Doors where nothing is joined.** Where the next tile is missing, too far up or down, or behind a wall, no way crosses the door. Its opening counts from its own tile then. The model has this rule too, but no law speaks of it.
- **Headroom under roofs and other floors.** Only frames are in the way here.
- **Bodies too wide for their walls.** Where the body and a wall don't fit on one tile, the game shuts ways and tiles beside walls and doors. The laws don't say which.
- **Walls.** They count only as in PM1: two tiles with a wall between them aren't joined. A body that fits between two walls is never inside one beside its way.
- **Each door with its own width.** All doorways on a map are as wide as each other, and all frames as thick, as in the game. Their heights may differ in the model. In the game they don't yet.
- **Whether a door may be used.** The laws are about space. A door that is closed to the player for another reason isn't covered.
- **What gets painted.** The laws start from the painted map, and changing one isn't covered.
- **How a door or a walk looks, and rounding,** as in PM1.

It builds on [PM1](../../painted-map-162/laws/PM1.md) and [HS1](../../highest-support-162/laws/HS1.md), and doesn't change or replace either.
