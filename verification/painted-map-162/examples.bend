import Base
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as Q
import ./keep.bend as K

# Fixed cases with hand-worked answers, for reading the three laws. One step is 250 mm, so a
# default tile is 8 (`half` is 4) and the default 500 mm body reaches 1 each way. A map height
# counts 50 mm, so two joined tiles are at most 35 apart (0.7), a ramp rises at most 40 (a tile's
# width) and the player is 36 tall (1800 mm). An answer is times 8, so it counts 6.25 mm.

def on(x: Nat, z: Nat, h: Nat) -> P.Tile:
  P.Tile{P.Spot{x, z}, h, True{}}

def off(x: Nat, z: Nat, h: Nat) -> P.Tile:
  P.Tile{P.Spot{x, z}, h, False{}}

# The line east or south of a spot.
def east(x: Nat, z: Nat) -> P.Line:
  P.Line{P.Spot{x, z}, True{}}

def south(x: Nat, z: Nat) -> P.Line:
  P.Line{P.Spot{x, z}, False{}}

def ramp(at: P.Line) -> P.Finish:
  P.Finish{at, True{}}

def step(at: P.Line) -> P.Finish:
  P.Finish{at, False{}}

def map(tiles: List<&2, P.Tile>, walls: List<&2, P.Line>, finishes: List<&2, P.Finish>) -> P.Plan:
  P.Plan{tiles, walls, finishes, 35n, 40n}

def Yes(b: Bool) -> Type:
  {b == True{} : Bool}

def No(b: Bool) -> Type:
  {b == False{} : Bool}

# ---------------- Where ramps go ----------------

# A ramp is on this side, or none is: in the words of the meaning and on the model's list.
def Rises(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Type:
  Yes(L.ramp(plan, s, side) && M.rises(M.ramps(plan), s, side))

def Stays(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Type:
  No(L.ramp(plan, s, side) || M.rises(M.ramps(plan), s, side))

def UpEast(+plan: P.Plan) -> Type:
  Rises(plan, P.Spot{0n, 0n}, P.East{})

def NotEast(+plan: P.Plan) -> Type:
  Stays(plan, P.Spot{0n, 0n}, P.East{})

def UpSouth(+plan: P.Plan) -> Type:
  Rises(plan, P.Spot{0n, 0n}, P.South{})

def two(low: P.Tile, high: Nat, walls: List<&2, P.Line>, finishes: List<&2, P.Finish>) -> P.Plan:
  map([low, off(1n, 0n, high)], walls, finishes)

# A painted Ramp needs no Smooth uphill, and a painted Step wins over it. Unpainted, Smooth
# uphill decides. If a list has two finishes for one line, the first one counts.
def painted_decides() ->
    Pair(Pair(UpEast(two(off(0n, 0n, 0n), 15n, Nil{}, [ramp(east(0n, 0n))])), NotEast(two(on(0n, 0n, 0n), 15n, Nil{}, [step(east(0n, 0n))]))),
      Pair(Pair(NotEast(two(off(0n, 0n, 0n), 15n, Nil{}, Nil{})), UpEast(two(on(0n, 0n, 0n), 15n, Nil{}, Nil{}))),
        NotEast(two(off(0n, 0n, 0n), 15n, Nil{}, [step(east(0n, 0n)), ramp(east(0n, 0n))])))):
  (({==}, {==}), (({==}, {==}), {==}))

# A painted Ramp makes no ramp between level tiles, through a wall, for more than 0.7, or for a
# rise of more than a tile's width. That last one takes a bigger `reach` than the game's sizes.
def painted_in_vain() ->
    Pair(Pair(NotEast(two(off(0n, 0n, 15n), 15n, Nil{}, [ramp(east(0n, 0n))])), NotEast(two(off(0n, 0n, 0n), 15n, [east(0n, 0n)], [ramp(east(0n, 0n))]))),
      Pair(Pair(UpEast(two(off(0n, 0n, 0n), 35n, Nil{}, [ramp(east(0n, 0n))])), NotEast(two(off(0n, 0n, 0n), 36n, Nil{}, [ramp(east(0n, 0n))]))),
        Pair(UpEast(P.Plan{[off(0n, 0n, 0n), off(1n, 0n, 40n)], Nil{}, [ramp(east(0n, 0n))], 50n, 40n}),
          NotEast(P.Plan{[off(0n, 0n, 0n), off(1n, 0n, 41n)], Nil{}, [ramp(east(0n, 0n))], 50n, 40n})))):
  (({==}, {==}), (({==}, {==}), ({==}, {==})))

# With Smooth uphill, one way up is a ramp. Two ways up aren't, unless a wall shuts one of them.
# A level neighbor is no way up, so it changes nothing.
def fork(walls: List<&2, P.Line>, finishes: List<&2, P.Finish>) -> P.Plan:
  map([on(0n, 0n, 0n), off(1n, 0n, 15n), off(0n, 1n, 5n)], walls, finishes)

def one_way_up() ->
    Pair(NotEast(fork(Nil{}, Nil{})),
      Pair(UpEast(fork([south(0n, 0n)], Nil{})), UpEast(map([on(0n, 0n, 0n), off(1n, 0n, 15n), off(0n, 1n, 0n)], Nil{}, Nil{})))):
  ({==}, ({==}, {==}))

# A pair with a painted finish still counts as a way up. So a Step painted on one of the two
# doesn't give the other one its ramp. Painting both as Ramp does, and then they both go up.
def painted_still_counts() ->
    Pair(NotEast(fork(Nil{}, [step(south(0n, 0n))])),
      Pair(UpEast(fork(Nil{}, [ramp(east(0n, 0n)), ramp(south(0n, 0n))])), UpSouth(fork(Nil{}, [ramp(east(0n, 0n)), ramp(south(0n, 0n))])))):
  ({==}, ({==}, {==}))

# Two ramps from Smooth uphill would meet at a corner on tile (1, 0), so neither is there. When
# the tile at the far end of the other one, (1, 1), gets a second way up, that one goes and this
# one is back.
def corner(more: List<&2, P.Tile>, finishes: List<&2, P.Finish>) -> P.Plan:
  map(on(0n, 0n, 0n) <> off(1n, 0n, 15n) <> on(1n, 1n, 5n) <> more, Nil{}, finishes)

def corners() ->
    Pair(NotEast(corner(Nil{}, Nil{})), UpEast(corner([off(2n, 1n, 10n)], Nil{}))):
  ({==}, {==})

# Painting over one of the two doesn't bring the other one back. Painting that one does, and
# then the ramps turn the corner.
def painted_corners() ->
    Pair(NotEast(corner(Nil{}, [step(south(1n, 0n))])),
      Pair(Stays(corner(Nil{}, [ramp(east(0n, 0n))]), P.Spot{1n, 1n}, P.North{}),
        Pair(UpEast(corner(Nil{}, [ramp(east(0n, 0n)), ramp(south(1n, 0n))])), Rises(corner(Nil{}, [ramp(east(0n, 0n)), ramp(south(1n, 0n))]), P.Spot{1n, 1n}, P.North{})))):
  ({==}, ({==}, ({==}, {==})))

# The same where the two would meet on the lower tile of one of them: up to it and on from it.
def corner_below() -> Pair(NotEast(map([on(0n, 0n, 5n), off(1n, 0n, 15n), on(0n, 1n, 0n)], Nil{}, Nil{})), Stays(map([on(0n, 0n, 5n), off(1n, 0n, 15n), on(0n, 1n, 0n)], Nil{}, Nil{}), P.Spot{0n, 1n}, P.North{})):
  ({==}, {==})

# Smooth uphill makes no ramp that rises more than a tile's width either.
def too_steep() ->
    Pair(UpEast(P.Plan{[on(0n, 0n, 0n), off(1n, 0n, 40n)], Nil{}, Nil{}, 50n, 40n}), NotEast(P.Plan{[on(0n, 0n, 0n), off(1n, 0n, 41n)], Nil{}, Nil{}, 50n, 40n})):
  ({==}, {==})

def west(walls: List<&2, P.Line>) -> P.Plan:
  map([off(0n, 0n, 5n), on(1n, 0n, 0n), off(1n, 1n, 15n)], walls, Nil{})

def north(walls: List<&2, P.Line>) -> P.Plan:
  map([off(0n, 0n, 5n), on(0n, 1n, 0n), off(1n, 1n, 15n)], walls, Nil{})

# With a wall to the west, and with one to the north: the other way up is a ramp.
def walls_behind() ->
    Pair(Pair(Stays(west(Nil{}), P.Spot{1n, 0n}, P.South{}), Rises(west([east(0n, 0n)]), P.Spot{1n, 0n}, P.South{})),
      Pair(Stays(north(Nil{}), P.Spot{0n, 1n}, P.East{}), Rises(north([south(0n, 0n)]), P.Spot{0n, 1n}, P.East{}))):
  (({==}, {==}), ({==}, {==}))

# ---------------- The floor ----------------

def tall(plan: P.Plan, x: Nat, z: Nat, p: Nat, q: Nat) -> Nat:
  L.floor(plan, P.Spot{x, z}, 4n, p, q)

def Is(a: Nat, b: Nat) -> Type:
  {a == b : Nat}

# The run in docs/ARCHITECTURE.md: tiles 0, 150 and 300 mm high, Smooth uphill on.
def run() -> P.Plan:
  map([on(0n, 0n, 0n), on(1n, 0n, 3n), on(2n, 0n, 6n)], Nil{}, Nil{})

# Halfway up the first ramp, at the edge between its two tiles, seen from both. The same all
# along that edge, and at the center lines.
def straight() ->
    Pair(Pair(Is(tall(run(), 0n, 0n, 8n, 4n), 12n), Is(tall(run(), 1n, 0n, 0n, 4n), 12n)),
      Pair(Pair(Is(tall(run(), 0n, 0n, 8n, 0n), 12n), Is(tall(run(), 1n, 0n, 0n, 8n), 12n)), Pair(Is(tall(run(), 0n, 0n, 4n, 8n), 0n), Is(tall(run(), 1n, 0n, 4n, 1n), 24n)))):
  (({==}, {==}), (({==}, {==}), ({==}, {==})))

# Two ramps turn at tile (0, 0): one up to 8 in the east, one up to 16 in the south. Tile (1, 1)
# has no ramp, so it stays level at 20.
def turn() -> P.Plan:
  map([off(0n, 0n, 0n), off(1n, 0n, 8n), off(0n, 1n, 16n), off(1n, 1n, 20n)], Nil{}, [ramp(east(0n, 0n)), ramp(south(0n, 0n))])

# At the corner where the four tiles meet, the ramps join the heights 0, 8 and 16. The floor is
# halfway between the lowest and the highest: 8, or 64 in answers, on all three tiles.
def turned_corner() ->
    Pair(Pair(Is(tall(turn(), 0n, 0n, 8n, 8n), 64n), Is(tall(turn(), 1n, 0n, 0n, 8n), 64n)), Pair(Is(tall(turn(), 0n, 1n, 8n, 0n), 64n), Is(tall(turn(), 1n, 1n, 0n, 0n), 160n))):
  (({==}, {==}), ({==}, {==}))

# The other corners of the turning tile, its far side, and a place inside it: 3 steps east and 2
# south of the center.
def turned_floor() ->
    Pair(Pair(Is(tall(turn(), 0n, 0n, 8n, 0n), 32n), Is(tall(turn(), 0n, 0n, 0n, 8n), 64n)), Pair(Is(tall(turn(), 0n, 0n, 0n, 0n), 0n), Is(tall(turn(), 0n, 0n, 7n, 6n), 40n))):
  (({==}, {==}), ({==}, {==}))

# Four ramps cross at tile (1, 1), at 10: down to 0 in the west and 5 in the north, up to 20 in
# the east and 15 in the south. The corners are at 5, 12.5, 7.5 and 15.
def cross() -> P.Plan:
  map([off(1n, 1n, 10n), off(0n, 1n, 0n), off(2n, 1n, 20n), off(1n, 0n, 5n), off(1n, 2n, 15n)], Nil{},
    [ramp(east(0n, 1n)), ramp(east(1n, 1n)), ramp(south(1n, 0n)), ramp(south(1n, 1n))])

def crossed_corners() ->
    Pair(Pair(Is(tall(cross(), 1n, 1n, 0n, 0n), 40n), Is(tall(cross(), 1n, 1n, 8n, 0n), 100n)), Pair(Is(tall(cross(), 1n, 1n, 0n, 8n), 60n), Is(tall(cross(), 1n, 1n, 8n, 8n), 120n))):
  (({==}, {==}), ({==}, {==}))

# Tiles 0, 8, 16 and 24 high around one corner, with a ramp from each to the next one and none
# back from the last to the first. Seen from each of them the corner is at 12, or 96.
def spiral() -> P.Plan:
  map([off(0n, 0n, 0n), off(1n, 0n, 8n), off(1n, 1n, 16n), off(0n, 1n, 24n)], Nil{},
    [ramp(east(0n, 0n)), ramp(south(1n, 0n)), ramp(east(0n, 1n))])

def spiral_corner() ->
    Pair(Pair(Is(tall(spiral(), 0n, 0n, 8n, 8n), 96n), Is(tall(spiral(), 1n, 0n, 0n, 8n), 96n)), Pair(Is(tall(spiral(), 1n, 1n, 0n, 0n), 96n), Is(tall(spiral(), 0n, 1n, 8n, 0n), 96n))):
  (({==}, {==}), ({==}, {==}))

# ---------------- Heights ----------------

def stands(plan: P.Plan, x: Nat, z: Nat, place: P.Place) -> Maybe<&2, Nat>:
  M.player(plan, P.Spot{x, z}, place, 4n, 1n)

def At(m: Maybe<&2, Nat>, y: Nat) -> Type:
  {m == Some{y} : Maybe<&2, Nat>}

# Standing at the three centers of the run: 18.75, 168.75 and 300 mm, not 0, 150 and 300.
def run_centers() ->
    Pair(At(stands(run(), 0n, 0n, P.Standing{}), 3n), Pair(At(stands(run(), 1n, 0n, P.Standing{}), 27n), At(stands(run(), 2n, 0n, P.Standing{}), 48n))):
  ({==}, ({==}, {==}))

# Walking up, one step is 3 more on the ramp: the front edge leads by 1. The second row is the
# same places walked from the other end.
def run_ways() ->
    Pair(
      Pair(At(stands(run(), 0n, 0n, P.Walking{P.East{}, 0n}), 3n), Pair(At(stands(run(), 0n, 0n, P.Walking{P.East{}, 5n}), 18n), At(stands(run(), 0n, 0n, P.Walking{P.East{}, 8n}), 27n))),
      Pair(At(stands(run(), 1n, 0n, P.Walking{P.West{}, 8n}), 3n), Pair(At(stands(run(), 1n, 0n, P.Walking{P.West{}, 3n}), 18n), At(stands(run(), 1n, 0n, P.Walking{P.West{}, 0n}), 27n)))):
  (({==}, ({==}, {==})), ({==}, ({==}, {==})))

# Walking down, the back edge is the higher one.
def down() -> P.Plan:
  map([on(0n, 0n, 6n), on(1n, 0n, 3n), on(2n, 0n, 0n)], Nil{}, Nil{})

def down_ways() ->
    Pair(At(stands(down(), 0n, 0n, P.Walking{P.East{}, 0n}), 48n), Pair(At(stands(down(), 0n, 0n, P.Walking{P.East{}, 5n}), 36n), At(stands(down(), 0n, 0n, P.Walking{P.East{}, 8n}), 27n))):
  ({==}, ({==}, {==}))

# At the turn the player stands on the corner of the ramps, one step out both ways. On the
# crossing, on the ramp to the east. On the lowest of the four tiles around a corner, on that
# corner, which is higher than the ramp beside it.
def turn_centers() ->
    Pair(Pair(At(stands(turn(), 0n, 0n, P.Standing{}), 16n), At(stands(turn(), 1n, 0n, P.Standing{}), 64n)), Pair(At(stands(cross(), 1n, 1n, P.Standing{}), 90n), At(stands(spiral(), 0n, 0n, P.Standing{}), 24n))):
  (({==}, {==}), ({==}, {==}))

# The same corner on the way east from there: at the start, and where the front edge comes to the
# next tile.
def corner_ways() ->
    Pair(At(stands(spiral(), 0n, 0n, P.Walking{P.East{}, 0n}), 24n), At(stands(spiral(), 0n, 0n, P.Walking{P.East{}, 3n}), 48n)):
  ({==}, {==})

# There is no answer past the next center, on the way to nothing, and on an empty spot.
def nowhere() ->
    Pair({stands(run(), 0n, 0n, P.Walking{P.East{}, 9n}) == None{} : Maybe<&2, Nat>},
      Pair({stands(run(), 2n, 0n, P.Walking{P.East{}, 0n}) == None{} : Maybe<&2, Nat>}, {stands(run(), 3n, 0n, P.Standing{}) == None{} : Maybe<&2, Nat>})):
  ({==}, ({==}, {==}))

# A plain step of 750 mm. The body is up as soon as its front edge is there, 3 steps on.
def ledge() -> P.Plan:
  map([off(0n, 0n, 0n), off(1n, 0n, 15n)], Nil{}, Nil{})

def ledge_heights() ->
    Pair(At(stands(ledge(), 0n, 0n, P.Walking{P.East{}, 2n}), 0n), At(stands(ledge(), 0n, 0n, P.Walking{P.East{}, 3n}), 120n)):
  ({==}, {==})

# Why, in the words of the meaning. A place on the second tile's near edge is under the body
# after 3 steps and not after 2, and one on the first tile's far edge still is after 5.
def Reaches(gone: Nat, x: Nat, p: Nat) -> Type:
  L.Under(ledge(), 4n, 1n, L.center(P.Spot{0n, 0n}, 4n, P.Walking{P.East{}, gone}), P.Spot{x, 0n}, p, 4n)

def edges_count() -> Pair(Reaches(3n, 1n, 0n), Reaches(5n, 0n, 8n)):
  (({==}, (({==}, {==}), (({==}, {==}), ({==}, {==})))), ({==}, (({==}, {==}), (({==}, {==}), ({==}, {==})))))

def not_yet(under: Reaches(2n, 1n, 0n)) -> Empty:
  (_, (_, ((early, _), _))) = under
  O.false_not_true(early)

def no_longer(under: Reaches(6n, 0n, 8n)) -> Empty:
  (_, (_, ((_, late), _))) = under
  O.false_not_true(late)

# The meaning refuses wrong answers by itself. The height that the middle tile of the run is
# painted at is one: the ramp ahead is higher under the front edge.
def painted_height_is_refused(right: L.Stands(run(), P.Spot{1n, 0n}, P.Standing{}, 4n, 1n, Some{24n})) -> Empty:
  (_, (_, above)) = right
  O.false_not_true(above(P.Spot{1n, 0n}, 5n, 4n, ({==}, (({==}, {==}), (({==}, {==}), ({==}, {==}))))))

# So is none, and so is the lower side of a step where the body already touches the upper one.
def no_answer_is_refused(right: L.Stands(run(), P.Spot{1n, 0n}, P.Standing{}, 4n, 1n, None{})) -> Empty:
  O.clash(True{}, right, {==})

def low_side_is_refused(right: L.Stands(ledge(), P.Spot{0n, 0n}, P.Walking{P.East{}, 3n}, 4n, 1n, Some{0n})) -> Empty:
  (_, (_, above)) = right
  O.false_not_true(above(P.Spot{1n, 0n}, 0n, 4n, ({==}, (({==}, {==}), (({==}, {==}), ({==}, {==}))))))

# ---------------- Lifts ----------------

def lifts(plan: P.Plan, x: Nat, side: P.Side, gone: Nat) -> Maybe<&2, P.Lift>:
  M.lift(plan, P.Spot{x, 0n}, side, gone, 4n, 1n)

def Up(m: Maybe<&2, P.Lift>, low: Nat, high: Nat) -> Type:
  {m == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}

def Flat(m: Maybe<&2, P.Lift>) -> Type:
  {m == None{} : Maybe<&2, P.Lift>}

# The step of 750 mm: up 3 steps from the lower center, down 5 steps from the upper one, and
# nowhere else.
def ledge_lifts() ->
    Pair(Pair(Up(lifts(ledge(), 0n, P.East{}, 3n), 0n, 120n), Up(lifts(ledge(), 1n, P.West{}, 5n), 0n, 120n)),
      Pair(Pair(Flat(lifts(ledge(), 0n, P.East{}, 2n)), Flat(lifts(ledge(), 0n, P.East{}, 4n))), Pair(Flat(lifts(ledge(), 0n, P.East{}, 5n)), Flat(lifts(ledge(), 1n, P.West{}, 3n))))):
  (({==}, {==}), (({==}, {==}), ({==}, {==})))

# The other way around, down from the first tile: the body stays up until its back edge leaves.
def ledge_down() -> Pair(Up(lifts(map([off(0n, 0n, 15n), off(1n, 0n, 0n)], Nil{}, Nil{}), 0n, P.East{}, 5n), 0n, 120n), Flat(lifts(map([off(0n, 0n, 15n), off(1n, 0n, 0n)], Nil{}, Nil{}), 0n, P.East{}, 3n))):
  ({==}, {==})

# A ramp has no lift where its two tiles meet.
def ramp_lifts() -> Pair(Flat(lifts(run(), 0n, P.East{}, 3n)), Flat(lifts(run(), 0n, P.East{}, 5n))):
  ({==}, {==})

# From a tile at 0 onto one at 250 mm, where a ramp goes up to 500 mm across the way. The body
# is on the ramp too, so the lift is 281.25 mm and not 250.
def beside() -> P.Plan:
  map([off(0n, 0n, 0n), off(1n, 0n, 5n), off(1n, 1n, 10n)], Nil{}, [ramp(south(1n, 0n))])

def beside_lift() -> Pair(Up(lifts(beside(), 0n, P.East{}, 3n), 0n, 45n), Up(lifts(beside(), 1n, P.West{}, 5n), 0n, 45n)):
  ({==}, {==})

# In the words of the meaning, 250 mm is refused: the body also touches the ramp.
def painted_lift_is_refused(there: L.LiftAt(beside(), P.Spot{0n, 0n}, P.East{}, 3n, 4n, 1n, P.Lift{0n, 40n})) -> Empty:
  (_, (_, (_, (_, (_, (_, above)))))) = there
  O.false_not_true(above(P.Spot{1n, 0n}, 0n, 5n, ({==}, (({==}, {==}), (({==}, {==}), ({==}, {==}))))))

# The highest lift there can be at these sizes. The way goes from a tile at 0 to one at 0.7. From
# there ramps go on up to 1.4 and 2.1, around the corner. The lift is 2187.5 mm: 0.7 and a quarter
# of 0.7 more, because the body is a quarter of a tile wide. Without the last ramp it's 1968.75 mm.
def around(finishes: List<&2, P.Finish>) -> P.Plan:
  map([off(0n, 0n, 0n), off(1n, 0n, 35n), off(1n, 1n, 70n), off(0n, 1n, 105n)], Nil{}, finishes)

def highest() -> P.Plan:
  around([ramp(south(1n, 0n)), ramp(east(0n, 1n))])

def highest_lift() ->
    Pair(Pair(Up(lifts(highest(), 0n, P.East{}, 3n), 0n, 350n), Up(lifts(highest(), 1n, P.West{}, 5n), 0n, 350n)), Up(lifts(around([ramp(south(1n, 0n))]), 0n, P.East{}, 3n), 0n, 315n)):
  (({==}, {==}), {==})

# A step down can lift the body too. From a tile at 250 mm onto one at 0, where ramps go on up to
# 0.7 and 1.4 around the corner: the corner is at 0.7, so the body goes from 250 to 437.5 mm.
def down_and_up() -> P.Plan:
  map([off(0n, 0n, 5n), off(1n, 0n, 0n), off(1n, 1n, 35n), off(0n, 1n, 70n)], Nil{}, [ramp(south(1n, 0n)), ramp(east(0n, 1n))])

def lower_tile_lift() -> Pair(Up(lifts(down_and_up(), 0n, P.East{}, 3n), 40n, 70n), Flat(lifts(down_and_up(), 0n, P.East{}, 5n))):
  ({==}, {==})

# ---------------- Open ways ----------------

def open(plan: P.Plan, x: Nat, side: P.Side) -> Bool:
  M.open(plan, P.Spot{x, 0n}, side, 4n, 1n, 36n)

# Open: that highest lift both ways, the ramp, and the turn. Not open: through a wall, for more
# than 0.7, and where there is no tile.
def open_ways() ->
    Pair(Pair(Yes(open(highest(), 0n, P.East{})), Yes(open(highest(), 1n, P.West{}))),
      Pair(Pair(Yes(open(run(), 0n, P.East{})), Yes(open(turn(), 0n, P.South{}))),
        Pair(No(open(two(off(0n, 0n, 0n), 15n, [east(0n, 0n)], Nil{}), 0n, P.East{})), Pair(No(open(two(off(0n, 0n, 0n), 36n, Nil{}, Nil{}), 0n, P.East{})), No(open(run(), 2n, P.East{})))))):
  (({==}, {==}), (({==}, {==}), ({==}, ({==}, {==}))))

# A ramp never closes a step after it. Tiles are at 0, 0.1 and 0.5, and Smooth uphill on the first
# makes a ramp to the second. The way on to the third is open both ways, with a lift of 0.4.
def after_ramp() -> P.Plan:
  map([on(0n, 0n, 0n), off(1n, 0n, 5n), off(2n, 0n, 25n)], Nil{}, Nil{})

def ramp_closes_nothing() ->
    Pair(UpEast(after_ramp()),
      Pair(Pair(Yes(open(after_ramp(), 1n, P.East{})), Yes(open(after_ramp(), 2n, P.West{}))), Up(lifts(after_ramp(), 1n, P.East{}, 3n), 40n, 200n))):
  ({==}, (({==}, {==}), {==}))

# The model really looks. Four steps into the way over the step of 750 mm, the body is over both
# tiles. From the upper floor at 120 up to its head there is no floor in the box above its square.
# From just under that floor, or from the lower one, there is.
def box(low: Nat) -> Bool:
  M.free([off(0n, 0n, 0n), off(1n, 0n, 15n)], ledge(), M.ramps(ledge()), 4n, 1n, low, 400n, 7n, 3n)

def model_looks() -> Pair(Yes(box(120n)), Pair(No(box(119n)), No(box(0n)))):
  ({==}, ({==}, {==}))

# ---------------- In the words of the laws ----------------

def Right(+plan: P.Plan, +x: Nat, +place: P.Place, answer: Maybe<&2, Nat>) -> Type:
  L.Stands(plan, P.Spot{x, 0n}, place, 4n, 1n, answer)

def Model(+plan: P.Plan, +x: Nat, +place: P.Place, y: Maybe<&2, Nat>) -> Type:
  {stands(plan, x, 0n, place) == y : Maybe<&2, Nat>}

def answer(+plan: P.Plan, +x: Nat, +place: P.Place, +y: Maybe<&2, Nat>, same: Model(plan, x, place, y)) -> Right(plan, x, place, y):
  Pair.fst(Model(plan, x, place, y) -> Right(plan, x, place, y), Right(plan, x, place, y) -> Model(plan, x, place, y),
    L.player_stands_on_the_highest_floor(plan, P.Spot{x, 0n}, place, 4n, 1n, {==}, y))(same)

def model(+plan: P.Plan, +x: Nat, +place: P.Place, +y: Maybe<&2, Nat>, right: Right(plan, x, place, y)) -> Model(plan, x, place, y):
  Pair.snd(Model(plan, x, place, y) -> Right(plan, x, place, y), Right(plan, x, place, y) -> Model(plan, x, place, y),
    L.player_stands_on_the_highest_floor(plan, P.Spot{x, 0n}, place, 4n, 1n, {==}, y))(right)

def middle_of_the_run() -> Right(run(), 1n, P.Standing{}, Some{27n}):
  answer(run(), 1n, P.Standing{}, Some{27n}, {==})

def Same(want: Nat, y: Maybe<&2, Nat>) -> Type:
  match y:
    case None{}:
      Empty
    case Some{h}:
      {Nat.is_eq(want, h) == True{} : Bool}

# A floating body is refused. No floor under it is that high.
def wrong(+plan: P.Plan, +x: Nat, +place: P.Place, -y: Nat, z: Maybe<&2, Nat>, no: Same(y, z) -> Empty, yes: Same(y, Some{y}), same: {Some{y} == z : Maybe<&2, Nat>}) -> Empty:
  no(%same : Same(y, _)
    yes)

def floating_is_refused(right: Right(run(), 1n, P.Standing{}, Some{28n})) -> Empty:
  wrong(run(), 1n, P.Standing{}, 27n, Some{28n}, e => O.false_not_true(e), {==}, model(run(), 1n, P.Standing{}, Some{28n}, right))

def Joined(+plan: P.Plan) -> Type:
  Yes(L.joined(plan, P.Spot{0n, 0n}, P.East{}))

def Opens(+plan: P.Plan) -> Type:
  Yes(M.open(plan, P.Spot{0n, 0n}, P.East{}, 4n, 1n, 36n))

def way(+plan: P.Plan) -> L.Exactly(Opens(plan), Joined(plan)):
  L.joined_ways_are_open(plan, P.Spot{0n, 0n}, P.East{}, 4n, 1n, {==}, 36n)

# The way over the highest lift is open because its two tiles are joined.
def highest_is_open() -> Opens(highest()):
  Pair.snd(Opens(highest()) -> Joined(highest()), Joined(highest()) -> Opens(highest()), way(highest()))({==})

def closed(+plan: P.Plan, apart: No(L.joined(plan, P.Spot{0n, 0n}, P.East{})), open: Opens(plan)) -> Empty:
  O.clash(L.joined(plan, P.Spot{0n, 0n}, P.East{}), apart, Pair.fst(Opens(plan) -> Joined(plan), Joined(plan) -> Opens(plan), way(plan))(open))

# An open way through a wall is refused, and so is one up more than 0.7, even with a Ramp painted.
def wall_is_refused(open: Opens(two(off(0n, 0n, 0n), 15n, [east(0n, 0n)], [ramp(east(0n, 0n))]))) -> Empty:
  closed(two(off(0n, 0n, 0n), 15n, [east(0n, 0n)], [ramp(east(0n, 0n))]), {==}, open)

def too_far_is_refused(open: Opens(two(off(0n, 0n, 0n), 36n, Nil{}, [ramp(east(0n, 0n))]))) -> Empty:
  closed(two(off(0n, 0n, 0n), 36n, Nil{}, [ramp(east(0n, 0n))]), {==}, open)

# Tiles at 0, 0.1 and 0.5 again, with Smooth uphill on every tile and any finishes at all. The step
# from the second to the third is open without all that, so it stays open, both ways (keep.bend).
def finished(finishes: List<&2, P.Finish>) -> P.Plan:
  map([on(0n, 0n, 0n), on(1n, 0n, 5n), on(2n, 0n, 25n)], Nil{}, finishes)

def finishes_close_nothing(+finishes: List<&2, P.Finish>) -> Pair(Yes(open(finished(finishes), 1n, P.East{})), Yes(open(finished(finishes), 2n, P.West{}))):
  K.stays_open(finished(finishes), P.Spot{1n, 0n}, P.East{}, 4n, 1n, 36n, Unit{}, {==})

def There(+plan: P.Plan, +low: Nat, +high: Nat) -> Type:
  L.LiftAt(plan, P.Spot{0n, 0n}, P.East{}, 3n, 4n, 1n, P.Lift{low, high})

def Found(+plan: P.Plan, low: Nat, high: Nat) -> Type:
  Up(lifts(plan, 0n, P.East{}, 3n), low, high)

def After(+plan: P.Plan, +low: Nat, +high: Nat) -> Type:
  Pair(L.Low(plan, 4n, 1n, P.Lift{low, high}),
    No(L.on_ramp(plan, P.Spot{0n, 0n}) || L.on_ramp(plan, P.Spot{1n, 0n})) -> L.Plain(plan, P.Spot{0n, 0n}, P.East{}, 4n, P.Lift{low, high}))

def both(+plan: P.Plan, +low: Nat, +high: Nat) -> Pair(L.Exactly(Found(plan, low, high), There(plan, low, high)), There(plan, low, high) -> After(plan, low, high)):
  L.lifts_are_low(plan, P.Spot{0n, 0n}, P.East{}, 3n, 4n, 1n, {==}, P.Lift{low, high})

def exactly(+plan: P.Plan, +low: Nat, +high: Nat) -> L.Exactly(Found(plan, low, high), There(plan, low, high)):
  Pair.fst(L.Exactly(Found(plan, low, high), There(plan, low, high)), There(plan, low, high) -> After(plan, low, high), both(plan, low, high))

def lifted(+plan: P.Plan, +low: Nat, +high: Nat, found: Found(plan, low, high)) -> There(plan, low, high):
  Pair.fst(Found(plan, low, high) -> There(plan, low, high), There(plan, low, high) -> Found(plan, low, high), exactly(plan, low, high))(found)

def found(+plan: P.Plan, +low: Nat, +high: Nat, there: There(plan, low, high)) -> Found(plan, low, high):
  Pair.snd(Found(plan, low, high) -> There(plan, low, high), There(plan, low, high) -> Found(plan, low, high), exactly(plan, low, high))(there)

# The highest lift is there in the words of the meaning too, and it's as high as the law allows:
# one unit less is too little.
def highest_is_there() -> There(highest(), 0n, 350n):
  lifted(highest(), 0n, 350n, {==})

def as_high_as_allowed() -> Pair(L.Low(highest(), 4n, 1n, P.Lift{0n, 350n}), L.Low(highest(), 4n, 1n, P.Lift{0n, 351n}) -> Empty):
  ({==}, more => O.false_not_true(more))

# With no ramp the lift is the difference of the two tiles.
def plain_is_there() -> Pair(There(ledge(), 0n, 120n), L.Plain(ledge(), P.Spot{0n, 0n}, P.East{}, 4n, P.Lift{0n, 120n})):
  (lifted(ledge(), 0n, 120n, {==}), ({==}, {==}))

def higher(plain: L.Plain(beside(), P.Spot{0n, 0n}, P.East{}, 4n, P.Lift{0n, 45n})) -> Empty:
  (_, high) = plain
  O.false_not_true(%high : {Nat.is_eq(45n, _) == True{} : Bool}
    {==})

# Beside a ramp it isn't.
def beside_is_more() -> Pair(There(beside(), 0n, 45n), L.Plain(beside(), P.Spot{0n, 0n}, P.East{}, 4n, P.Lift{0n, 45n}) -> Empty):
  (lifted(beside(), 0n, 45n, {==}), plain => higher(plain))

# A lift that starts too high is refused.
def From(want: Nat, m: Maybe<&2, P.Lift>) -> Type:
  match m:
    case Some{P.Lift{low, _}}:
      {Nat.is_eq(want, low) == True{} : Bool}
    case None{}:
      Empty

def late_lift_is_refused(there: There(beside(), 1n, 45n)) -> Empty:
  O.false_not_true(%found(beside(), 1n, 45n, there) : From(0n, _)
    {==})

# ---------------- Why the body has to be narrower than a tile ----------------

# As wide as a tile, the body also touches tiles beside the way, and the game doesn't look
# there. Here `half` and `body` are 1. The tile at height 36 isn't joined to anything, and it's
# under the edge of the body all the same.
def wide() -> P.Plan:
  map([off(0n, 0n, 0n), off(1n, 0n, 1n), off(0n, 1n, 36n)], Nil{}, Nil{})

def wide_height() -> {M.player(wide(), P.Spot{0n, 0n}, P.Standing{}, 1n, 1n) == Some{0n} : Maybe<&2, Nat>}:
  {==}

def wide_height_is_wrong(right: L.Stands(wide(), P.Spot{0n, 0n}, P.Standing{}, 1n, 1n, Some{0n})) -> Empty:
  (_, (_, above)) = right
  O.false_not_true(above(P.Spot{0n, 1n}, 1n, 0n, ({==}, (({==}, {==}), (({==}, {==}), ({==}, {==}))))))

def wide_lift() -> {M.lift(wide(), P.Spot{0n, 0n}, P.East{}, 0n, 1n, 1n) == Some{P.Lift{0n, 2n}} : Maybe<&2, P.Lift>}:
  {==}

def wide_lift_is_wrong(there: L.LiftAt(wide(), P.Spot{0n, 0n}, P.East{}, 0n, 1n, 1n, P.Lift{0n, 2n})) -> Empty:
  (_, (_, (_, (_, (_, (_, above)))))) = there
  O.false_not_true(above(P.Spot{0n, 1n}, 1n, 0n, ({==}, (({==}, {==}), (({==}, {==}), ({==}, {==}))))))

# Wider than a tile, the body can't leave tile (0, 0) at all: the tile beside it is in the way.
# So the two tiles are joined and the way isn't open.
def wider_way() -> Pair(Yes(L.joined(wide(), P.Spot{0n, 0n}, P.East{})), No(M.open(wide(), P.Spot{0n, 0n}, P.East{}, 1n, 2n, 40n))):
  ({==}, {==})

# The laws ask for no more than that, and every size in the game has it. Every case above does:
# 1 + 1 is at most 4.
def fits_above() -> L.AtMost(1n+1n, 4n):
  {==}
