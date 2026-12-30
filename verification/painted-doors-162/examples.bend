import Base
import ../highest-support-162/order.bend as O
import ../painted-map-162/map.bend as P
import ../painted-map-162/subject.bend as W
import ../painted-map-162/statements.bend as L
import ../painted-map-162/parts/facts.bend as F
import ../painted-map-162/parts/logic.bend as B
import ../painted-map-162/parts/numbers.bend as N
import ./map.bend as D
import ./subject.bend as M
import ./statements.bend as S
import ./proof.bend as Q

# Fixed cases with hand-worked answers, for reading the three laws. They use PM1's laws and none
# of the three here. proof.bend is imported because `--verdict` asks for a proof of each law.

def Yes(b: Bool) -> Type:
  {b == True{} : Bool}

def No(b: Bool) -> Type:
  {b == False{} : Bool}

def tile(x: Nat, z: Nat, h: Nat) -> P.Tile:
  P.Tile{P.Spot{x, z}, h, False{}}

# A ramp painted on the east or the south side of a spot.
def east(x: Nat, z: Nat) -> P.Finish:
  P.Finish{P.Line{P.Spot{x, z}, True{}}, True{}}

def south(x: Nat, z: Nat) -> P.Finish:
  P.Finish{P.Line{P.Spot{x, z}, False{}}, True{}}

# ---------------- Ways through a door ----------------

# Small numbers to work with: a tile is 8 steps wide, the body 2, a doorway 4 and a frame 2. The
# player is 3 tall. Two joined tiles are at most 8 apart, and a ramp rises at most 8 as well.
def Small() -> D.Size:
  D.Size{4n, 1n, 3n, 2n, 1n}

def map(tiles: List<&2, P.Tile>, finishes: List<&2, P.Finish>) -> P.Plan:
  P.Plan{tiles, Nil{}, finishes, 8n, 8n}

# Every way here is between tiles (0, 0) and (1, 0). This is the first one's side of the edge,
# and then the second one's.
def on_first(room: Nat, top: Nat) -> D.Door:
  D.Door{P.Spot{0n, 0n}, P.East{}, room, top}

def on_second(room: Nat, top: Nat) -> D.Door:
  D.Door{P.Spot{1n, 0n}, P.West{}, room, top}

# The model finds the way open there and back, or neither.
def there(+plan: P.Plan, +doors: List<&2, D.Door>, +size: D.Size) -> Bool:
  M.open(plan, doors, P.Spot{0n, 0n}, P.East{}, size)

def back(+plan: P.Plan, +doors: List<&2, D.Door>, +size: D.Size) -> Bool:
  M.open(plan, doors, P.Spot{1n, 0n}, P.West{}, size)

def Open(+plan: P.Plan, +doors: List<&2, D.Door>, +size: D.Size) -> Type:
  Pair(Yes(there(plan, doors, size)), Yes(back(plan, doors, size)))

def Shut(+plan: P.Plan, +doors: List<&2, D.Door>, +size: D.Size) -> Type:
  Pair(No(there(plan, doors, size)), No(back(plan, doors, size)))

def step(h: Nat) -> P.Plan:
  map([tile(0n, 0n, 0n), tile(1n, 0n, h)], Nil{})

def slope(h: Nat) -> P.Plan:
  map([tile(0n, 0n, 0n), tile(1n, 0n, h)], [east(0n, 0n)])

# A doorway as high as the player is open on any step, whichever tile the door is painted on.
def steps() -> Pair(Pair(Open(step(1n), [on_first(3n, 6n)], Small()), Open(step(1n), [on_second(3n, 6n)], Small())),
    Pair(Pair(Open(step(8n), [on_first(3n, 6n)], Small()), Open(step(8n), [on_second(3n, 6n)], Small())), Open(step(2n), [on_first(3n, 6n), on_second(3n, 6n)], Small()))):
  ((({==}, {==}), ({==}, {==})), ((({==}, {==}), ({==}, {==})), ({==}, {==})))

# One lower than the player is shut on either tile, and one such door is enough.
def low_doorways() -> Pair(Pair(Shut(step(0n), [on_first(2n, 6n)], Small()), Shut(step(1n), [on_first(2n, 6n)], Small())),
    Pair(Shut(step(1n), [on_second(2n, 6n)], Small()), Shut(step(1n), [on_first(3n, 6n), on_second(2n, 6n)], Small()))):
  ((({==}, {==}), ({==}, {==})), (({==}, {==}), ({==}, {==})))

# A doorway of 1 in a frame of 6. On the lower tile of a step of 4 the bar goes from 5 to 6. On a
# step of 5 it would start at the frame's top, so there is none. On the higher tile there always is.
def bars() -> Pair(Pair(Shut(step(4n), [on_first(1n, 6n)], Small()), Open(step(5n), [on_first(1n, 6n)], Small())),
    Pair(Shut(step(5n), [on_second(1n, 6n)], Small()), Shut(step(5n), [on_first(1n, 6n), on_second(1n, 6n)], Small()))):
  ((({==}, {==}), ({==}, {==})), (({==}, {==}), ({==}, {==})))

# With a ramp between the two, the body is still in the frame 6 steps on. Its front is 7 steps up
# the ramp of 8 then, so the feet are at 7 and the head at 10. A doorway of 2 ends at 8 + 2. So
# it's open on that ramp, and one of 1 isn't. On a step of 8 the one of 2 is shut.
def slopes() -> Pair(Pair(Open(slope(8n), [on_first(3n, 6n)], Small()), Open(slope(8n), [on_second(3n, 6n)], Small())),
    Pair(Open(slope(8n), [on_second(2n, 6n)], Small()), Pair(Shut(slope(8n), [on_second(1n, 6n)], Small()), Shut(step(8n), [on_second(2n, 6n)], Small())))):
  ((({==}, {==}), ({==}, {==})), (({==}, {==}), (({==}, {==}), ({==}, {==}))))

# Ramps straight on along the way don't lift the player into the bar either.
def straight_on() -> Open(map([tile(0n, 0n, 0n), tile(1n, 0n, 8n), tile(2n, 0n, 16n)], [east(0n, 0n), east(1n, 0n)]), [on_first(3n, 14n), on_second(3n, 6n)], Small()):
  ({==}, {==})

# A step of `h`, and ramps from the higher tile on around the corner, `k` each. At the edge of the
# body the floor is `k` / 4 above that tile. So with 1 to spare the way is open for 4 and shut for
# 5. With 2 to spare it's open for 8, the most that a ramp can rise.
def turn(+h: Nat, +k: Nat) -> P.Plan:
  map([tile(0n, 0n, 0n), tile(1n, 0n, h), tile(1n, 1n, Nat.add(h, k)), tile(0n, 1n, Nat.add(h, Nat.double(k)))], [south(1n, 0n), east(0n, 1n)])

def turns() -> Pair(Pair(Open(turn(0n, 4n), [on_first(4n, 6n)], Small()), Shut(turn(0n, 5n), [on_first(4n, 6n)], Small())), Open(turn(0n, 8n), [on_first(5n, 7n)], Small())):
  ((({==}, {==}), ({==}, {==})), ({==}, {==}))

# The same on a step of 1. On a step of 2 the door on the lower tile has no bar, so no ramp shuts
# it. The one on the higher tile has.
def turns_on_a_step() -> Pair(Pair(Open(turn(1n, 4n), [on_first(4n, 6n), on_second(4n, 6n)], Small()), Pair(Shut(turn(1n, 5n), [on_first(4n, 6n)], Small()), Shut(turn(1n, 5n), [on_second(4n, 6n)], Small()))),
    Pair(Open(turn(2n, 8n), [on_first(4n, 6n)], Small()), Shut(turn(2n, 5n), [on_second(4n, 6n)], Small()))):
  ((({==}, {==}), (({==}, {==}), ({==}, {==}))), (({==}, {==}), ({==}, {==})))

# What counts is how far the two ramps climb together. A ramp of 6 and one of 2 more leave the door
# open, and 7 and 2 more shut it.
def uneven(+a: Nat, +c: Nat) -> P.Plan:
  map([tile(0n, 0n, 0n), tile(1n, 0n, 0n), tile(1n, 1n, a), tile(0n, 1n, c)], [south(1n, 0n), east(0n, 1n)])

def climbs_together() -> Pair(Open(uneven(6n, 8n), [on_first(4n, 6n)], Small()), Shut(uneven(7n, 9n), [on_first(4n, 6n)], Small())):
  (({==}, {==}), ({==}, {==}))

# And that is exactly the third law's share: 1 to spare is enough for a climb of 8, not of 9.
def Spare(+climb: Nat) -> Type:
  S.Passes(uneven(0n, 0n), P.Spot{0n, 0n}, P.East{}, Small(), S.share(Small(), climb), on_first(4n, 6n))

def spare() -> Spare(8n):
  Inr{({==}, Inr{{==}})}

def no_spare(pass: Spare(9n)) -> Empty:
  match pass:
    case Inl{none}:
      O.false_not_true(none)
    case Inr{(_, Inl{bare})}:
      O.false_not_true(bare)
    case Inr{(_, Inr{tall})}:
      O.false_not_true(tall)

# Only one ramp beside the way, which goes up by 8 from the second tile and ends there. It lifts
# the player as far as two ramps of 4 do. One that goes down doesn't lift the player at all.
def one_beside(+a: Nat, c: Nat) -> P.Plan:
  map([tile(0n, 0n, a), tile(1n, 0n, a), tile(1n, 1n, c)], [south(1n, 0n)])

def ramps_beside() -> Pair(Pair(Open(one_beside(0n, 8n), [on_first(4n, 6n)], Small()), Shut(one_beside(0n, 8n), [on_first(3n, 6n)], Small())), Open(one_beside(8n, 0n), [on_first(3n, 6n)], Small())):
  ((({==}, {==}), ({==}, {==})), ({==}, {==}))

# Three ramps that wind up around one corner, 4 each, and a door on the first of them. The corner
# is halfway between the lowest and the highest of the four tiles, so it's only 2 above the higher
# tile of the door. That lifts the player by half as much as `turn` with ramps of 4 does.
def winding() -> Open(map([tile(0n, 0n, 0n), tile(1n, 0n, 4n), tile(1n, 1n, 8n), tile(0n, 1n, 12n)], [east(0n, 0n), south(1n, 0n), east(0n, 1n)]), [on_first(4n, 9n), on_second(4n, 9n)], Small()):
  ({==}, {==})

# A body as wide as the doorway goes through, and a wider one doesn't. Without the door the wider
# one does too.
def widths() -> Pair(Open(step(0n), [on_first(4n, 6n)], D.Size{4n, 2n, 3n, 2n, 1n}), Pair(Shut(step(0n), [on_first(4n, 6n)], D.Size{4n, 3n, 3n, 2n, 1n}), Open(step(0n), Nil{}, D.Size{4n, 3n, 3n, 2n, 1n}))):
  (({==}, {==}), (({==}, {==}), ({==}, {==})))

# Doors nobody could fit through, on all the other sides of the two tiles. The way stays open.
def others() -> List<&2, D.Door>:
  [D.Door{P.Spot{0n, 0n}, P.West{}, 0n, 9n}, D.Door{P.Spot{0n, 0n}, P.North{}, 0n, 9n}, D.Door{P.Spot{0n, 0n}, P.South{}, 0n, 9n},
    D.Door{P.Spot{1n, 0n}, P.East{}, 0n, 9n}, D.Door{P.Spot{1n, 0n}, P.North{}, 0n, 9n}, D.Door{P.Spot{1n, 0n}, P.South{}, 0n, 9n}]

def doors_elsewhere() -> Open(step(2n), others(), Small()):
  ({==}, {==})

# A body wider than the doorway has to go over the whole frame, or beneath it. Here the doorway
# has no width. A low frame stands at the foot of a ramp of 6. 2 steps on, the body comes to it and
# its front is 3 steps up the ramp of 8, so the feet are at 18/8. They're over a frame of 2 all the
# way through, and not over one of 3.
def Narrow(tall: Nat) -> D.Size:
  D.Size{4n, 1n, tall, 0n, 1n}

def low_frames() -> Pair(Open(slope(6n), [on_first(1n, 2n)], Narrow(3n)), Shut(slope(6n), [on_first(1n, 3n)], Narrow(3n))):
  (({==}, {==}), ({==}, {==}))

# Past the whole frame at once. The door is on the higher tile of a step of 3, in a frame only 1
# high, from 3 to 4. Ramps of 4 around the corner lift the body to 4 as soon as it touches that
# tile. So it's beneath the frame before the lift and over it after, but not on the way up.
def past_the_frame() -> Pair(Shut(turn(3n, 4n), [on_second(0n, 1n)], Narrow(3n)), Open(turn(3n, 4n), [on_second(0n, 0n)], Narrow(3n))):
  (({==}, {==}), ({==}, {==}))

# A door on the high end of a ramp of 16 (this map allows that). Its frame stands at 16 and hangs
# above the ramp. In the frame the feet get to 14 at most. So one who is 2 tall goes beneath the
# frame, and one who is 3 tall doesn't.
def high() -> P.Plan:
  P.Plan{[tile(0n, 0n, 0n), tile(1n, 0n, 16n)], Nil{}, [east(0n, 0n)], 16n, 16n}

def hanging_frames() -> Pair(Open(high(), [on_second(4n, 6n)], Narrow(2n)), Shut(high(), [on_second(4n, 6n)], Narrow(3n))):
  (({==}, {==}), ({==}, {==}))

# ---------------- Asking the meaning ----------------

# `Fits` is about every height of the feet at every place in a frame. PM1's first and third law
# say which heights those are, so for a map with numbers in it they can be tried one by one.

# This height is fine: under the bar, or else over the frame. `end` is how high that is.
def fine(under: Bool, tall: Nat, end: Nat, y: Nat) -> Bool:
  match under:
    case True{}:
      Nat.is_le(Nat.add(y, tall), end)
    case False{}:
      Nat.is_le(end, y)

def fine_height(y: Maybe<&2, Nat>, under: Bool, tall: Nat, end: Nat) -> Bool:
  match y:
    case Some{y}:
      fine(under, tall, end, y)
    case None{}:
      True{}

def fine_lift(lift: Maybe<&2, P.Lift>, +under: Bool, +tall: Nat, +end: Nat) -> Bool:
  match lift:
    case Some{P.Lift{low, high}}:
      fine(under, tall, end, low) && fine(under, tall, end, high)
    case None{}:
      True{}

def Way(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +gone: Nat, +y: Nat) -> Type:
  S.Feet(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y)

def fine_at(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +under: Bool, +tall: Nat, +end: Nat, +gone: Nat) -> Bool:
  L.there(plan, s, half, P.Walking{ahead, gone}) && (fine_height(W.player(plan, s, P.Walking{ahead, gone}, half, body), under, tall, end)
    && fine_lift(W.lift(plan, s, ahead, gone, half, body), under, tall, end))

def between(under: Bool, +tall: Nat, +end: Nat, +low: Nat, +y: Nat, +high: Nat, up: L.AtMost(low, y), down: L.AtMost(y, high),
    ends: Yes(fine(under, tall, end, low) && fine(under, tall, end, high))) -> Yes(fine(under, tall, end, y)):
  match under:
    case True{}:
      O.trans(Nat.add(y, tall), Nat.add(high, tall), end, N.add_both(y, high, tall, tall, down, O.refl(tall)), B.and_right(fine(True{}, tall, end, low), fine(True{}, tall, end, high), ends))
    case False{}:
      O.trans(end, low, y, B.and_left(fine(False{}, tall, end, low), fine(False{}, tall, end, high), ends), up)

def by_height(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +gone: Nat, +y: Nat, fits: L.AtMost(1n+body, half),
    right: L.Stands(plan, s, P.Walking{ahead, gone}, half, body, Some{y})) -> {W.player(plan, s, P.Walking{ahead, gone}, half, body) == Some{y} : Maybe<&2, Nat>}:
  Pair.snd({W.player(plan, s, P.Walking{ahead, gone}, half, body) == Some{y} : Maybe<&2, Nat>} -> L.Stands(plan, s, P.Walking{ahead, gone}, half, body, Some{y}),
    L.Stands(plan, s, P.Walking{ahead, gone}, half, body, Some{y}) -> {W.player(plan, s, P.Walking{ahead, gone}, half, body) == Some{y} : Maybe<&2, Nat>},
    L.player_stands_on_the_highest_floor(plan, s, P.Walking{ahead, gone}, half, body, fits, Some{y}))(right)

def Lift(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +gone: Nat, +low: Nat, +high: Nat) -> Type:
  {W.lift(plan, s, ahead, gone, half, body) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}

def There(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +gone: Nat, +low: Nat, +high: Nat) -> Type:
  L.LiftAt(plan, s, ahead, gone, half, body, P.Lift{low, high})

def Bounds(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +low: Nat, +high: Nat) -> Type:
  Pair(L.Low(plan, half, body, P.Lift{low, high}),
    No(L.on_ramp(plan, s) || L.on_ramp(plan, P.next(s, ahead))) -> L.Plain(plan, s, ahead, half, P.Lift{low, high}))

def by_lift(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +gone: Nat, +low: Nat, +high: Nat, fits: L.AtMost(1n+body, half),
    there: There(plan, s, ahead, half, body, gone, low, high)) -> Lift(plan, s, ahead, half, body, gone, low, high):
  Pair.snd(Lift(plan, s, ahead, half, body, gone, low, high) -> There(plan, s, ahead, half, body, gone, low, high),
    There(plan, s, ahead, half, body, gone, low, high) -> Lift(plan, s, ahead, half, body, gone, low, high),
    Pair.fst(L.Exactly(Lift(plan, s, ahead, half, body, gone, low, high), There(plan, s, ahead, half, body, gone, low, high)),
      There(plan, s, ahead, half, body, gone, low, high) -> Bounds(plan, s, ahead, half, body, low, high),
      L.lifts_are_low(plan, s, ahead, gone, half, body, fits, P.Lift{low, high})))(there)

def fine_feet(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +under: Bool, +tall: Nat, +end: Nat, +gone: Nat, +y: Nat,
    fits: L.AtMost(1n+body, half), there: Yes(L.there(plan, s, half, P.Walking{ahead, gone})),
    all: Yes(fine_height(W.player(plan, s, P.Walking{ahead, gone}, half, body), under, tall, end)
      && fine_lift(W.lift(plan, s, ahead, gone, half, body), under, tall, end)),
    feet: Way(plan, s, ahead, half, body, gone, y)) -> Yes(fine(under, tall, end, y)):
  match feet:
    case Inl{highest}:
      %by_height(plan, s, ahead, half, body, gone, y, fits, (there, highest)) : Yes(fine_height(_, under, tall, end))
      B.and_left(fine_height(W.player(plan, s, P.Walking{ahead, gone}, half, body), under, tall, end), fine_lift(W.lift(plan, s, ahead, gone, half, body), under, tall, end), all)
    case Inr{lifted}:
      (+low, (+high, (lifted, (up, down)))) = lifted
      between(under, tall, end, low, y, high, up, down,
        %by_lift(plan, s, ahead, half, body, gone, low, high, fits, (there, lifted)) : Yes(fine_lift(_, under, tall, end))
        B.and_right(fine_height(W.player(plan, s, P.Walking{ahead, gone}, half, body), under, tall, end), fine_lift(W.lift(plan, s, ahead, gone, half, body), under, tall, end), all))

# Every place up to `n` steps on that is in the doorway.
def fine_or_not_in(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +reach: Nat, +under: Bool, +tall: Nat, +end: Nat, +gone: Nat) -> Bool:
  Bool.not(Nat.is_le(half, Nat.add(gone, reach))) || fine_at(plan, s, ahead, half, body, under, tall, end, gone)

def fine_up_to(+n: Nat, +plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +reach: Nat, +under: Bool, +tall: Nat, +end: Nat) -> Bool:
  match n:
    case 0n:
      fine_or_not_in(plan, s, ahead, half, body, reach, under, tall, end, 0n)
    case 1n+k:
      fine_or_not_in(plan, s, ahead, half, body, reach, under, tall, end, 1n+k) && fine_up_to(k, plan, s, ahead, half, body, reach, under, tall, end)

def last(+n: Nat, +gone: Nat, le: L.AtMost(gone, 1n+n), no: No(Nat.is_le(gone, n))) -> {1n+n == gone : Nat}:
  O.antisym(1n+n, gone, N.above(gone, n, no), le)

def look_up(+n: Nat, +plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +reach: Nat, +under: Bool, +tall: Nat, +end: Nat, +gone: Nat,
    +le: F.Le(gone, n), +all: F.Yes(fine_up_to(n, plan, s, ahead, half, body, reach, under, tall, end))) -> Yes(fine_or_not_in(plan, s, ahead, half, body, reach, under, tall, end, gone)):
  match n:
    case 0n:
      %O.antisym(0n, gone, O.zero_le(gone), F.true(Nat.is_le(gone, 0n), le)) : Yes(fine_or_not_in(plan, s, ahead, half, body, reach, under, tall, end, _))
      F.true(fine_or_not_in(plan, s, ahead, half, body, reach, under, tall, end, 0n), all)
    case 1n+k:
      F.cases(Yes(fine_or_not_in(plan, s, ahead, half, body, reach, under, tall, end, gone)), gone, k,
        less => look_up(k, plan, s, ahead, half, body, reach, under, tall, end, gone, less,
          F.yes(fine_up_to(k, plan, s, ahead, half, body, reach, under, tall, end),
            B.and_right(fine_or_not_in(plan, s, ahead, half, body, reach, under, tall, end, 1n+k), fine_up_to(k, plan, s, ahead, half, body, reach, under, tall, end),
              F.true(fine_up_to(1n+k, plan, s, ahead, half, body, reach, under, tall, end), all)))),
        no => %last(k, gone, F.true(Nat.is_le(gone, 1n+k), le), F.false(Nat.is_le(gone, k), no)) : Yes(fine_or_not_in(plan, s, ahead, half, body, reach, under, tall, end, _))
          B.and_left(fine_or_not_in(plan, s, ahead, half, body, reach, under, tall, end, 1n+k), fine_up_to(k, plan, s, ahead, half, body, reach, under, tall, end),
            F.true(fine_up_to(1n+k, plan, s, ahead, half, body, reach, under, tall, end), all)))

def in_it(b: Bool, -c: Bool, yes: Yes(b), all: Yes(Bool.not(b) || c)) -> Yes(c):
  match b:
    case True{}:
      all
    case False{}:
      Empty.absurd(Yes(c), O.false_not_true(yes))

# So where every place in the doorway is fine, every height of the feet there is.
def tried(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +reach: Nat, +under: Bool, +tall: Nat, +end: Nat, fits: L.AtMost(1n+body, half),
    all: Yes(fine_up_to(Nat.add(half, reach), plan, s, ahead, half, body, reach, under, tall, end)), +gone: Nat, near: L.Near(gone, half, reach), +y: Nat,
    feet: Way(plan, s, ahead, half, body, gone, y)) -> Yes(fine(under, tall, end, y)):
  (up, down) = near
  +at = F.yes(fine_at(plan, s, ahead, half, body, under, tall, end, gone), in_it(Nat.is_le(half, Nat.add(gone, reach)), fine_at(plan, s, ahead, half, body, under, tall, end, gone), down, look_up(Nat.add(half, reach), plan, s, ahead, half, body, reach, under, tall, end, gone,
    F.yes(Nat.is_le(gone, Nat.add(half, reach)), up), F.yes(fine_up_to(Nat.add(half, reach), plan, s, ahead, half, body, reach, under, tall, end), all))))
  +heights = fine_height(W.player(plan, s, P.Walking{ahead, gone}, half, body), under, tall, end) && fine_lift(W.lift(plan, s, ahead, gone, half, body), under, tall, end)
  fine_feet(plan, s, ahead, half, body, under, tall, end, gone, y, fits,
    B.and_left(L.there(plan, s, half, P.Walking{ahead, gone}), heights, F.true(fine_at(plan, s, ahead, half, body, under, tall, end, gone), at)),
    B.and_right(L.there(plan, s, half, P.Walking{ahead, gone}), heights, F.true(fine_at(plan, s, ahead, half, body, under, tall, end, gone), at)), feet)

# The player fits through this door, on the way east from tile (0, 0).
def Fit(+plan: P.Plan, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat) -> Type:
  S.Fits(plan, P.Spot{0n, 0n}, P.East{}, D.Size{half, body, tall, wide, thick}, D.Door{at, side, room, top})

# From where up the frame is in the way, and up to where, as the heights in the answers.
def from(+plan: P.Plan, +half: Nat, +body: Nat, +wide: Nat, +at: P.Spot, room: Nat) -> Nat:
  Nat.mul(S.start(plan, P.Spot{0n, 0n}, P.East{}, D.Size{half, body, 0n, wide, 0n}, D.Door{at, P.East{}, room, 0n}), Nat.add(half, half))

def to(+plan: P.Plan, +half: Nat, +at: P.Spot, top: Nat) -> Nat:
  Nat.mul(S.end(plan, D.Door{at, P.East{}, 0n, top}), Nat.add(half, half))

def goes_under(+plan: P.Plan, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half),
    +all: F.Yes(fine_up_to(Nat.add(half, Nat.add(body, thick)), plan, P.Spot{0n, 0n}, P.East{}, half, body, Nat.add(body, thick), True{}, Nat.mul(tall, Nat.add(half, half)), from(plan, half, body, wide, at, room)))) ->
    Fit(plan, half, body, tall, wide, thick, at, side, room, top):
  Inr{Inl{+gone => near => +y => feet => tried(plan, P.Spot{0n, 0n}, P.East{}, half, body, Nat.add(body, thick), True{}, Nat.mul(tall, Nat.add(half, half)), from(plan, half, body, wide, at, room),
    F.true(Nat.is_le(1n+body, half), fits),
    F.true(fine_up_to(Nat.add(half, Nat.add(body, thick)), plan, P.Spot{0n, 0n}, P.East{}, half, body, Nat.add(body, thick), True{}, Nat.mul(tall, Nat.add(half, half)), from(plan, half, body, wide, at, room)), all), gone, near, y, feet)}}

def goes_over(+plan: P.Plan, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half),
    +all: F.Yes(fine_up_to(Nat.add(half, Nat.add(body, thick)), plan, P.Spot{0n, 0n}, P.East{}, half, body, Nat.add(body, thick), False{}, 0n, to(plan, half, at, top)))) ->
    Fit(plan, half, body, tall, wide, thick, at, side, room, top):
  Inr{Inr{+gone => near => +y => feet => tried(plan, P.Spot{0n, 0n}, P.East{}, half, body, Nat.add(body, thick), False{}, 0n, to(plan, half, at, top),
    F.true(Nat.is_le(1n+body, half), fits),
    F.true(fine_up_to(Nat.add(half, Nat.add(body, thick)), plan, P.Spot{0n, 0n}, P.East{}, half, body, Nat.add(body, thick), False{}, 0n, to(plan, half, at, top)), all), gone, near, y, feet)}}

# The feet are at `y` at this place, because the model stands there (PM1's first law).
def stands(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +gone: Nat, +y: Nat, fits: L.AtMost(1n+body, half),
    found: {W.player(plan, s, P.Walking{ahead, gone}, half, body) == Some{y} : Maybe<&2, Nat>}) -> Way(plan, s, ahead, half, body, gone, y):
  Inl{Pair.snd(Yes(L.there(plan, s, half, P.Walking{ahead, gone})), L.Highest(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y),
    Pair.fst({W.player(plan, s, P.Walking{ahead, gone}, half, body) == Some{y} : Maybe<&2, Nat>} -> L.Stands(plan, s, P.Walking{ahead, gone}, half, body, Some{y}),
      L.Stands(plan, s, P.Walking{ahead, gone}, half, body, Some{y}) -> {W.player(plan, s, P.Walking{ahead, gone}, half, body) == Some{y} : Maybe<&2, Nat>},
      L.player_stands_on_the_highest_floor(plan, s, P.Walking{ahead, gone}, half, body, fits, Some{y}))(found))}

# Or at the low end of a lift there (PM1's third law).
def starts(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +gone: Nat, +low: Nat, +high: Nat, fits: L.AtMost(1n+body, half),
    found: Lift(plan, s, ahead, half, body, gone, low, high), up: L.AtMost(low, high)) -> Way(plan, s, ahead, half, body, gone, low):
  Inr{(low, (high, (Pair.snd(Yes(L.there(plan, s, half, P.Walking{ahead, gone})), L.Lifted(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), low, high),
    Pair.fst(Lift(plan, s, ahead, half, body, gone, low, high) -> There(plan, s, ahead, half, body, gone, low, high),
      There(plan, s, ahead, half, body, gone, low, high) -> Lift(plan, s, ahead, half, body, gone, low, high),
      Pair.fst(L.Exactly(Lift(plan, s, ahead, half, body, gone, low, high), There(plan, s, ahead, half, body, gone, low, high)),
        There(plan, s, ahead, half, body, gone, low, high) -> Bounds(plan, s, ahead, half, body, low, high),
        L.lifts_are_low(plan, s, ahead, gone, half, body, fits, P.Lift{low, high})))(found)), (O.refl(low), up))))}

# The types below are long once they are worked out. A function with a parameter keeps the kernel
# from doing that, so some of these have one of type Unit that they don't use.
def Refused(+plan: P.Plan, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat) -> Type:
  Fit(plan, half, body, tall, wide, thick, at, side, room, top) -> Empty

# How far from one to the other: 0 if nothing of the frame is in the way.
def bar(+plan: P.Plan, +half: Nat, +body: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat) -> Bool:
  Nat.is_le(S.end(plan, D.Door{at, side, room, top}), S.start(plan, P.Spot{0n, 0n}, P.East{}, D.Size{half, body, 0n, wide, thick}, D.Door{at, side, room, top}))

# The player doesn't fit if some part of the frame is in the way, the head is too high at one place
# in the frame, `gone` steps on with the feet at `y`, and the feet are too low at one, `gone2`
# steps on and at `y2`.
def refused.by(+plan: P.Plan, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat,
    some: No(bar(plan, half, body, wide, thick, at, side, room, top)),
    +gone: Nat, +y: Nat, near: L.Near(gone, half, Nat.add(body, thick)), feet: Way(plan, P.Spot{0n, 0n}, P.East{}, half, body, gone, y),
    high: No(fine(True{}, Nat.mul(tall, Nat.add(half, half)), from(plan, half, body, wide, at, room), y)),
    +gone2: Nat, +y2: Nat, near2: L.Near(gone2, half, Nat.add(body, thick)), feet2: Way(plan, P.Spot{0n, 0n}, P.East{}, half, body, gone2, y2),
    low: No(fine(False{}, 0n, to(plan, half, at, top), y2)), fits: Fit(plan, half, body, tall, wide, thick, at, side, room, top)) -> Empty:
  match fits:
    case Inl{none}:
      O.clash(bar(plan, half, body, wide, thick, at, side, room, top), some, none)
    case Inr{Inl{under}}:
      O.clash(fine(True{}, Nat.mul(tall, Nat.add(half, half)), from(plan, half, body, wide, at, room), y), high, under(gone, near, y, feet))
    case Inr{Inr{over}}:
      O.clash(fine(False{}, 0n, to(plan, half, at, top), y2), low, over(gone2, near2, y2, feet2))

def refused(+plan: P.Plan, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat,
    some: No(bar(plan, half, body, wide, thick, at, side, room, top)),
    +gone: Nat, +y: Nat, near: L.Near(gone, half, Nat.add(body, thick)), feet: Way(plan, P.Spot{0n, 0n}, P.East{}, half, body, gone, y),
    high: No(fine(True{}, Nat.mul(tall, Nat.add(half, half)), from(plan, half, body, wide, at, room), y)),
    +gone2: Nat, +y2: Nat, near2: L.Near(gone2, half, Nat.add(body, thick)), feet2: Way(plan, P.Spot{0n, 0n}, P.East{}, half, body, gone2, y2),
    low: No(fine(False{}, 0n, to(plan, half, at, top), y2))) -> Refused(plan, half, body, tall, wide, thick, at, side, room, top):
  fits => refused.by(plan, half, body, tall, wide, thick, at, side, room, top, some, gone, y, near, feet, high, gone2, y2, near2, feet2, low, fits)

# ---------------- Through a door, in the words of the meaning ----------------

# The player fits under the bar of a doorway as high as the player, on a step of 8, with the door
# on the higher tile.
def fits_under() -> Fit(step(8n), 4n, 1n, 3n, 2n, 1n, P.Spot{1n, 0n}, P.West{}, 3n, 6n):
  goes_under(step(8n), 4n, 1n, 3n, 2n, 1n, P.Spot{1n, 0n}, P.West{}, 3n, 6n, Unit{}, Unit{})

# On the lower tile that door has no bar at a step of 3 or more.
def fits_without_a_bar() -> Fit(step(3n), 4n, 1n, 3n, 2n, 1n, P.Spot{0n, 0n}, P.East{}, 3n, 6n):
  Inl{{==}}

# A doorway one lower than the player, on the lower tile of a step of 1. 3 steps on, the front of
# the body is on the higher tile and the feet are at 1, or 8 times a tile. The head is at 4 and the
# bar goes from 3 to 6.
def low_doorway_is_refused(_: Unit) -> Refused(step(1n), 4n, 1n, 3n, 2n, 1n, P.Spot{0n, 0n}, P.East{}, 2n, 6n):
  refused(step(1n), 4n, 1n, 3n, 2n, 1n, P.Spot{0n, 0n}, P.East{}, 2n, 6n, {==}, 3n, 8n, ({==}, {==}),
    stands(step(1n), P.Spot{0n, 0n}, P.East{}, 4n, 1n, 3n, 8n, {==}, {==}), {==}, 3n, 8n, ({==}, {==}),
    stands(step(1n), P.Spot{0n, 0n}, P.East{}, 4n, 1n, 3n, 8n, {==}, {==}), {==})

# Nor does a body wider than the doorway fit, on level tiles. The posts are in its way.
def width_is_refused(_: Unit) -> Refused(step(0n), 4n, 3n, 3n, 2n, 1n, P.Spot{0n, 0n}, P.East{}, 4n, 6n):
  refused(step(0n), 4n, 3n, 3n, 2n, 1n, P.Spot{0n, 0n}, P.East{}, 4n, 6n, {==}, 4n, 0n, ({==}, {==}),
    stands(step(0n), P.Spot{0n, 0n}, P.East{}, 4n, 3n, 4n, 0n, {==}, {==}), {==}, 4n, 0n, ({==}, {==}),
    stands(step(0n), P.Spot{0n, 0n}, P.East{}, 4n, 3n, 4n, 0n, {==}, {==}), {==})

# With a doorway too narrow, over the low frame on the ramp, and beneath the one that hangs above it.
def fits_over() -> Fit(slope(6n), 4n, 1n, 3n, 0n, 1n, P.Spot{0n, 0n}, P.East{}, 1n, 2n):
  goes_over(slope(6n), 4n, 1n, 3n, 0n, 1n, P.Spot{0n, 0n}, P.East{}, 1n, 2n, Unit{}, Unit{})

def fits_beneath() -> Fit(high(), 4n, 1n, 2n, 0n, 1n, P.Spot{1n, 0n}, P.West{}, 4n, 6n):
  goes_under(high(), 4n, 1n, 2n, 0n, 1n, P.Spot{1n, 0n}, P.West{}, 4n, 6n, Unit{}, Unit{})

# Under a corner where ramps turn, with nothing to spare: the feet get to 1 there and the head to 4.
def fits_at_a_turn() -> Fit(turn(0n, 4n), 4n, 1n, 3n, 2n, 1n, P.Spot{0n, 0n}, P.East{}, 4n, 6n):
  goes_under(turn(0n, 4n), 4n, 1n, 3n, 2n, 1n, P.Spot{0n, 0n}, P.East{}, 4n, 6n, Unit{}, Unit{})

# With ramps of 5 they get to 5/4, or 10 times an eighth, where the back of the body leaves the
# frame. The head is at 17/4 then, and the bar goes from 4 to 6.
def turn_is_refused(_: Unit) -> Refused(turn(0n, 5n), 4n, 1n, 3n, 2n, 1n, P.Spot{0n, 0n}, P.East{}, 4n, 6n):
  refused(turn(0n, 5n), 4n, 1n, 3n, 2n, 1n, P.Spot{0n, 0n}, P.East{}, 4n, 6n, {==}, 6n, 10n, ({==}, {==}),
    stands(turn(0n, 5n), P.Spot{0n, 0n}, P.East{}, 4n, 1n, 6n, 10n, {==}, {==}), {==}, 6n, 10n, ({==}, {==}),
    stands(turn(0n, 5n), P.Spot{0n, 0n}, P.East{}, 4n, 1n, 6n, 10n, {==}, {==}), {==})

# A place is in the frame from where the front of the body comes to it, 2 steps on, to where its
# back leaves it, 6 steps on.
def frame_places() -> Pair(L.Near(2n, 4n, 2n), L.Near(6n, 4n, 2n)):
  (({==}, {==}), ({==}, {==}))

def too_early(near: L.Near(1n, 4n, 2n)) -> Empty:
  (_, late) = near
  O.false_not_true(late)

def too_late(near: L.Near(7n, 4n, 2n)) -> Empty:
  (early, _) = near
  O.false_not_true(early)

# ---------------- The rules for painting, at the default sizes ----------------

# One step is 50 mm, so a tile is 40 steps wide, the body 10, a doorway 24 and a frame 4. A height
# counts 25 mm, which is 0.01 on the map: the player is 72 tall, a doorway 88 high and its frame
# 120. Two joined tiles are at most 70 apart (0.7), and a ramp rises at most 80 (a tile's width).
def Usual() -> D.Size:
  D.Size{20n, 5n, 72n, 12n, 2n}

def usual(h: Nat) -> P.Plan:
  P.Plan{[tile(0n, 0n, 0n), tile(1n, 0n, h)], Nil{}, Nil{}, 70n, 80n}

def Pass(+h: Nat, +size: D.Size, +more: Nat, +door: D.Door) -> Type:
  S.Passes(usual(h), P.Spot{0n, 0n}, P.East{}, size, more, door)

# On either tile of any step, down to a doorway of 1800 mm, and not one of 1775 mm.
def passes() -> Pair(Pass(70n, Usual(), 0n, on_first(88n, 120n)), Pair(Pass(70n, Usual(), 0n, on_second(88n, 120n)), Pass(20n, Usual(), 0n, on_second(72n, 120n)))):
  (Inr{({==}, Inr{{==}})}, (Inr{({==}, Inr{{==}})}, Inr{({==}, Inr{{==}})}))

def low_doorway(pass: Pass(20n, Usual(), 0n, on_second(71n, 120n))) -> Empty:
  match pass:
    case Inl{none}:
      O.false_not_true(none)
    case Inr{(_, Inl{bare})}:
      O.false_not_true(bare)
    case Inr{(_, Inr{tall})}:
      O.false_not_true(tall)

# The bar is gone from a step of 0.32 on, and there at 0.31, if the door is on the lower tile. The
# first law and the painter's rule each say so in their own words.
def Gone(+h: Nat, +door: D.Door) -> Type:
  Pair(S.NoBar(usual(h), P.Spot{0n, 0n}, P.East{}, Usual(), door), S.Bare(usual(h), P.Spot{0n, 0n}, P.East{}, door))

def Kept(+h: Nat, +door: D.Door) -> Type:
  Pair(S.NoBar(usual(h), P.Spot{0n, 0n}, P.East{}, Usual(), door) -> Empty, S.Bare(usual(h), P.Spot{0n, 0n}, P.East{}, door) -> Empty)

def no_bar() -> Gone(32n, on_first(88n, 120n)):
  ({==}, {==})

def a_bar() -> Kept(31n, on_first(88n, 120n)):
  (none => O.false_not_true(none), none => O.false_not_true(none))

def a_bar_above() -> Kept(70n, on_second(88n, 120n)):
  (none => O.false_not_true(none), none => O.false_not_true(none))

# Without a bar a player of any height passes, and a body wider than the doorway still doesn't. A
# frame without any height is in nobody's way.
def tall_player() -> Pass(32n, D.Size{20n, 5n, 500n, 12n, 2n}, 0n, on_first(88n, 120n)):
  Inr{({==}, Inl{{==}})}

def wide_player(pass: Pass(32n, D.Size{20n, 13n, 72n, 12n, 2n}, 0n, on_first(88n, 120n))) -> Empty:
  match pass:
    case Inl{none}:
      O.false_not_true(none)
    case Inr{(wide, _)}:
      O.false_not_true(wide)

def no_frame() -> Pass(0n, D.Size{20n, 13n, 72n, 12n, 2n}, 0n, on_first(0n, 0n)):
  Inl{{==}}

# With ramps that climb to 1.28 beside the way, their share is just what the default doorway has
# to spare.
def Room(+climb: Nat, +door: D.Door) -> Type:
  Pass(0n, Usual(), S.share(Usual(), climb), door)

def room_for_ramps() -> Pair(Room(128n, on_first(88n, 120n)), Room(140n, on_first(90n, 120n))):
  (Inr{({==}, Inr{{==}})}, Inr{({==}, Inr{{==}})})

# For 1.29 it isn't enough. Two of the highest ramps climb 1.4, and then the doorway has to be
# 2237.5 mm high. 2250 mm is enough and 2225 mm isn't.
def no_room(pass: Room(129n, on_first(88n, 120n))) -> Empty:
  match pass:
    case Inl{none}:
      O.false_not_true(none)
    case Inr{(_, Inl{bare})}:
      O.false_not_true(bare)
    case Inr{(_, Inr{tall})}:
      O.false_not_true(tall)

def no_room_for_the_highest(pass: Room(140n, on_first(89n, 120n))) -> Empty:
  match pass:
    case Inl{none}:
      O.false_not_true(none)
    case Inr{(_, Inl{bare})}:
      O.false_not_true(bare)
    case Inr{(_, Inr{tall})}:
      O.false_not_true(tall)

# A body 1200 mm wide passes a doorway just as wide, and one of 1300 mm doesn't.
def wide_enough() -> Pass(0n, D.Size{20n, 12n, 72n, 12n, 2n}, 0n, on_first(88n, 120n)):
  Inr{({==}, Inr{{==}})}

def not_wide_enough(pass: Pass(0n, D.Size{20n, 13n, 72n, 12n, 2n}, 0n, on_first(88n, 120n))) -> Empty:
  match pass:
    case Inl{none}:
      O.false_not_true(none)
    case Inr{(wide, _)}:
      O.false_not_true(wide)

# The third law takes a body up to 900 mm wide here: that and half a wall are half a tile.
def usual_is_slim() -> Pair(S.Slim(Usual()), S.Slim(D.Size{20n, 9n, 72n, 12n, 2n})):
  ({==}, {==})

# ---------------- Ramps beside the way ----------------

# The turn from above, with ramps of 0.64 and then of 0.64 more around the corner. So they climb
# to 1.28 above the two tiles, there and back, and not only to 1.27.
def usual_turn() -> P.Plan:
  P.Plan{[tile(0n, 0n, 0n), tile(1n, 0n, 0n), tile(1n, 1n, 64n), tile(0n, 1n, 128n)], Nil{}, [south(1n, 0n), east(0n, 1n)], 70n, 80n}

def none(-goal: Type, no: {False{} == True{} : Bool}) -> goal:
  Empty.absurd(goal, O.false_not_true(no))

def Up(+s: P.Spot, +ahead: P.Side, +side: P.Side, +climb: Nat) -> Type:
  Pair(L.AtMost(L.highest(usual_turn(), s, side, ahead), climb), L.AtMost(L.highest(usual_turn(), P.next(s, ahead), side, P.opposite(ahead)), climb))

def climbs_there(+side: P.Side, beside: Yes(S.beside(P.East{}, side))) -> Up(P.Spot{0n, 0n}, P.East{}, side, 128n):
  match side:
    case P.East{}:
      none(Up(P.Spot{0n, 0n}, P.East{}, P.East{}, 128n), beside)
    case P.South{}:
      ({==}, {==})
    case P.West{}:
      none(Up(P.Spot{0n, 0n}, P.East{}, P.West{}, 128n), beside)
    case P.North{}:
      ({==}, {==})

def climbs_back(+side: P.Side, beside: Yes(S.beside(P.West{}, side))) -> Up(P.Spot{1n, 0n}, P.West{}, side, 128n):
  match side:
    case P.East{}:
      none(Up(P.Spot{1n, 0n}, P.West{}, P.East{}, 128n), beside)
    case P.South{}:
      ({==}, {==})
    case P.West{}:
      none(Up(P.Spot{1n, 0n}, P.West{}, P.West{}, 128n), beside)
    case P.North{}:
      ({==}, {==})

def climbs() -> Pair(S.Climbs(usual_turn(), P.Spot{0n, 0n}, P.East{}, 128n), S.Climbs(usual_turn(), P.Spot{1n, 0n}, P.West{}, 128n)):
  (side => beside => climbs_there(side, beside), side => beside => climbs_back(side, beside))

def climbs_no_less(climbs: S.Climbs(usual_turn(), P.Spot{0n, 0n}, P.East{}, 127n)) -> Empty:
  O.false_not_true(Pair.snd(L.AtMost(L.highest(usual_turn(), P.Spot{0n, 0n}, P.South{}, P.East{}), 127n), L.AtMost(L.highest(usual_turn(), P.Spot{1n, 0n}, P.South{}, P.West{}), 127n), climbs(P.South{}, {==})))

# Ramps through the door and straight on don't climb beside the way, however high they go.
def straight_run() -> P.Plan:
  map([tile(0n, 0n, 0n), tile(1n, 0n, 8n), tile(2n, 0n, 16n)], [east(0n, 0n), east(1n, 0n)])

def Level(+side: P.Side) -> Type:
  Pair(L.AtMost(L.highest(straight_run(), P.Spot{0n, 0n}, side, P.East{}), 8n), L.AtMost(L.highest(straight_run(), P.Spot{1n, 0n}, side, P.West{}), 8n))

def straight_level(+side: P.Side, beside: Yes(S.beside(P.East{}, side))) -> Level(side):
  match side:
    case P.East{}:
      none(Level(P.East{}), beside)
    case P.South{}:
      ({==}, {==})
    case P.West{}:
      none(Level(P.West{}), beside)
    case P.North{}:
      ({==}, {==})

def straight_climbs_nothing() -> S.Climbs(straight_run(), P.Spot{0n, 0n}, P.East{}, 0n):
  side => beside => straight_level(side, beside)

# ---------------- What the laws are about ----------------

# A door on either side of the edge is on the way, seen from both tiles. One on another side of
# the same tiles isn't.
def OnWay(+door: D.Door) -> Type:
  Pair(Yes(S.on_way(door, P.Spot{0n, 0n}, P.East{})), Yes(S.on_way(door, P.Spot{1n, 0n}, P.West{})))

def NotOnWay(+door: D.Door) -> Type:
  Pair(No(S.on_way(door, P.Spot{0n, 0n}, P.East{})), No(S.on_way(door, P.Spot{1n, 0n}, P.West{})))

def on_the_way() -> Pair(Pair(OnWay(on_first(4n, 6n)), OnWay(on_second(4n, 6n))),
    Pair(NotOnWay(D.Door{P.Spot{0n, 0n}, P.West{}, 4n, 6n}), Pair(NotOnWay(D.Door{P.Spot{1n, 0n}, P.East{}, 4n, 6n}), NotOnWay(D.Door{P.Spot{1n, 0n}, P.South{}, 4n, 6n})))):
  ((({==}, {==}), ({==}, {==})), (({==}, {==}), (({==}, {==}), ({==}, {==}))))

# ---------------- Why the laws ask for what they ask for ----------------

# Tiny sizes from here on: half a tile is 2 steps. Each case leaves out one thing that the first
# two laws ask for. Then the model finds a way open where the player doesn't fit, or the other
# way around. So without it the laws would be false.
def Plain(+plan: P.Plan, +door: D.Door, +size: D.Size) -> Type:
  S.Passes(plan, P.Spot{0n, 0n}, P.East{}, size, 0n, door)

def not_plain_width(pass: Plain(step(0n), on_first(0n, 1n), D.Size{2n, 0n, 1n, 0n, 1n})) -> Empty:
  match pass:
    case Inl{none}:
      O.false_not_true(none)
    case Inr{(_, Inl{bare})}:
      O.false_not_true(bare)
    case Inr{(_, Inr{tall})}:
      O.false_not_true(tall)

# A body without a width goes between the two halves of a frame, even with no doorway in it.
def no_width(_: Unit) -> Pair(Open(step(0n), [on_first(0n, 1n)], D.Size{2n, 0n, 1n, 0n, 1n}),
    Pair(Refused(step(0n), 2n, 0n, 1n, 0n, 1n, P.Spot{0n, 0n}, P.East{}, 0n, 1n), Plain(step(0n), on_first(0n, 1n), D.Size{2n, 0n, 1n, 0n, 1n}) -> Empty)):
  (({==}, {==}), (refused(step(0n), 2n, 0n, 1n, 0n, 1n, P.Spot{0n, 0n}, P.East{}, 0n, 1n, {==}, 2n, 0n, ({==}, {==}),
    stands(step(0n), P.Spot{0n, 0n}, P.East{}, 2n, 0n, 2n, 0n, {==}, {==}), {==}, 2n, 0n, ({==}, {==}),
    stands(step(0n), P.Spot{0n, 0n}, P.East{}, 2n, 0n, 2n, 0n, {==}, {==}), {==}), not_plain_width))

def not_plain_thickness(pass: Plain(step(1n), on_first(0n, 1n), D.Size{2n, 1n, 1n, 0n, 0n})) -> Empty:
  match pass:
    case Inl{none}:
      O.false_not_true(none)
    case Inr{(wide, _)}:
      O.false_not_true(wide)

# A frame without a thickness, at a step of its own height, and a body too wide for the doorway.
# The front of the body only touches the posts where the body goes up, and is over them after that.
def no_thickness(_: Unit) -> Pair(Open(step(1n), [on_first(0n, 1n)], D.Size{2n, 1n, 1n, 0n, 0n}),
    Pair(Refused(step(1n), 2n, 1n, 1n, 0n, 0n, P.Spot{0n, 0n}, P.East{}, 0n, 1n), Plain(step(1n), on_first(0n, 1n), D.Size{2n, 1n, 1n, 0n, 0n}) -> Empty)):
  (({==}, {==}), (refused(step(1n), 2n, 1n, 1n, 0n, 0n, P.Spot{0n, 0n}, P.East{}, 0n, 1n, {==}, 1n, 0n, ({==}, {==}),
    starts(step(1n), P.Spot{0n, 0n}, P.East{}, 2n, 1n, 1n, 0n, 4n, {==}, {==}, {==}), {==}, 1n, 0n, ({==}, {==}),
    starts(step(1n), P.Spot{0n, 0n}, P.East{}, 2n, 1n, 1n, 0n, 4n, {==}, {==}, {==}), {==}), not_plain_thickness))

# A body that doesn't fit between two walls. With no door on the way there's nothing to fit
# through, but the body runs into a door on the far side of the next tile.
def no_space() -> Pair(No(M.open(step(0n), [D.Door{P.Spot{1n, 0n}, P.East{}, 0n, 1n}], P.Spot{0n, 0n}, P.East{}, D.Size{2n, 1n, 1n, 1n, 2n})),
    Pair(Yes(L.joined(step(0n), P.Spot{0n, 0n}, P.East{})), No(S.on_way(D.Door{P.Spot{1n, 0n}, P.East{}, 0n, 1n}, P.Spot{0n, 0n}, P.East{})))):
  ({==}, ({==}, {==}))

def not_plain_height(pass: Plain(step(0n), on_first(0n, 1n), D.Size{2n, 1n, 0n, 0n, 1n})) -> Empty:
  match pass:
    case Inl{none}:
      O.false_not_true(none)
    case Inr{(wide, _)}:
      O.false_not_true(wide)

# Only the second law asks for a player with a height. One without goes along the floor right
# beneath the posts, though the body is wider than the doorway.
def no_height() -> Pair(Open(step(0n), [on_first(0n, 1n)], D.Size{2n, 1n, 0n, 0n, 1n}),
    Pair(Fit(step(0n), 2n, 1n, 0n, 0n, 1n, P.Spot{0n, 0n}, P.East{}, 0n, 1n), Plain(step(0n), on_first(0n, 1n), D.Size{2n, 1n, 0n, 0n, 1n}) -> Empty)):
  (({==}, {==}), (goes_under(step(0n), 2n, 1n, 0n, 0n, 1n, P.Spot{0n, 0n}, P.East{}, 0n, 1n, Unit{}, Unit{}), not_plain_height))

# The third law asks for a slim body. The way goes from one level tile to the next, and there a
# ramp goes on up, straight ahead. No ramp is beside the way and the doorway is as high as the
# player. A body one step too wide for `Slim` gets onto that ramp while its back is still in the
# frame, and the head goes into the bar. With exactly as much space as `Slim` asks for it doesn't.
def ahead() -> P.Plan:
  P.Plan{[tile(0n, 0n, 0n), tile(1n, 0n, 0n), tile(2n, 0n, 4n)], Nil{}, [east(1n, 0n)], 4n, 4n}

def Pass0(+plan: P.Plan, +size: D.Size) -> Type:
  S.Passes(plan, P.Spot{0n, 0n}, P.East{}, size, S.share(size, 0n), on_first(1n, 2n))

def not_slim() -> Pair(Shut(ahead(), [on_first(1n, 2n)], D.Size{2n, 1n, 1n, 1n, 1n}),
    Pair(Pass0(ahead(), D.Size{2n, 1n, 1n, 1n, 1n}), S.Slim(D.Size{2n, 1n, 1n, 1n, 1n}) -> Empty)):
  (({==}, {==}), (Inr{({==}, Inr{{==}})}, slim => O.false_not_true(slim)))

def just_slim() -> Pair(Open(ahead(), [on_first(1n, 2n)], D.Size{3n, 1n, 1n, 1n, 1n}),
    Pair(Pass0(ahead(), D.Size{3n, 1n, 1n, 1n, 1n}), S.Slim(D.Size{3n, 1n, 1n, 1n, 1n}))):
  (({==}, {==}), (Inr{({==}, Inr{{==}})}, {==}))
