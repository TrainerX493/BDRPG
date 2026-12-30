import Base
import ./subject.bend as M
import ./statements.bend as L
import ./files.bend as W
import ./proof.bend as P

# Short stories with ends worked out by hand, for reading the model and the words of the laws. The
# steps are written in the order in which they happen. Kind 0 is floors and kind 1 sides. The things
# are called 5 to 9.

def tell(steps: List<&2, M.Step>, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case Nil{}:
      history
    case Con{step, rest}:
      tell(rest, step <> history)

def after(steps: List<&2, M.Step>) -> List<&2, M.Step>:
  tell(steps, Nil{})

def new(number: Nat, which: Nat) -> M.Step:
  M.Change{[M.Add{0n, number, which, 0n}]}

def move(number: Nat, to: Nat) -> M.Step:
  M.Change{[M.Set{0n, number, to}]}

def remove(number: Nat) -> M.Step:
  M.Change{[M.Remove{0n, number}]}

# After these steps, these things are on the map.
def Has(-steps: List<&2, M.Step>, -things: List<&2, M.Thing>) -> Type:
  {M.on(M.run(after(steps))) == things : List<&2, M.Thing>}

# And the game offers this number for the next floor.
def Offers(-steps: List<&2, M.Step>, -number: Nat) -> Type:
  {M.next(M.run(after(steps)), 0n) == number : Nat}

# 1. Numbers begin at 1, for each kind.

def nothing_yet() -> Offers([], 1n):
  {==}

def floor_and_side() -> Has([M.Change{[M.Add{0n, 1n, 5n, 0n}, M.Add{1n, 1n, 6n, 0n}]}], [M.Thing{0n, 1n, 5n, 0n}, M.Thing{1n, 1n, 6n, 0n}]):
  {==}

def a_side_is_no_floor() -> Offers([M.Change{[M.Add{1n, 4n, 6n, 0n}]}], 1n):
  {==}

def a_floor_is_no_side() -> {M.next(M.run(after([new(3n, 5n)])), 1n) == 1n : Nat}:
  {==}

def side_1_after_floor_3() -> Has([new(3n, 5n), M.Change{[M.Add{1n, 1n, 6n, 0n}]}], [M.Thing{0n, 3n, 5n, 0n}, M.Thing{1n, 1n, 6n, 0n}]):
  {==}

# 2. A number that was given out never comes again: not after Undo, a removal or opening.

def after_undo() -> Has([new(1n, 5n), M.Undo{}, new(1n, 6n), new(2n, 6n)], [M.Thing{0n, 2n, 6n, 0n}]):
  {==}

def after_undo_the_next_is_2() -> Offers([new(1n, 5n), M.Undo{}], 2n):
  {==}

def after_a_removal() -> Has([new(1n, 5n), remove(1n), new(1n, 6n)], []):
  {==}

def after_opening() -> Offers([new(1n, 5n), remove(1n), M.Reopen{}], 2n):
  {==}

def in_the_same_change() -> Has([new(1n, 5n), M.Change{[M.Remove{0n, 1n}, M.Add{0n, 1n, 6n, 0n}]}], [M.Thing{0n, 1n, 5n, 0n}]):
  {==}

def twice_in_one_change() -> Has([M.Change{[M.Add{0n, 1n, 5n, 0n}, M.Remove{0n, 1n}, M.Add{0n, 1n, 6n, 0n}]}], []):
  {==}

# 3. Numbers can be skipped, and one change can give out 3 before 2. It can't give out 4 twice, and
# then nothing of it happens. After it, a lower number than the highest is refused too.

def any_order() -> Has([M.Change{[M.Add{0n, 3n, 5n, 0n}, M.Add{0n, 2n, 6n, 0n}]}, M.Change{[M.Add{0n, 4n, 7n, 0n}, M.Add{0n, 4n, 8n, 0n}]}],
    [M.Thing{0n, 3n, 5n, 0n}, M.Thing{0n, 2n, 6n, 0n}]):
  {==}

def not_below_the_highest() -> Has([new(5n, 5n), remove(5n), new(3n, 6n)], []):
  {==}

def the_highest_counts() -> Offers([M.Change{[M.Add{0n, 3n, 5n, 0n}, M.Add{0n, 2n, 6n, 0n}]}], 4n):
  {==}

# 4. A thing keeps its number and its mark when it changes. The rest stays as it is.

def moves() -> Has([new(1n, 5n), new(2n, 6n), move(1n, 9n)], [M.Thing{0n, 1n, 5n, 9n}, M.Thing{0n, 2n, 6n, 0n}]):
  {==}

def goes() -> Has([new(1n, 5n), new(2n, 6n), remove(1n)], [M.Thing{0n, 2n, 6n, 0n}]):
  {==}

def nothing_to_move_or_remove() -> Has([new(1n, 5n), M.Undo{}, move(1n, 9n), remove(1n), M.Redo{}], [M.Thing{0n, 1n, 5n, 0n}]):
  {==}

# 5. Undo and Redo bring back the same things with the same numbers. A change that is refused leaves
# Redo, one that goes through doesn't. Opening leaves nothing to undo or redo.

def there_and_back() -> Has([new(1n, 5n), new(2n, 6n), remove(1n), M.Undo{}, M.Undo{}, M.Redo{}], [M.Thing{0n, 1n, 5n, 0n}, M.Thing{0n, 2n, 6n, 0n}]):
  {==}

def redo_is_left() -> Has([new(1n, 5n), M.Undo{}, new(1n, 6n), M.Redo{}], [M.Thing{0n, 1n, 5n, 0n}]):
  {==}

def redo_is_gone() -> Has([new(1n, 5n), M.Undo{}, new(2n, 6n), M.Redo{}], [M.Thing{0n, 2n, 6n, 0n}]):
  {==}

def no_undo_after_opening() -> Has([new(1n, 5n), M.Reopen{}, M.Undo{}], [M.Thing{0n, 1n, 5n, 0n}]):
  {==}

def no_redo_after_opening() -> Has([new(1n, 5n), M.Undo{}, M.Reopen{}, M.Redo{}], []):
  {==}

# A number that a change gives out and takes back stays used, and that is a step for Undo. One that
# moves a floor to where it is isn't.
def only_the_number() -> Offers([M.Change{[M.Add{0n, 1n, 5n, 0n}, M.Remove{0n, 1n}]}], 2n):
  {==}

def no_step() -> Has([new(1n, 5n), move(1n, 0n), M.Undo{}], []):
  {==}

def a_step() -> Has([new(1n, 5n), M.Change{[M.Add{0n, 2n, 6n, 0n}, M.Remove{0n, 2n}]}, M.Undo{}], [M.Thing{0n, 1n, 5n, 0n}]):
  {==}

# Floor 1 moves to a new place each time, the last time to 1.
def moving(n: Nat) -> List<&2, M.Step>:
  match n:
    case 0n:
      Nil{}
    case 1n+(+n):
      move(1n, 1n+n) <> moving(n)

def often(n: Nat, +step: M.Step) -> List<&2, M.Step>:
  match n:
    case 0n:
      Nil{}
    case 1n+n:
      step <> often(n, step)

# Undo goes back 50 of these 52 changes: the first move stays, and so does the floor.
def fifty_steps() -> Has(new(1n, 5n) <> List.append(&2, M.Step, moving(51n), often(60n, M.Undo{})), [M.Thing{0n, 1n, 5n, 51n}]):
  {==}

# 6. The words of the laws, by themselves.

# 5 was floor 1, and 6 is floor 2.
def story() -> List<&2, M.Step>:
  after([new(1n, 5n), new(1n, 6n), remove(1n), new(2n, 6n), M.Undo{}, M.Redo{}, M.Reopen{}, move(2n, 3n)])

def five_was_floor_1() -> {L.was(story(), 0n, 1n, 5n) == True{} : Bool}:
  {==}

def six_never_was() -> {L.was(story(), 0n, 1n, 6n) == False{} : Bool}:
  {==}

def six_is_floor_2() -> {L.was(story(), 0n, 2n, 6n) == True{} : Bool}:
  {==}

def and_five_never_was() -> {L.was(story(), 0n, 2n, 5n) == False{} : Bool}:
  {==}

def nor_side_1() -> {L.was(story(), 1n, 1n, 5n) == False{} : Bool}:
  {==}

def crowd() -> List<&2, M.Thing>:
  [M.Thing{0n, 1n, 5n, 0n}, M.Thing{0n, 2n, 6n, 0n}, M.Thing{0n, 1n, 5n, 4n}, M.Thing{0n, 1n, 7n, 0n}]

def is_there() -> {L.there(crowd(), 0n, 2n, 6n) == True{} : Bool}:
  {==}

def two_things_with_one_number() -> {L.there(crowd(), 0n, 1n, 7n) == True{} : Bool}:
  {==}

def not_that_one() -> {L.there(crowd(), 0n, 2n, 5n) == False{} : Bool}:
  {==}

def not_that_number() -> {L.there(crowd(), 0n, 3n, 6n) == False{} : Bool}:
  {==}

def not_that_kind() -> {L.there(crowd(), 1n, 2n, 6n) == False{} : Bool}:
  {==}

def twice() -> {L.times(crowd(), 0n, 1n, 5n) == 2n : Nat}:
  {==}

def once() -> {L.times(crowd(), 0n, 1n, 7n) == 1n : Nat}:
  {==}

def never_with_that_number() -> {L.times(crowd(), 0n, 2n, 5n) == 0n : Nat}:
  {==}

# 5 was asked for once. 6 was asked for twice, once with each number, and got the second.
def asked_for_5() -> {L.asked(story(), 0n, 1n, 5n) == 1n : Nat}:
  {==}

def asked_for_6_as_1() -> {L.asked(story(), 0n, 1n, 6n) == 1n : Nat}:
  {==}

def asked_for_6_as_2() -> {L.asked(story(), 0n, 2n, 6n) == 1n : Nat}:
  {==}

def never_asked_for_5_as_2() -> {L.asked(story(), 0n, 2n, 5n) == 0n : Nat}:
  {==}

def asked_in_a_change() -> {L.asked.in([M.Add{0n, 1n, 5n, 0n}, M.Remove{0n, 1n}, M.Add{0n, 1n, 6n, 0n}, M.Add{0n, 1n, 5n, 3n}], 0n, 1n, 5n) == 2n : Nat}:
  {==}

def one_and_none() -> {[L.one_if(True{}), L.one_if(False{})] == [1n, 0n] : List<&2, Nat>}:
  {==}

# After 1 was used, two new floors get 2 and 3.
def the_next_two() -> {L.offered(after([new(1n, 5n), M.Undo{}]), [L.New{6n, 0n}, L.New{7n, 4n}], 0n) == [M.Thing{0n, 2n, 6n, 0n}, M.Thing{0n, 3n, 7n, 4n}] : List<&2, M.Thing>}:
  {==}

def from_8_on() -> {L.numbered([L.New{6n, 0n}, L.New{7n, 4n}], 1n, 8n) == [M.Thing{1n, 8n, 6n, 0n}, M.Thing{1n, 9n, 7n, 4n}] : List<&2, M.Thing>}:
  {==}

def the_change_that_adds() -> {L.add([M.Thing{0n, 2n, 6n, 0n}, M.Thing{0n, 3n, 7n, 4n}]) == [M.Add{0n, 2n, 6n, 0n}, M.Add{0n, 3n, 7n, 4n}] : List<&2, M.Edit>}:
  {==}

# 7. The laws themselves, applied to that story.

# Law 1. 5 was floor 1 before it was removed, as the first {==} shows. So whatever else was ever
# floor 1 is 5.
def only_five(+other: Nat, too: {L.was(story(), 0n, 1n, other) == True{} : Bool}) -> {5n == other : Nat}:
  L.a_number_is_never_given_twice(story(), 0n, 1n, 5n, other, {==}, too)

# And something was: 5 itself. So both premises can hold.
def five_itself() -> {5n == 5n : Nat}:
  only_five(5n, {==})

# Law 2. Two new floors come after floor 2, which stays where it was moved.
def two_more() -> Has([new(1n, 5n), new(1n, 6n), remove(1n), new(2n, 6n), M.Undo{}, M.Redo{}, M.Reopen{}, move(2n, 3n),
    M.Change{[M.Add{0n, 3n, 7n, 0n}, M.Add{0n, 4n, 8n, 1n}]}], [M.Thing{0n, 2n, 6n, 3n}, M.Thing{0n, 3n, 7n, 0n}, M.Thing{0n, 4n, 8n, 1n}]):
  L.the_next_numbers_work(story(), [L.New{7n, 0n}, L.New{8n, 1n}], 0n)

# Law 3. 6 was asked for as floor 2 once, so it is there once at most.
def at_most_once() -> {Nat.is_le(L.times(M.on(M.run(story())), 0n, 2n, 6n), 1n) == True{} : Bool}:
  L.a_thing_keeps_its_number(story(), 0n, 2n, 6n)

# And nothing ever asked for 6 as floor 3, so 6 isn't that.
def not_as_floor_3() -> {Nat.is_le(L.times(M.on(M.run(story())), 0n, 3n, 6n), 0n) == True{} : Bool}:
  L.a_thing_keeps_its_number(story(), 0n, 3n, 6n)

# 8. A project file from elsewhere has floor 2 and side 1, and says that floors up to 5 were used.
# One history of a new map gives the same, with 6 as the next floor.
def a_file() -> {M.on(M.run(W.file([M.Thing{0n, 2n, 5n, 0n}, M.Thing{1n, 1n, 6n, 0n}], [M.Number{0n, 5n}, M.Number{1n, 1n}]))) ==
      [M.Thing{0n, 2n, 5n, 0n}, M.Thing{1n, 1n, 6n, 0n}] : List<&2, M.Thing>} &
    {M.next(M.run(W.file([M.Thing{0n, 2n, 5n, 0n}, M.Thing{1n, 1n, 6n, 0n}], [M.Number{0n, 5n}, M.Number{1n, 1n}])), 0n) == 6n : Nat}:
  W.any_file([M.Thing{0n, 2n, 5n, 0n}, M.Thing{1n, 1n, 6n, 0n}], [M.Number{0n, 5n}, M.Number{1n, 1n}], 0n, {==}, {==})
