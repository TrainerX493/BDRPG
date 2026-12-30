import Base
import ./subject.bend as M

# What the laws mean. They use what the user did, what was on the map and the numbers that the game
# offers, and never the numbers that the model remembers. A history has the latest step first, and
# `step <> before` is one more step after `before`.

# LAW 1.

def there(things: List<&2, M.Thing>, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{M.Thing{k, n, w, _}, rest}:
      Bool.or(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which)), there(rest, kind, number, which))

# Whether this very thing had this number on the map, now or at any moment since the map was new.
def was(history: List<&2, M.Step>, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  match history:
    case Nil{}:
      there(M.on(M.run(Nil{})), kind, number, which)
    case Con{+step, +before}:
      Bool.or(there(M.on(M.run(step <> before)), kind, number, which), was(before, kind, number, which))

# Whatever was done to the map: when `one` had this number on it and `other` had it too, together or
# at different moments, they are the same thing.
law a_number_is_never_given_twice:
  for history: List<&2, M.Step>
  for kind: Nat
  for number: Nat
  for one: Nat
  for other: Nat
  for first: {was(history, kind, number, one) == True{} : Bool}
  for second: {was(history, kind, number, other) == True{} : Bool}
  {one == other : Nat}

# LAW 2. Without it, an editor that never adds anything would pass.

# What a tool wants to put on the map.
type New is Data:
  New{which: Nat, state: Nat}

# These things with this number and the ones after it.
def numbered(new: List<&2, New>, +kind: Nat, +number: Nat) -> List<&2, M.Thing>:
  match new:
    case Nil{}:
      Nil{}
    case Con{New{which, state}, rest}:
      M.Thing{kind, number, which, state} <> numbered(rest, kind, 1n+number)

def add(things: List<&2, M.Thing>) -> List<&2, M.Edit>:
  match things:
    case Nil{}:
      Nil{}
    case Con{M.Thing{kind, number, which, state}, rest}:
      M.Add{kind, number, which, state} <> add(rest)

# With the number that the game offers after `history`, and the ones after it.
def offered(history: List<&2, M.Step>, new: List<&2, New>, +kind: Nat) -> List<&2, M.Thing>:
  numbered(new, kind, M.next(M.run(history), kind))

# Whatever was done to the map: a change that only adds new things of one kind, with the numbers
# that the game offers, goes through. All of them are on the map, and so is everything that was there
# before.
law the_next_numbers_work:
  for history: List<&2, M.Step>
  for new: List<&2, New>
  for kind: Nat
  {M.on(M.run(M.Change{add(offered(history, new, kind))} <> history)) ==
    List.append(&2, M.Thing, M.on(M.run(history)), offered(history, new, kind)) : List<&2, M.Thing>}

# LAW 3. Without it, a wall could move and leave another one behind with the same number, and Undo or
# opening could give everything new numbers.

def one_if(b: Bool) -> Nat:
  match b:
    case True{}:
      1n
    case False{}:
      0n

# How often this very thing is on the map with this number.
def times(things: List<&2, M.Thing>, +kind: Nat, +number: Nat, +which: Nat) -> Nat:
  match things:
    case Nil{}:
      0n
    case Con{M.Thing{k, n, w, _}, rest}:
      Nat.add(one_if(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which))), times(rest, kind, number, which))

# How often a change wanted to put this very thing on the map, with this number.
def asked.in(edits: List<&2, M.Edit>, +kind: Nat, +number: Nat, +which: Nat) -> Nat:
  match edits:
    case Nil{}:
      0n
    case Con{M.Add{k, n, w, _}, rest}:
      Nat.add(one_if(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which))), asked.in(rest, kind, number, which))
    case Con{_, rest}:
      asked.in(rest, kind, number, which)

def asked(history: List<&2, M.Step>, +kind: Nat, +number: Nat, +which: Nat) -> Nat:
  match history:
    case Nil{}:
      0n
    case Con{M.Change{edits}, before}:
      Nat.add(asked.in(edits, kind, number, which), asked(before, kind, number, which))
    case Con{_, before}:
      asked(before, kind, number, which)

# Whatever was done to the map: a thing is on it only with a number that a change wanted for it, and
# no more often than changes wanted that. What a refused change wanted counts too.
law a_thing_keeps_its_number:
  for history: List<&2, M.Step>
  for kind: Nat
  for number: Nat
  for which: Nat
  {Nat.is_le(times(M.on(M.run(history)), kind, number, which), asked(history, kind, number, which)) == True{} : Bool}
