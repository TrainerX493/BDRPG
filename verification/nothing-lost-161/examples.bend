import Base
import ./subject.bend as M
import ./statements.bend as L
import ./maps.bend as R
import ./proof.bend as P

# Short stories with ends worked out by hand, for reading the model and the words of the laws. The
# steps are written in the order in which they happen.

# On this map, after these steps, are these things.
def Has(-start: M.Version, -steps: List<&2, M.Step>, -things: List<&2, M.Thing>) -> Type:
  {L.now(start, R.steps(steps)) == things : List<&2, M.Thing>}

def Is(-a: Bool, -b: Bool) -> Type:
  {a == b : Bool}

# 1. ERASE

# The second of two floors takes the portal and the Ramp with it. The door stays with the first.
def erase_one() -> Has(R.two(), [M.Change{M.Erase{[R.p(1n, 0n, 0n)], []}}],
    [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Side{1n, R.west(1n, 0n, 0n), 1n}, M.Side{2n, R.north(0n, 0n, 0n), 0n}, M.Start{1n, 3n}, M.Hung{0n, 1n, 1n, 7n}, M.Alone{1n, 0n, 30n}, M.Alone{2n, 0n, 1n}]):
  {==}

# The first one takes its wall, the Start and the anchor too.
def erase_other() -> Has(R.two(), [M.Change{M.Erase{[R.p(0n, 0n, 0n)], []}}],
    [M.Floor{2n, R.p(1n, 0n, 0n)}, M.Side{1n, R.west(1n, 0n, 0n), 1n}, M.Alone{1n, 0n, 30n}, M.Alone{2n, 0n, 1n}]):
  {==}

def erase_both() -> Has(R.two(), [M.Change{M.Erase{[R.p(0n, 0n, 0n), R.p(1n, 0n, 0n)], []}}], [M.Alone{1n, 0n, 30n}, M.Alone{2n, 0n, 1n}]):
  {==}

# Only the door, and only at this height.
def erase_the_door() -> Has(R.map([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(0n, 0n, 90n)}, M.Side{1n, R.west(0n, 0n, 0n), 1n}, M.Side{2n, R.west(0n, 0n, 90n), 1n}, M.Side{3n, R.north(0n, 0n, 0n), 1n}]),
    [M.Change{M.Erase{[], [R.west(0n, 0n, 0n)]}}], [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(0n, 0n, 90n)}, M.Side{2n, R.west(0n, 0n, 90n), 1n}, M.Side{3n, R.north(0n, 0n, 0n), 1n}]):
  {==}

def erase_below() -> Has(R.map([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(0n, 0n, 90n)}]), [M.Change{M.Erase{[R.p(0n, 0n, 0n)], []}}], [M.Floor{2n, R.p(0n, 0n, 90n)}]):
  {==}

def erase_nothing() -> Has(R.three(), [M.Change{M.Erase{[R.p(3n, 0n, 0n), R.p(0n, 1n, 0n), R.p(0n, 0n, 1n)], [R.west(1n, 0n, 0n)]}}, M.Undo{}], M.things(R.three())):
  {==}

# 2. FLOOR

# The first floor comes up by 0.10 with its number, its wall, the Start and the anchor. The door stays,
# because the second floor is still there. The connection gets the brush's finish.
def comes_up() -> Has(R.two(), [M.Change{M.Paint{[R.c(0n, 0n)], 10n, 2n, True{}}}],
    [M.Floor{1n, R.p(0n, 0n, 10n)}, M.Floor{2n, R.p(1n, 0n, 0n)}, M.Side{1n, R.west(1n, 0n, 0n), 1n}, M.Side{2n, R.north(0n, 0n, 10n), 0n},
      M.Portal{1n, 1n, 2n}, M.Finish{1n, 2n, 2n}, M.Start{1n, 3n}, M.Hung{0n, 1n, 1n, 7n}, M.Alone{1n, 0n, 30n}, M.Alone{2n, 0n, 1n}]):
  {==}

# Both come up, and then the door does too.
def both_come_up() -> Has(R.two(), [M.Change{M.Paint{[R.c(0n, 0n), R.c(1n, 0n)], 10n, 1n, True{}}}],
    [M.Floor{1n, R.p(0n, 0n, 10n)}, M.Floor{2n, R.p(1n, 0n, 10n)}, M.Side{1n, R.west(1n, 0n, 10n), 1n}, M.Side{2n, R.north(0n, 0n, 10n), 0n},
      M.Portal{1n, 1n, 2n}, M.Finish{1n, 2n, 1n}, M.Start{1n, 3n}, M.Hung{0n, 1n, 1n, 7n}, M.Alone{1n, 0n, 30n}, M.Alone{2n, 0n, 1n}]):
  {==}

def one(height: Nat) -> M.Version:
  R.map([M.Floor{1n, R.p(0n, 0n, height)}])

# From 0.70 it comes, from 0.71 it stays, and there's a new one.
def from_70() -> Has(one(0n), [M.Change{M.Paint{[R.c(0n, 0n)], 70n, 0n, True{}}}], [M.Floor{1n, R.p(0n, 0n, 70n)}]):
  {==}

def from_71() -> Has(one(0n), [M.Change{M.Paint{[R.c(0n, 0n)], 71n, 0n, True{}}}], [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{10n, R.p(0n, 0n, 71n)}]):
  {==}

def down_from_70() -> Has(one(70n), [M.Change{M.Paint{[R.c(0n, 0n)], 0n, 0n, True{}}}], [M.Floor{1n, R.p(0n, 0n, 0n)}]):
  {==}

def down_from_71() -> Has(one(71n), [M.Change{M.Paint{[R.c(0n, 0n)], 0n, 0n, True{}}}], [M.Floor{1n, R.p(0n, 0n, 71n)}, M.Floor{10n, R.p(0n, 0n, 0n)}]):
  {==}

# A Fill moves none.
def fill() -> Has(one(0n), [M.Change{M.Paint{[R.c(0n, 0n)], 10n, 0n, False{}}}], [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{10n, R.p(0n, 0n, 10n)}]):
  {==}

# One floor is at the height already. Then the near one stays where it is.
def there_already() -> Has(R.map([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(0n, 0n, 60n)}]), [M.Change{M.Paint{[R.c(0n, 0n)], 60n, 0n, True{}}}], [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(0n, 0n, 60n)}]):
  {==}

# Two that are near, and a side in the way: nothing happens, also not in the next cell.
def two_near() -> Has(R.map([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(0n, 0n, 60n)}]), [M.Change{M.Paint{[R.c(0n, 0n), R.c(1n, 0n)], 30n, 0n, True{}}}], [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(0n, 0n, 60n)}]):
  {==}

def side_in_the_way() -> Has(R.map([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(1n, 0n, 30n)}, M.Side{1n, R.west(1n, 0n, 0n), 0n}, M.Side{2n, R.west(1n, 0n, 30n), 1n}]),
    [M.Change{M.Paint{[R.c(0n, 0n)], 30n, 0n, True{}}}], [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(1n, 0n, 30n)}, M.Side{1n, R.west(1n, 0n, 0n), 0n}, M.Side{2n, R.west(1n, 0n, 30n), 1n}]):
  {==}

# New floors beside each other share the finish, also with a floor that wasn't painted. Not with one
# that is 0.71 away, across a corner, or one of two that are near.
def new_ones() -> Has(R.map([M.Floor{1n, R.p(0n, 1n, 70n)}]), [M.Change{M.Paint{[R.c(0n, 0n), R.c(1n, 0n)], 0n, 1n, True{}}}],
    [M.Floor{1n, R.p(0n, 1n, 70n)}, M.Floor{10n, R.p(0n, 0n, 0n)}, M.Floor{11n, R.p(1n, 0n, 0n)}, M.Finish{10n, 1n, 1n}, M.Finish{10n, 11n, 1n}]):
  {==}

def too_far() -> Has(R.map([M.Floor{1n, R.p(1n, 0n, 71n)}, M.Floor{2n, R.p(1n, 1n, 0n)}]), [M.Change{M.Paint{[R.c(0n, 0n)], 0n, 1n, True{}}}],
    [M.Floor{1n, R.p(1n, 0n, 71n)}, M.Floor{2n, R.p(1n, 1n, 0n)}, M.Floor{10n, R.p(0n, 0n, 0n)}]):
  {==}

def two_to_choose_from() -> Has(R.map([M.Floor{1n, R.p(1n, 0n, 0n)}, M.Floor{2n, R.p(1n, 0n, 60n)}]), [M.Change{M.Paint{[R.c(0n, 0n)], 30n, 1n, True{}}}],
    [M.Floor{1n, R.p(1n, 0n, 0n)}, M.Floor{2n, R.p(1n, 0n, 60n)}, M.Floor{10n, R.p(0n, 0n, 30n)}]):
  {==}

# Floors on top of each other: a new one at 0, under one at 1.00, beside one at 0.10 and one at 0.71. It
# shares a finish only with the one that is near.
def on_top_of_each_other() -> Has(R.map([M.Floor{1n, R.p(0n, 0n, 100n)}, M.Floor{2n, R.p(1n, 0n, 10n)}, M.Floor{3n, R.p(1n, 0n, 71n)}]), [M.Change{M.Paint{[R.c(0n, 0n)], 0n, 1n, True{}}}],
    [M.Floor{1n, R.p(0n, 0n, 100n)}, M.Floor{2n, R.p(1n, 0n, 10n)}, M.Floor{3n, R.p(1n, 0n, 71n)}, M.Floor{10n, R.p(0n, 0n, 0n)}, M.Finish{10n, 2n, 1n}]):
  {==}

# The one at 0.50 beside it could go with the new one at 0 or with the one at 0.90. So it goes with neither.
def two_that_it_could_be() -> Has(R.map([M.Floor{1n, R.p(0n, 0n, 90n)}, M.Floor{2n, R.p(1n, 0n, 50n)}]), [M.Change{M.Paint{[R.c(0n, 0n)], 0n, 1n, True{}}}],
    [M.Floor{1n, R.p(0n, 0n, 90n)}, M.Floor{2n, R.p(1n, 0n, 50n)}, M.Floor{10n, R.p(0n, 0n, 0n)}]):
  {==}

# 3. THE OTHER TOOLS

# A wall on the door, on a free line, and where no floor is.
def draw() -> Has(R.two(), [M.Change{M.Draw{[R.west(1n, 0n, 0n), R.west(0n, 0n, 0n), R.west(5n, 0n, 0n), R.west(0n, 0n, 10n)], 0n}}],
    [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(1n, 0n, 0n)}, M.Side{1n, R.west(1n, 0n, 0n), 0n}, M.Side{2n, R.north(0n, 0n, 0n), 0n},
      M.Portal{1n, 1n, 2n}, M.Finish{1n, 2n, 1n}, M.Start{1n, 3n}, M.Hung{0n, 1n, 1n, 7n}, M.Alone{1n, 0n, 30n}, M.Alone{2n, 0n, 1n}, M.Side{10n, R.west(0n, 0n, 0n), 0n}]):
  {==}

# The Ramp becomes a Step, also when the pair is the other way round. A pair without a finish gets one,
# and one with a floor that isn't there doesn't.
def connect() -> Has(R.three(), [M.Change{M.Connect{[M.Tie{2n, 1n}, M.Tie{1n, 3n}, M.Tie{1n, 4n}], 0n}}],
    [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(1n, 0n, 0n)}, M.Floor{3n, R.p(2n, 0n, 0n)}, M.Portal{1n, 1n, 2n}, M.Finish{1n, 2n, 0n}, M.Finish{2n, 3n, 0n}, M.Finish{1n, 3n, 0n}]):
  {==}

def start_on(floor: Nat, facing: Nat) -> M.Version:
  R.map([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{2n, R.p(1n, 0n, 0n)}, M.Start{floor, facing}])

def begin_there() -> Has(start_on(1n, 3n), [M.Change{M.Begin{2n}}], M.things(start_on(2n, 0n))):
  {==}

def begin_here() -> Has(start_on(1n, 3n), [M.Change{M.Begin{1n}}], M.things(start_on(1n, 3n))):
  {==}

def begin_nowhere() -> Has(start_on(1n, 3n), [M.Change{M.Begin{7n}}], M.things(start_on(1n, 3n))):
  {==}

def face() -> Has(start_on(1n, 3n), [M.Change{M.Face{2n}}], M.things(start_on(1n, 2n))):
  {==}

def settings(a: Nat, b: Nat, c: Nat) -> M.Version:
  R.map([M.Alone{1n, 0n, a}, M.Alone{2n, 0n, b}, M.Alone{2n, 1n, c}])

def set() -> Has(settings(5n, 6n, 7n), [M.Change{M.Set{2n, 0n, 9n}}], M.things(settings(5n, 9n, 7n))):
  {==}

def set_a_new_one() -> Has(one(0n), [M.Change{M.Set{2n, 0n, 9n}}], [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Alone{2n, 0n, 9n}]):
  {==}

# Two floors, with the wall that is there already, a new door between them, a Ramp and a portal.
def paste() -> Has(R.map([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Side{2n, R.north(0n, 0n, 0n), 1n}, M.Side{1n, R.west(1n, 0n, 0n), 0n}]),
    [M.Change{M.Paste{[R.p(1n, 0n, 0n), R.p(2n, 0n, 0n)], [M.Drawn{R.west(1n, 0n, 0n), 0n}, M.Drawn{R.west(2n, 0n, 0n), 1n}],
      [M.Way{R.p(1n, 0n, 0n), R.p(2n, 0n, 0n), 1n}], [M.Way{R.p(2n, 0n, 0n), R.p(1n, 0n, 0n), 0n}]}}],
    [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Side{2n, R.north(0n, 0n, 0n), 1n}, M.Side{1n, R.west(1n, 0n, 0n), 0n}, M.Floor{10n, R.p(1n, 0n, 0n)}, M.Floor{11n, R.p(2n, 0n, 0n)}, M.Side{10n, R.west(2n, 0n, 0n), 1n},
      M.Finish{10n, 11n, 1n}, M.Portal{10n, 11n, 10n}]):
  {==}

# A floor in the way, another sort of side in the way, a side with no floor, a Ramp to an older floor, a
# portal to nowhere: nothing comes.
def paste_on_a_floor() -> Has(one(0n), [M.Change{M.Paste{[R.p(1n, 0n, 0n), R.p(0n, 0n, 0n)], [], [], []}}], M.things(one(0n))):
  {==}

def paste_on_a_door() -> Has(R.two(), [M.Change{M.Paste{[R.p(2n, 0n, 0n)], [M.Drawn{R.west(1n, 0n, 0n), 0n}], [], []}}], M.things(R.two())):
  {==}

def paste_in_the_air() -> Has(one(0n), [M.Change{M.Paste{[R.p(1n, 0n, 0n)], [M.Drawn{R.west(5n, 0n, 0n), 0n}], [], []}}], M.things(one(0n))):
  {==}

def paste_an_older_floor() -> Has(one(0n), [M.Change{M.Paste{[R.p(1n, 0n, 0n)], [], [M.Way{R.p(1n, 0n, 0n), R.p(0n, 0n, 0n), 1n}], []}}], M.things(one(0n))):
  {==}

def paste_to_nowhere() -> Has(one(0n), [M.Change{M.Paste{[R.p(1n, 0n, 0n)], [], [], [M.Way{R.p(1n, 0n, 0n), R.p(5n, 0n, 0n), 1n}]}}], M.things(one(0n))):
  {==}

# 4. UNDO, REDO AND OPENING

def undo() -> Has(R.two(), [M.Change{M.Erase{[R.p(0n, 0n, 0n)], []}}, M.Undo{}], M.things(R.two())):
  {==}

def redo() -> Has(R.two(), [M.Change{M.Erase{[R.p(0n, 0n, 0n), R.p(1n, 0n, 0n)], []}}, M.Change{M.Set{2n, 0n, 0n}}, M.Undo{}, M.Undo{}, M.Redo{}], [M.Alone{1n, 0n, 30n}, M.Alone{2n, 0n, 1n}]):
  {==}

# A new change leaves nothing to redo. One that changes nothing, and one that is refused, leave Redo.
def no_redo() -> Has(start_on(1n, 0n), [M.Change{M.Face{1n}}, M.Undo{}, M.Change{M.Face{2n}}, M.Redo{}], M.things(start_on(1n, 2n))):
  {==}

def still_redo() -> Has(start_on(1n, 0n), [M.Change{M.Face{1n}}, M.Undo{}, M.Change{M.Face{0n}}, M.Change{M.Paste{[R.p(0n, 0n, 0n)], [], [], []}}, M.Redo{}], M.things(start_on(1n, 1n))):
  {==}

def opened() -> Has(R.two(), [M.Reopen{}], M.things(R.two())):
  {==}

def no_undo() -> Has(start_on(1n, 0n), [M.Change{M.Face{1n}}, M.Reopen{}, M.Undo{}], M.things(start_on(1n, 1n))):
  {==}

def no_redo_either() -> Has(start_on(1n, 0n), [M.Change{M.Face{1n}}, M.Undo{}, M.Reopen{}, M.Redo{}], M.things(start_on(1n, 0n))):
  {==}

# The Start faces 0, then 1, and so on up to 51. Undo goes back 50 of these 52 turns, and no further.
def turned() -> List<&2, M.Step>:
  R.turns(52n)

def fifty() -> {L.now(start_on(1n, 60n), R.often(50n, M.Undo{}, turned())) == M.things(start_on(1n, 1n)) : List<&2, M.Thing>}:
  {==}

def not_fifty_one() -> {L.now(start_on(1n, 60n), R.often(51n, M.Undo{}, turned())) == M.things(start_on(1n, 1n)) : List<&2, M.Thing>}:
  {==}

def but_forty_nine() -> {L.now(start_on(1n, 60n), R.often(49n, M.Undo{}, turned())) == M.things(start_on(1n, 2n)) : List<&2, M.Thing>}:
  {==}

# A floor that comes back after Undo and the next new one have different numbers.
def numbers_go_on() -> Has(one(0n), [M.Change{M.Paint{[R.c(1n, 0n)], 0n, 0n, False{}}}, M.Undo{}, M.Change{M.Paint{[R.c(3n, 0n)], 0n, 0n, False{}}}], [M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{11n, R.p(3n, 0n, 0n)}]):
  {==}

# 5. THE WORDS OF THE LAWS, by themselves

# There, with everything the same. Each of these differs in one thing.
def is_there() -> {[L.there(M.things(R.two()), M.Floor{2n, R.p(1n, 0n, 0n)}), L.there(M.things(R.two()), M.Side{1n, R.west(1n, 0n, 0n), 1n}), L.there(M.things(R.two()), M.Portal{1n, 1n, 2n}),
      L.there(M.things(R.two()), M.Finish{1n, 2n, 1n}), L.there(M.things(R.two()), M.Start{1n, 3n}), L.there(M.things(R.two()), M.Hung{0n, 1n, 1n, 7n}), L.there(M.things(R.two()), M.Alone{2n, 0n, 1n})] ==
    [True{}, True{}, True{}, True{}, True{}, True{}, True{}] : List<&2, Bool>}:
  {==}

def not_that_floor() -> {[L.there(M.things(R.two()), M.Floor{3n, R.p(1n, 0n, 0n)}), L.there(M.things(R.two()), M.Floor{2n, R.p(2n, 0n, 0n)}), L.there(M.things(R.two()), M.Floor{2n, R.p(1n, 1n, 0n)}),
      L.there(M.things(R.two()), M.Floor{2n, R.p(1n, 0n, 1n)})] == [False{}, False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

def not_that_side() -> {[L.there(M.things(R.two()), M.Side{3n, R.west(1n, 0n, 0n), 1n}), L.there(M.things(R.two()), M.Side{1n, R.west(2n, 0n, 0n), 1n}), L.there(M.things(R.two()), M.Side{1n, R.west(1n, 1n, 0n), 1n}),
      L.there(M.things(R.two()), M.Side{1n, R.west(1n, 0n, 1n), 1n}), L.there(M.things(R.two()), M.Side{1n, R.north(1n, 0n, 0n), 1n}), L.there(M.things(R.two()), M.Side{1n, R.west(1n, 0n, 0n), 0n})] ==
    [False{}, False{}, False{}, False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

def not_that_way() -> {[L.there(M.things(R.two()), M.Portal{2n, 1n, 2n}), L.there(M.things(R.two()), M.Portal{1n, 2n, 2n}), L.there(M.things(R.two()), M.Portal{1n, 1n, 1n}),
      L.there(M.things(R.two()), M.Finish{2n, 2n, 1n}), L.there(M.things(R.two()), M.Finish{1n, 1n, 1n}), L.there(M.things(R.two()), M.Finish{1n, 2n, 0n})] == [False{}, False{}, False{}, False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

def not_that_other() -> {[L.there(M.things(R.two()), M.Start{2n, 3n}), L.there(M.things(R.two()), M.Start{1n, 0n}), L.there(M.things(R.two()), M.Hung{1n, 1n, 1n, 7n}), L.there(M.things(R.two()), M.Hung{0n, 2n, 1n, 7n}),
      L.there(M.things(R.two()), M.Hung{0n, 1n, 2n, 7n}), L.there(M.things(R.two()), M.Hung{0n, 1n, 1n, 0n}), L.there(M.things(R.two()), M.Alone{3n, 0n, 1n}), L.there(M.things(R.two()), M.Alone{2n, 1n, 1n}),
      L.there(M.things(R.two()), M.Alone{2n, 0n, 0n})] == [False{}, False{}, False{}, False{}, False{}, False{}, False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

# A floor of any number, and one at any place.
def some() -> List<&2, M.Thing>:
  [M.Side{3n, R.west(9n, 9n, 9n), 0n}, M.Floor{4n, R.p(2n, 3n, 5n)}, M.Floor{5n, R.p(7n, 0n, 5n)}]

def floors() -> {[L.floor(some(), 4n), L.floor(some(), 5n), L.floor(some(), 3n), L.floor_at(some(), R.p(2n, 3n, 5n)), L.floor_at(some(), R.p(7n, 0n, 5n)), L.floor_at(some(), R.p(9n, 9n, 9n)), L.floor_at(some(), R.p(2n, 3n, 4n))] ==
    [True{}, True{}, False{}, True{}, True{}, False{}, False{}] : List<&2, Bool>}:
  {==}

# The four sides of the first floor, one of the second, and then lines beside, above and across.
def four_sides() -> {[L.beside(some(), R.west(2n, 3n, 5n)), L.beside(some(), R.west(3n, 3n, 5n)), L.beside(some(), R.north(2n, 3n, 5n)), L.beside(some(), R.north(2n, 4n, 5n)), L.beside(some(), R.north(7n, 0n, 5n))] ==
    [True{}, True{}, True{}, True{}, True{}] : List<&2, Bool>}:
  {==}

def other_lines() -> {[L.beside(some(), R.west(1n, 3n, 5n)), L.beside(some(), R.west(4n, 3n, 5n)), L.beside(some(), R.north(2n, 2n, 5n)), L.beside(some(), R.north(2n, 5n, 5n)), L.beside(some(), R.west(2n, 3n, 6n)),
      L.beside(some(), R.west(2n, 4n, 5n)), L.beside(some(), R.north(3n, 3n, 5n)), L.beside(some(), R.west(0n, 3n, 5n)), L.beside(some(), R.north(2n, 0n, 5n))] ==
    [False{}, False{}, False{}, False{}, False{}, False{}, False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

def the_edge() -> {[L.beside([M.Floor{1n, R.p(0n, 0n, 0n)}], R.west(0n, 0n, 0n)), L.beside([M.Floor{1n, R.p(0n, 0n, 0n)}], R.north(0n, 0n, 0n))] == [True{}, True{}] : List<&2, Bool>}:
  {==}

# What each kind of thing needs. Floors 4 and 5 are there, 6 isn't.
def has_what_it_needs() -> {[L.held(some(), M.Floor{6n, R.p(0n, 0n, 0n)}), L.held(some(), M.Side{1n, R.west(2n, 3n, 5n), 0n}), L.held(some(), M.Portal{1n, 4n, 5n}), L.held(some(), M.Finish{4n, 5n, 0n}),
      L.held(some(), M.Start{4n, 0n}), L.held(some(), M.Hung{0n, 6n, 5n, 6n}), L.held(some(), M.Alone{6n, 6n, 6n})] == [True{}, True{}, True{}, True{}, True{}, True{}, True{}] : List<&2, Bool>}:
  {==}

def lacks_something() -> {[L.held(some(), M.Side{1n, R.west(4n, 3n, 5n), 0n}), L.held(some(), M.Portal{4n, 6n, 5n}), L.held(some(), M.Portal{4n, 4n, 6n}), L.held(some(), M.Finish{6n, 5n, 4n}), L.held(some(), M.Finish{4n, 6n, 4n}),
      L.held(some(), M.Start{6n, 4n}), L.held(some(), M.Hung{4n, 4n, 6n, 4n})] == [False{}, False{}, False{}, False{}, False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

def in_order() -> {[L.in_order(M.things(R.two())), L.in_order(M.things(R.three())), L.in_order([]), L.in_order(some())] == [True{}, True{}, True{}, False{}] : List<&2, Bool>}:
  {==}

# Not in order: a portal to floor 2, a floor on a floor, and a side on a side, the first and the last.
def not_in_order() -> {[L.in_order([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Portal{1n, 1n, 2n}]), L.in_order([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Start{1n, 0n}, M.Floor{2n, R.p(0n, 0n, 0n)}]),
      L.in_order([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Side{1n, R.west(0n, 0n, 0n), 0n}, M.Side{3n, R.north(0n, 0n, 0n), 0n}, M.Side{2n, R.west(0n, 0n, 0n), 1n}])] == [False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

def but_apart() -> {[L.apart([M.Floor{1n, R.p(0n, 0n, 0n)}, M.Floor{1n, R.p(0n, 0n, 1n)}]), L.apart([M.Side{1n, R.west(0n, 0n, 0n), 0n}, M.Side{1n, R.north(0n, 0n, 0n), 0n}])] == [True{}, True{}] : List<&2, Bool>}:
  {==}

# Picked: a floor by its place and a side by its line, and never anything else.
def picks(thing: M.Thing) -> Bool:
  L.picked([R.p(4n, 4n, 4n), R.p(1n, 0n, 0n)], [R.west(4n, 4n, 4n), R.west(1n, 0n, 0n)], thing)

def picked() -> {[picks(M.Floor{1n, R.p(1n, 0n, 0n)}), picks(M.Floor{1n, R.p(4n, 4n, 4n)}), picks(M.Side{1n, R.west(1n, 0n, 0n), 1n}), picks(M.Side{1n, R.west(4n, 4n, 4n), 1n})] == [True{}, True{}, True{}, True{}] : List<&2, Bool>}:
  {==}

def not_picked() -> {[picks(M.Floor{1n, R.p(1n, 0n, 1n)}), picks(M.Side{1n, R.north(1n, 0n, 0n), 1n}), picks(M.Portal{1n, 1n, 1n}), picks(M.Finish{1n, 0n, 0n}), picks(M.Start{1n, 0n}), picks(M.Hung{1n, 0n, 0n, 0n}), picks(M.Alone{1n, 0n, 0n})] ==
    [False{}, False{}, False{}, False{}, False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

def pairs() -> {[L.pair_in([M.Tie{1n, 2n}, M.Tie{4n, 3n}], 1n, 2n), L.pair_in([M.Tie{1n, 2n}, M.Tie{4n, 3n}], 2n, 1n), L.pair_in([M.Tie{1n, 2n}, M.Tie{4n, 3n}], 3n, 4n), L.pair_in([M.Tie{1n, 2n}, M.Tie{4n, 3n}], 1n, 3n),
      L.pair_in([M.Tie{1n, 2n}, M.Tie{4n, 3n}], 1n, 1n), L.pair_in([M.Tie{1n, 2n}, M.Tie{4n, 3n}], 2n, 2n)] == [True{}, True{}, True{}, False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

# Painted: this floor, in one of these cells, at this height.
def is_painted() -> {[L.painted(some(), [R.c(0n, 0n), R.c(2n, 3n)], 5n, 4n), L.painted(some(), [R.c(7n, 0n)], 5n, 5n), L.painted(some(), [R.c(2n, 3n)], 5n, 5n), L.painted(some(), [R.c(2n, 3n)], 4n, 4n),
      L.painted(some(), [R.c(2n, 0n), R.c(0n, 3n)], 5n, 4n), L.painted(some(), [], 5n, 4n)] == [True{}, True{}, False{}, False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

# At most 0.70, up and down, and only in a painted cell.
def comes_from() -> {[L.lifted([R.c(1n, 2n)], 100n, R.p(1n, 2n, 30n)), L.lifted([R.c(1n, 2n)], 100n, R.p(1n, 2n, 170n)), L.lifted([R.c(1n, 2n)], 100n, R.p(1n, 2n, 29n)), L.lifted([R.c(1n, 2n)], 100n, R.p(1n, 2n, 171n)),
      L.lifted([R.c(1n, 2n)], 100n, R.p(1n, 3n, 90n))] == [R.p(1n, 2n, 100n), R.p(1n, 2n, 100n), R.p(1n, 2n, 29n), R.p(1n, 2n, 171n), R.p(1n, 3n, 90n)] : List<&2, M.Place>}:
  {==}

def goes_along() -> {[L.raised(some(), 8n, R.west(2n, 3n, 5n)), L.raised(some(), 8n, R.west(2n, 3n, 4n)), L.raised(some(), 8n, R.north(2n, 3n, 4n))] == [R.west(2n, 3n, 5n), R.west(2n, 3n, 8n), R.north(2n, 3n, 8n)] : List<&2, M.Line>}:
  {==}

# What each request may make of each kind of thing. `up` is Floor and `fill` a Fill, at 6 over floor 4.
def after_it() -> List<&2, M.Thing>:
  [M.Floor{4n, R.p(2n, 3n, 6n)}, M.Floor{5n, R.p(7n, 0n, 6n)}, M.Floor{6n, R.p(8n, 0n, 6n)}]

def paints(moves: Bool, thing: M.Thing) -> M.Thing:
  L.changed(M.Paint{[R.c(2n, 3n)], 6n, 2n, moves}, after_it(), thing)

def by_floor() -> {[paints(True{}, M.Floor{4n, R.p(2n, 3n, 5n)}), paints(True{}, M.Side{1n, R.west(2n, 3n, 5n), 1n}), paints(True{}, M.Side{1n, R.west(8n, 0n, 6n), 1n}), paints(True{}, M.Finish{5n, 4n, 0n}), paints(True{}, M.Finish{4n, 5n, 0n}),
      paints(True{}, M.Finish{5n, 6n, 0n}), paints(True{}, M.Portal{1n, 4n, 5n}), paints(True{}, M.Start{4n, 1n}), paints(True{}, M.Hung{1n, 1n, 4n, 1n}), paints(True{}, M.Alone{1n, 1n, 1n})] ==
    [M.Floor{4n, R.p(2n, 3n, 6n)}, M.Side{1n, R.west(2n, 3n, 6n), 1n}, M.Side{1n, R.west(8n, 0n, 6n), 1n}, M.Finish{5n, 4n, 2n}, M.Finish{4n, 5n, 2n},
      M.Finish{5n, 6n, 0n}, M.Portal{1n, 4n, 5n}, M.Start{4n, 1n}, M.Hung{1n, 1n, 4n, 1n}, M.Alone{1n, 1n, 1n}] : List<&2, M.Thing>}:
  {==}

def by_fill() -> {[paints(False{}, M.Floor{4n, R.p(2n, 3n, 5n)}), paints(False{}, M.Side{1n, R.west(2n, 3n, 5n), 1n}), paints(False{}, M.Finish{5n, 4n, 0n}), paints(False{}, M.Finish{5n, 6n, 0n})] ==
    [M.Floor{4n, R.p(2n, 3n, 5n)}, M.Side{1n, R.west(2n, 3n, 5n), 1n}, M.Finish{5n, 4n, 2n}, M.Finish{5n, 6n, 0n}] : List<&2, M.Thing>}:
  {==}

def by_wall() -> {[L.changed(M.Draw{[R.west(0n, 0n, 0n)], 2n}, after_it(), M.Side{1n, R.west(0n, 0n, 0n), 1n}), L.changed(M.Draw{[R.west(0n, 0n, 0n)], 2n}, after_it(), M.Side{1n, R.north(0n, 0n, 0n), 1n}),
      L.changed(M.Draw{[R.west(0n, 0n, 0n)], 2n}, after_it(), M.Finish{4n, 5n, 1n})] == [M.Side{1n, R.west(0n, 0n, 0n), 2n}, M.Side{1n, R.north(0n, 0n, 0n), 1n}, M.Finish{4n, 5n, 1n}] : List<&2, M.Thing>}:
  {==}

def by_finish_only() -> {[L.changed(M.Connect{[M.Tie{4n, 5n}], 2n}, after_it(), M.Finish{5n, 4n, 1n}), L.changed(M.Connect{[M.Tie{4n, 5n}], 2n}, after_it(), M.Finish{4n, 6n, 1n}),
      L.changed(M.Connect{[M.Tie{4n, 5n}], 2n}, after_it(), M.Side{4n, R.west(0n, 0n, 0n), 1n})] == [M.Finish{5n, 4n, 2n}, M.Finish{4n, 6n, 1n}, M.Side{4n, R.west(0n, 0n, 0n), 1n}] : List<&2, M.Thing>}:
  {==}

# Set start here moves the Start to that floor and turns it North. Not when it's there already, and not
# to a floor that isn't there.
def by_begin() -> {[L.changed(M.Begin{5n}, after_it(), M.Start{4n, 3n}), L.changed(M.Begin{4n}, after_it(), M.Start{4n, 3n}), L.changed(M.Begin{7n}, after_it(), M.Start{4n, 3n}), L.changed(M.Begin{5n}, after_it(), M.Hung{1n, 1n, 4n, 3n})] ==
    [M.Start{5n, 0n}, M.Start{4n, 3n}, M.Start{4n, 3n}, M.Hung{1n, 1n, 4n, 3n}] : List<&2, M.Thing>}:
  {==}

def by_the_rest() -> {[L.changed(M.Face{2n}, after_it(), M.Start{4n, 3n}), L.changed(M.Face{2n}, after_it(), M.Alone{4n, 3n, 3n}), L.changed(M.Set{1n, 0n, 9n}, after_it(), M.Alone{1n, 0n, 3n}), L.changed(M.Set{1n, 0n, 9n}, after_it(), M.Alone{1n, 1n, 3n}),
      L.changed(M.Set{1n, 0n, 9n}, after_it(), M.Alone{2n, 0n, 3n}), L.changed(M.Set{1n, 0n, 9n}, after_it(), M.Start{1n, 0n}), L.changed(M.Paste{[R.p(2n, 3n, 5n)], [], [], []}, after_it(), M.Floor{4n, R.p(2n, 3n, 5n)})] ==
    [M.Start{4n, 2n}, M.Alone{4n, 3n, 3n}, M.Alone{1n, 0n, 9n}, M.Alone{1n, 1n, 3n}, M.Alone{2n, 0n, 3n}, M.Start{1n, 0n}, M.Floor{4n, R.p(2n, 3n, 5n)}] : List<&2, M.Thing>}:
  {==}

# What the first law allows. Before were a floor at 5 and one at 0. For Erase, at (7, 0) and 5, only the
# picked floor and what lacks something may be gone. For Floor, no floor may be gone.
def allowed() -> {[L.safe(M.Erase{[R.p(7n, 0n, 5n)], []}, [], M.Floor{5n, R.p(7n, 0n, 5n)}), L.safe(M.Erase{[R.p(7n, 0n, 5n)], []}, [M.Floor{4n, R.p(0n, 0n, 0n)}], M.Portal{1n, 4n, 5n}),
      L.safe(M.Paint{[R.c(2n, 3n)], 6n, 2n, True{}}, after_it(), M.Floor{4n, R.p(2n, 3n, 5n)}), L.safe(M.Paint{[R.c(2n, 3n)], 6n, 2n, True{}}, after_it(), M.Floor{4n, R.p(2n, 3n, 6n)})] == [True{}, True{}, True{}, True{}] : List<&2, Bool>}:
  {==}

def not_allowed() -> {[L.safe(M.Erase{[R.p(7n, 0n, 5n)], []}, [], M.Floor{5n, R.p(7n, 0n, 4n)}), L.safe(M.Erase{[R.p(7n, 0n, 5n)], []}, after_it(), M.Portal{1n, 4n, 5n}), L.safe(M.Paint{[R.c(2n, 3n)], 6n, 2n, True{}}, after_it(), M.Floor{9n, R.p(2n, 3n, 5n)}),
      L.safe(M.Face{1n}, after_it(), M.Start{4n, 1n}), L.safe(M.Paint{[R.c(2n, 3n)], 6n, 2n, True{}}, after_it(), M.Portal{1n, 4n, 7n})] == [False{}, False{}, False{}, False{}, False{}] : List<&2, Bool>}:
  {==}

# The trail: `a`, `b` and `c` are three maps.
def a() -> List<&2, M.Thing>:
  [M.Alone{1n, 1n, 1n}]

def b() -> List<&2, M.Thing>:
  [M.Alone{2n, 2n, 2n}]

def c() -> List<&2, M.Thing>:
  []

def trails() -> {[L.moved(False{}, a(), L.Trail{b(), [c()], [c()]}), L.moved(True{}, a(), L.Trail{b(), [c()], [c()]}), L.back(L.Trail{b(), [a(), c()], [c()]}), L.back(L.Trail{b(), [], [c()]}),
      L.forth(L.Trail{b(), [c()], [a(), c()]}), L.forth(L.Trail{b(), [c()], []}), L.opened(L.Trail{b(), [a()], [c()]})] ==
    [L.Trail{a(), [b(), c()], []}, L.Trail{b(), [c()], [c()]}, L.Trail{a(), [c()], [b(), c()]}, L.Trail{b(), [], [c()]}, L.Trail{a(), [b(), c()], [c()]}, L.Trail{b(), [c()], []}, L.Trail{b(), [], []}] : List<&2, L.Trail>}:
  {==}

def the_first_two() -> {[L.up_to([a(), b(), c()], 2n), L.up_to([a()], 2n), L.up_to([a()], 0n)] == [[a(), b()], [a()], []] : List<&2, List<&2, List<&2, M.Thing>>>}:
  {==}

# 6. THE LAWS THEMSELVES, applied to this story: the first floor comes up by 0.10 with its wall, Undo,
# Redo, save and open, and the Start turns.
def story() -> List<&2, M.Step>:
  R.steps([M.Change{M.Paint{[R.c(0n, 0n)], 10n, 2n, True{}}}, M.Undo{}, M.Redo{}, M.Reopen{}, M.Change{M.Face{2n}}])

# Law 1. Whatever is there then is safe when the second floor is erased.
def all_safe(+thing: M.Thing, was: {L.there(L.now(R.two(), story()), thing) == True{} : Bool}) -> {L.safe(M.Erase{[R.p(1n, 0n, 0n)], []}, L.after(R.two(), story(), M.Erase{[R.p(1n, 0n, 0n)], []}), thing) == True{} : Bool}:
  L.nothing_else_goes(R.two(), story(), M.Erase{[R.p(1n, 0n, 0n)], []}, thing, was)

# And the wall is there, as the {==} shows, at its new height. It isn't picked and has its floor. So
# it's still there after that.
def the_wall_stays() -> {L.there(L.after(R.two(), story(), M.Erase{[R.p(1n, 0n, 0n)], []}), M.Side{2n, R.north(0n, 0n, 10n), 0n}) == True{} : Bool}:
  all_safe(M.Side{2n, R.north(0n, 0n, 10n), 0n}, {==})

# When the second floor comes to 0.10 too, so may the door.
def the_door_comes() -> {Bool.or(L.there(L.after(R.two(), story(), M.Paint{[R.c(1n, 0n)], 10n, 0n, True{}}), M.Side{1n, R.west(1n, 0n, 0n), 1n}),
      L.there(L.after(R.two(), story(), M.Paint{[R.c(1n, 0n)], 10n, 0n, True{}}), M.Side{1n, R.west(1n, 0n, 10n), 1n})) == True{} : Bool}:
  L.nothing_else_goes(R.two(), story(), M.Paint{[R.c(1n, 0n)], 10n, 0n, True{}}, M.Side{1n, R.west(1n, 0n, 0n), 1n}, {==})

# Law 2. Whatever is there after that Erase was there before, and it isn't at that place.
def only_what_was(+thing: M.Thing, left: {L.there(L.after(R.two(), story(), M.Erase{[R.p(1n, 0n, 0n)], []}), thing) == True{} : Bool}) ->
    {Bool.and(L.there(L.now(R.two(), story()), thing), Bool.not(L.picked([R.p(1n, 0n, 0n)], [], thing))) == True{} : Bool}:
  L.what_you_pick_is_gone(R.two(), story(), [R.p(1n, 0n, 0n)], [], thing, left)

# And something is: the first floor.
def the_first_floor() -> {Bool.and(L.there(L.now(R.two(), story()), M.Floor{1n, R.p(0n, 0n, 10n)}), Bool.not(L.picked([R.p(1n, 0n, 0n)], [], M.Floor{1n, R.p(0n, 0n, 10n)}))) == True{} : Bool}:
  only_what_was(M.Floor{1n, R.p(0n, 0n, 10n)}, {==})

# Law 3. The map was in order, so it is after any history, and so after this one.
def always_in_order(+history: List<&2, M.Step>) -> {L.in_order(L.now(R.two(), history)) == True{} : Bool}:
  L.everything_has_its_place(R.two(), history, {==})

def in_order_here() -> {L.in_order(L.now(R.two(), story())) == True{} : Bool}:
  always_in_order(story())

# Law 4. Whatever change comes after the project was opened, Undo gives back what was there before it.
def undone(+request: M.Request) -> {L.now(R.two(), [M.Undo{}, M.Change{request}, M.Reopen{}]) == L.here(L.trail(R.two(), [M.Undo{}, M.Change{request}, M.Reopen{}])) : List<&2, M.Thing>}:
  L.it_all_comes_back(R.two(), [M.Undo{}, M.Change{request}, M.Reopen{}])

def back.if(same: Bool, +new: List<&2, M.Thing>, +old: List<&2, M.Thing>) -> {L.here(L.back(L.moved(same, new, L.Trail{old, [], []}))) == old : List<&2, M.Thing>}:
  match same:
    case True{}:
      {==}
    case False{}:
      {==}

def back_to_two(+request: M.Request) -> {L.now(R.two(), [M.Undo{}, M.Change{request}, M.Reopen{}]) == M.things(R.two()) : List<&2, M.Thing>}:
  +new = L.after(R.two(), [M.Reopen{}], request)
  Equal.trans(List<&2, M.Thing>, L.now(R.two(), [M.Undo{}, M.Change{request}, M.Reopen{}]), L.here(L.trail(R.two(), [M.Undo{}, M.Change{request}, M.Reopen{}])), M.things(R.two()),
    undone(request), back.if(M.same_all(new, M.things(R.two())), new, M.things(R.two())))
