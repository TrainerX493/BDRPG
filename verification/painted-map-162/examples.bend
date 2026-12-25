import Base
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as Q

# Fixed cases with hand-worked answers, for reading the two laws. One step is 250 mm, so a
# default tile is 8 (`half` is 4) and the default 500 mm body reaches 1 each way.
# A map height counts 150 mm. An answer is times 8, so it counts 18.75 mm.

def on(x: Nat, z: Nat, h: Nat) -> P.Tile:
  P.Tile{P.Spot{x, z}, h, True{}}

def off(x: Nat, z: Nat, h: Nat) -> P.Tile:
  P.Tile{P.Spot{x, z}, h, False{}}

def map(tiles: List<&2, P.Tile>, walls: List<&2, P.Wall>) -> P.Plan:
  P.Plan{tiles, walls, 9n, 13n}

# ---------------- Heights ----------------

# The run in docs/ARCHITECTURE.md: tiles 0, 150 and 300 mm high, Smooth uphill on.
def run() -> P.Plan:
  map([on(0n, 0n, 0n), on(1n, 0n, 1n), on(2n, 0n, 2n)], Nil{})

def stands(plan: P.Plan, x: Nat, place: P.Place) -> Maybe<&2, Nat>:
  M.player(plan, P.Spot{x, 0n}, place, 4n, 1n)

# Standing at the three centers: 18.75, 168.75 and 300 mm, not 0, 150 and 300.
def run_centers() ->
    Pair({stands(run(), 0n, P.Standing{}) == Some{1n} : Maybe<&2, Nat>},
      Pair({stands(run(), 1n, P.Standing{}) == Some{9n} : Maybe<&2, Nat>},
        {stands(run(), 2n, P.Standing{}) == Some{16n} : Maybe<&2, Nat>})):
  ({==}, ({==}, {==}))

# Walking up, one step is one more on the ramp: the front edge leads by 1. The second row
# is the same places walked from the other end.
def run_ways() ->
    Pair(
      Pair({stands(run(), 0n, P.Walking{P.East{}, 0n}) == Some{1n} : Maybe<&2, Nat>},
        Pair({stands(run(), 0n, P.Walking{P.East{}, 5n}) == Some{6n} : Maybe<&2, Nat>},
          {stands(run(), 0n, P.Walking{P.East{}, 8n}) == Some{9n} : Maybe<&2, Nat>})),
      Pair({stands(run(), 1n, P.Walking{P.West{}, 8n}) == Some{1n} : Maybe<&2, Nat>},
        Pair({stands(run(), 1n, P.Walking{P.West{}, 3n}) == Some{6n} : Maybe<&2, Nat>},
          {stands(run(), 1n, P.Walking{P.West{}, 0n}) == Some{9n} : Maybe<&2, Nat>}))):
  (({==}, ({==}, {==})), ({==}, ({==}, {==})))

# The same run turned around, walked down. Now the back edge is the one that is held up, so
# the body starts to come down one step after its center leaves the top.
def down() -> P.Plan:
  map([on(0n, 0n, 2n), on(1n, 0n, 1n), on(2n, 0n, 0n)], Nil{})

def down_ways() ->
    Pair({stands(down(), 0n, P.Walking{P.East{}, 1n}) == Some{16n} : Maybe<&2, Nat>},
      Pair({stands(down(), 0n, P.Walking{P.East{}, 5n}) == Some{12n} : Maybe<&2, Nat>},
        {stands(down(), 0n, P.Walking{P.East{}, 8n}) == Some{9n} : Maybe<&2, Nat>})):
  ({==}, ({==}, {==}))

# There is no answer past the next center, on the way to nothing, and on an empty spot.
def nowhere() ->
    Pair({stands(run(), 0n, P.Walking{P.East{}, 9n}) == None{} : Maybe<&2, Nat>},
      Pair({stands(run(), 2n, P.Walking{P.East{}, 0n}) == None{} : Maybe<&2, Nat>},
        {stands(run(), 3n, P.Standing{}) == None{} : Maybe<&2, Nat>})):
  ({==}, ({==}, {==}))

# A plain step of 750 mm. The body is up as soon as its front edge is there, 3 steps on.
def step() -> P.Plan:
  map([off(0n, 0n, 0n), off(1n, 0n, 5n)], Nil{})

def step_heights() ->
    Pair({stands(step(), 0n, P.Walking{P.East{}, 2n}) == Some{0n} : Maybe<&2, Nat>},
      {stands(step(), 0n, P.Walking{P.East{}, 3n}) == Some{40n} : Maybe<&2, Nat>}):
  ({==}, {==})

# Why, in the words of the meaning. A place on the second tile's near edge is under the body
# after 3 steps and not after 2, and one on the first tile's far edge still is after 5.
def Reaches(gone: Nat, x: Nat, p: Nat) -> Type:
  L.Under(step(), 4n, 1n, L.center(P.Spot{0n, 0n}, 4n, P.Walking{P.East{}, gone}), P.Spot{x, 0n}, p, 4n)

def edges_count() -> Pair(Reaches(3n, 1n, 0n), Reaches(5n, 0n, 8n)):
  (({==}, (({==}, {==}), (({==}, {==}), ({==}, {==})))), ({==}, (({==}, {==}), (({==}, {==}), ({==}, {==})))))

def not_yet(under: Reaches(2n, 1n, 0n)) -> Empty:
  (_, (_, ((early, _), _))) = under
  O.false_not_true(early)

def no_longer(under: Reaches(6n, 0n, 8n)) -> Empty:
  (_, (_, ((_, late), _))) = under
  O.false_not_true(late)

# A ramp from the second tile to the south, across the way from the first one. It rises by
# `rise` over the 8 steps between two centers. The body reaches 1 step up the ramp, so it
# stands `rise` higher in these units.
def beside(rise: Nat) -> P.Plan:
  map([off(0n, 0n, 0n), on(1n, 0n, 0n), off(1n, 1n, rise)], Nil{})

def beside_heights() ->
    Pair({stands(beside(8n), 0n, P.Walking{P.East{}, 2n}) == Some{0n} : Maybe<&2, Nat>},
      Pair({stands(beside(8n), 0n, P.Walking{P.East{}, 3n}) == Some{8n} : Maybe<&2, Nat>},
        {stands(beside(8n), 1n, P.Standing{}) == Some{8n} : Maybe<&2, Nat>})):
  ({==}, ({==}, {==}))

# ---------------- Ramps ----------------

def ramp_east(plan: P.Plan) -> Bool:
  L.ramp(plan, P.Spot{0n, 0n}, P.East{})

# One way up is a ramp. Two ways up aren't, unless a wall shuts one of them. A rise of more
# than 13 is too steep, and one of more than 9 isn't even joined.
def one_way_up() ->
    Pair({ramp_east(map([on(0n, 0n, 0n), off(1n, 0n, 3n)], Nil{})) == True{} : Bool},
      Pair({ramp_east(map([on(0n, 0n, 0n), off(1n, 0n, 3n), off(0n, 1n, 1n)], Nil{})) == False{} : Bool},
        Pair({ramp_east(map([on(0n, 0n, 0n), off(1n, 0n, 3n), off(0n, 1n, 1n)], [P.Wall{P.Spot{0n, 0n}, False{}}])) == True{} : Bool},
          Pair({ramp_east(P.Plan{[on(0n, 0n, 0n), off(1n, 0n, 14n)], Nil{}, 20n, 13n}) == False{} : Bool},
            {ramp_east(map([on(0n, 0n, 0n), off(1n, 0n, 10n)], Nil{})) == False{} : Bool})))):
  ({==}, ({==}, ({==}, ({==}, {==}))))

# Without Smooth uphill there is no ramp. A level neighbor is no way up, so it changes nothing.
def smooth_and_level() ->
    Pair({ramp_east(map([off(0n, 0n, 0n), off(1n, 0n, 3n)], Nil{})) == False{} : Bool},
      {ramp_east(map([on(0n, 0n, 0n), off(1n, 0n, 3n), off(0n, 1n, 0n)], Nil{})) == True{} : Bool}):
  ({==}, {==})

# The floor itself: halfway up a ramp to the east, at the edge between its two tiles, seen
# from both. Then the same on a ramp to the south, all along that edge.
def halfway() ->
    Pair(Pair({L.floor(run(), P.Spot{0n, 0n}, 4n, 8n, 4n) == 4n : Nat}, {L.floor(run(), P.Spot{1n, 0n}, 4n, 0n, 4n) == 4n : Nat}),
      Pair({L.floor(beside(6n), P.Spot{1n, 0n}, 4n, 0n, 8n) == 24n : Nat}, {L.floor(beside(6n), P.Spot{1n, 1n}, 4n, 8n, 0n) == 24n : Nat})):
  (({==}, {==}), ({==}, {==}))

# The same with a wall to the west, and with one to the north: the other way up is a ramp.
def west(walls: List<&2, P.Wall>) -> Bool:
  L.ramp(map([off(0n, 0n, 1n), on(1n, 0n, 0n), off(1n, 1n, 3n)], walls), P.Spot{1n, 0n}, P.South{})

def north(walls: List<&2, P.Wall>) -> Bool:
  L.ramp(map([off(0n, 0n, 1n), on(0n, 1n, 0n), off(1n, 1n, 3n)], walls), P.Spot{0n, 1n}, P.East{})

def walls_behind() ->
    Pair(Pair({west(Nil{}) == False{} : Bool}, {west([P.Wall{P.Spot{0n, 0n}, True{}}]) == True{} : Bool}),
      Pair({north(Nil{}) == False{} : Bool}, {north([P.Wall{P.Spot{0n, 0n}, False{}}]) == True{} : Bool})):
  (({==}, {==}), ({==}, {==}))

# Two ramps would meet at a corner on tile (1, 0), so neither is there. When the tile at the
# far end of the other one, (1, 1), gets a second way up, that one goes and this one is back.
def corner(more: List<&2, P.Tile>) -> P.Plan:
  map(on(0n, 0n, 0n) <> off(1n, 0n, 3n) <> on(1n, 1n, 1n) <> more, Nil{})

def corners() ->
    Pair({ramp_east(corner(Nil{})) == False{} : Bool},
      {ramp_east(corner([off(2n, 1n, 2n)])) == True{} : Bool}):
  ({==}, {==})

# ---------------- Blocked ways ----------------

def shut(plan: P.Plan, x: Nat, side: P.Side, step: Nat) -> Bool:
  M.blocked(plan, P.Spot{x, 0n}, side, 4n, 1n, step)

# Both tiles are painted at height 0, but the ramp across the second one lifts the body by 9.
# That is over a limit of 1 (8 in these units), both ways. A lift of 8 is not.
def side_steps() ->
    Pair({shut(beside(9n), 0n, P.East{}, 1n) == True{} : Bool},
      Pair({shut(beside(9n), 1n, P.West{}, 1n) == True{} : Bool},
        Pair({shut(beside(8n), 0n, P.East{}, 1n) == False{} : Bool},
          {shut(beside(9n), 0n, P.East{}, 2n) == False{} : Bool}))):
  ({==}, ({==}, ({==}, {==})))

# A plain step is never blocked, even with a limit of 0. Neither is a ramp from end to end.
def plain_steps() ->
    Pair({shut(step(), 0n, P.East{}, 0n) == False{} : Bool}, {shut(run(), 0n, P.East{}, 0n) == False{} : Bool}):
  ({==}, {==})

# ---------------- In the words of the laws ----------------

def Right(+plan: P.Plan, +x: Nat, +place: P.Place, answer: Maybe<&2, Nat>) -> Type:
  L.Stands(plan, P.Spot{x, 0n}, place, 4n, 1n, answer)

def answer(+plan: P.Plan, +x: Nat, +place: P.Place, +y: Maybe<&2, Nat>, same: {stands(plan, x, place) == y : Maybe<&2, Nat>}) -> Right(plan, x, place, y):
  Pair.fst({stands(plan, x, place) == y : Maybe<&2, Nat>} -> Right(plan, x, place, y), Right(plan, x, place, y) -> {stands(plan, x, place) == y : Maybe<&2, Nat>},
    L.player_stands_on_the_highest_floor(plan, P.Spot{x, 0n}, place, 4n, 1n, {==}, y))(same)

def model(+plan: P.Plan, +x: Nat, +place: P.Place, +y: Maybe<&2, Nat>, right: Right(plan, x, place, y)) -> {stands(plan, x, place) == y : Maybe<&2, Nat>}:
  Pair.snd({stands(plan, x, place) == y : Maybe<&2, Nat>} -> Right(plan, x, place, y), Right(plan, x, place, y) -> {stands(plan, x, place) == y : Maybe<&2, Nat>},
    L.player_stands_on_the_highest_floor(plan, P.Spot{x, 0n}, place, 4n, 1n, {==}, y))(right)

def middle_of_the_run() -> Right(run(), 1n, P.Standing{}, Some{9n}):
  answer(run(), 1n, P.Standing{}, Some{9n}, {==})

def Same(want: Nat, y: Maybe<&2, Nat>) -> Type:
  match y:
    case None{}:
      Empty
    case Some{h}:
      {Nat.is_eq(want, h) == True{} : Bool}

# Any other answer is refused: here the height it was painted at, a floating body, and none.
def wrong(+plan: P.Plan, +x: Nat, +place: P.Place, -y: Nat, z: Maybe<&2, Nat>, no: Same(y, z) -> Empty, yes: Same(y, Some{y}),
    same: {Some{y} == z : Maybe<&2, Nat>}) -> Empty:
  no(%same : Same(y, _)
    yes)

def painted_height_is_refused(right: Right(run(), 1n, P.Standing{}, Some{8n})) -> Empty:
  wrong(run(), 1n, P.Standing{}, 9n, Some{8n}, e => O.false_not_true(e), {==}, model(run(), 1n, P.Standing{}, Some{8n}, right))

def floating_is_refused(right: Right(run(), 1n, P.Standing{}, Some{10n})) -> Empty:
  wrong(run(), 1n, P.Standing{}, 9n, Some{10n}, e => O.false_not_true(e), {==}, model(run(), 1n, P.Standing{}, Some{10n}, right))

def no_answer_is_refused(right: Right(run(), 1n, P.Standing{}, None{})) -> Empty:
  wrong(run(), 1n, P.Standing{}, 9n, None{}, e => e, {==}, model(run(), 1n, P.Standing{}, None{}, right))

# The lower side of a step where the body already touches the upper one.
def low_side_is_refused(right: Right(step(), 0n, P.Walking{P.East{}, 3n}, Some{0n})) -> Empty:
  wrong(step(), 0n, P.Walking{P.East{}, 3n}, 40n, Some{0n}, e => O.false_not_true(e), {==}, model(step(), 0n, P.Walking{P.East{}, 3n}, Some{0n}, right))

def Shut(+plan: P.Plan, +x: Nat, +side: P.Side, +step: Nat) -> Type:
  L.Blocked(plan, P.Spot{x, 0n}, side, 4n, 1n, step)

def verdict(+plan: P.Plan, +x: Nat, +side: P.Side, +step: Nat) -> L.Exactly({shut(plan, x, side, step) == True{} : Bool}, Shut(plan, x, side, step)):
  L.way_is_blocked_by_a_high_step(plan, P.Spot{x, 0n}, side, 4n, 1n, {==}, step)

def blocked(+plan: P.Plan, +x: Nat, +side: P.Side, +step: Nat, yes: {shut(plan, x, side, step) == True{} : Bool}) -> Shut(plan, x, side, step):
  Pair.fst({shut(plan, x, side, step) == True{} : Bool} -> Shut(plan, x, side, step), Shut(plan, x, side, step) -> {shut(plan, x, side, step) == True{} : Bool},
    verdict(plan, x, side, step))(yes)

def really_shut(+plan: P.Plan, +x: Nat, +side: P.Side, +step: Nat, yes: Shut(plan, x, side, step)) -> {shut(plan, x, side, step) == True{} : Bool}:
  Pair.snd({shut(plan, x, side, step) == True{} : Bool} -> Shut(plan, x, side, step), Shut(plan, x, side, step) -> {shut(plan, x, side, step) == True{} : Bool},
    verdict(plan, x, side, step))(yes)

def side_step_is_blocked() -> Shut(beside(9n), 0n, P.East{}, 1n):
  blocked(beside(9n), 0n, P.East{}, 1n, {==})

# Blocking at exactly the limit, a plain step, or an even ramp is refused.
def limit_is_open(yes: Shut(beside(8n), 0n, P.East{}, 1n)) -> Empty:
  O.false_not_true(really_shut(beside(8n), 0n, P.East{}, 1n, yes))

def plain_is_open(yes: Shut(step(), 0n, P.East{}, 0n)) -> Empty:
  O.false_not_true(really_shut(step(), 0n, P.East{}, 0n, yes))

def ramp_is_open(yes: Shut(run(), 0n, P.East{}, 0n)) -> Empty:
  O.false_not_true(really_shut(run(), 0n, P.East{}, 0n, yes))

# ---------------- Why the body has to be narrower than a tile ----------------

# As wide as a tile, the body also touches tiles beside the way, and the game doesn't look
# there. Both laws are then false. Here `half` and `body` are 1. The tile at height 10 isn't
# joined to anything.
def wide() -> P.Plan:
  map([on(0n, 0n, 0n), off(1n, 0n, 1n), off(0n, 1n, 10n)], Nil{})

def wide_height() -> {M.player(wide(), P.Spot{0n, 0n}, P.Standing{}, 1n, 1n) == Some{1n} : Maybe<&2, Nat>}:
  {==}

def wide_height_is_wrong(right: L.Stands(wide(), P.Spot{0n, 0n}, P.Standing{}, 1n, 1n, Some{1n})) -> Empty:
  (_, (_, above)) = right
  O.false_not_true(above(P.Spot{0n, 1n}, 1n, 0n, ({==}, (({==}, {==}), (({==}, {==}), ({==}, {==}))))))

def wide_verdict() -> {M.blocked(wide(), P.Spot{0n, 0n}, P.East{}, 1n, 1n, 0n) == False{} : Bool}:
  {==}

def Lower(+u: P.Spot, +i: Nat, +j: Nat) -> Type:
  L.AtMost((1n + L.floor(wide(), u, 1n, i, j) + 0n * 2n : Nat), 20n)

def on_ramp(x: Nat, i: Nat, +j: Nat, one: {Nat.is_le(x, 1n) == True{} : Bool}, on: {Nat.is_le(i, 2n) == True{} : Bool}) -> Lower(P.Spot{x, 0n}, i, j):
  match x i:
    case 0n 0n:
      {==}
    case 0n 1n:
      {==}
    case 0n 2n:
      {==}
    case 1n 0n:
      {==}
    case 1n 1n:
      {==}
    case 1n 2n:
      {==}
    case 0n 3n+i:
      Empty.absurd(Lower(P.Spot{0n, 0n}, 3n+i, j), O.false_not_true(on))
    case 1n 3n+i:
      Empty.absurd(Lower(P.Spot{1n, 0n}, 3n+i, j), O.false_not_true(on))
    case 2n+x i:
      Empty.absurd(Lower(P.Spot{2n+x, 0n}, i, j), O.false_not_true(one))

def all_lower.at(u: P.Spot, +i: Nat, +j: Nat, other: {P.same_spot(u, P.Spot{0n, 1n}) == False{} : Bool}, painted: {P.painted(wide(), u) == True{} : Bool},
    on: {Nat.is_le(i, 2n) == True{} : Bool}) -> Lower(u, i, j):
  match u:
    case P.Spot{0n, 0n}:
      on_ramp(0n, i, j, {==}, on)
    case P.Spot{1n, 0n}:
      on_ramp(1n, i, j, {==}, on)
    case P.Spot{0n, 1n}:
      Empty.absurd(Lower(P.Spot{0n, 1n}, i, j), O.clash(True{}, other, {==}))
    case P.Spot{0n, 2n+z}:
      Empty.absurd(Lower(P.Spot{0n, 2n+z}, i, j), O.false_not_true(painted))
    case P.Spot{1n, 1n+z}:
      Empty.absurd(Lower(P.Spot{1n, 1n+z}, i, j), O.false_not_true(painted))
    case P.Spot{2n+x, z}:
      Empty.absurd(Lower(P.Spot{2n+x, z}, i, j), O.false_not_true(painted))

def all_lower(u: P.Spot, +i: Nat, +j: Nat, other: {P.same_spot(u, P.Spot{0n, 1n}) == False{} : Bool}, under: L.Under(wide(), 1n, 1n, P.Spot{1n, 1n}, u, i, j)) -> Lower(u, i, j):
  match u:
    case P.Spot{+x, +z}:
      (painted, ((on, _), _)) = under
      all_lower.at(P.Spot{x, z}, i, j, other, painted, on)

def wide_verdict_is_wrong() -> L.Blocked(wide(), P.Spot{0n, 0n}, P.East{}, 1n, 1n, 0n):
  ({==}, (0n, (P.Spot{0n, 1n}, (1n, (0n, ({==}, ({==}, (({==}, (({==}, {==}), (({==}, {==}), ({==}, {==})))),
    +u => +i => +j => other => under => all_lower(u, i, j, other, under)))))))))
