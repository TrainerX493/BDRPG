import Base

# How one map numbers what is on it, one step at a time. A kind is floors, sides, portals, Custom
# Surfaces or anchors, and each kind has numbers of its own. What has no number, such as the Start or
# the wall height, can stand here as one more thing with a kind of its own.

# One thing on the map. `which` says which thing it is: whoever makes a thing chooses it, and
# nothing changes it afterwards. The game has no such mark. It is here so that the law can tell one
# thing from another. `state` stands for all the rest, such as where a floor is, whether a side is a
# wall or a door, and which floors a portal joins.
type Thing is Data:
  Thing{kind: Nat, number: Nat, which: Nat, state: Nat}

type Edit is Data:
  Add{kind: Nat, number: Nat, which: Nat, state: Nat}   # something new, with this number
  Set{kind: Nat, number: Nat, state: Nat}               # something moves or changes
  Remove{kind: Nat, number: Nat}

# What the user can do to the map.
type Step is Data:
  Change{edits: List<&2, Edit>}   # a stroke, a fill, a paste, a removal: all of its edits, or none
  Undo{}
  Redo{}
  Reopen{}                        # save the project, close it and open it again

type Number is Data:
  Number{kind: Nat, number: Nat}

# One state of the map: what is on it, oldest first, and every number that it ever gave out, in any
# order and maybe more than once. The game keeps only the highest one of each kind. Here too, only
# that one matters.
type Version is Data:
  Version{things: List<&2, Thing>, used: List<&2, Number>}

# The map, and what Undo and Redo can bring back. `past` and `future` have the nearest state first.
type Sheet is Data:
  Sheet{now: Version, past: List<&2, Version>, future: List<&2, Version>}

def is_it(k: Nat, n: Nat, +kind: Nat, +number: Nat) -> Bool:
  Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number))

def has(things: List<&2, Thing>, +kind: Nat, +number: Nat) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{Thing{k, n, _, _}, rest}:
      Bool.or(is_it(k, n, kind, number), has(rest, kind, number))

# Whether this number was given out, or a higher one of its kind.
def reached(used: List<&2, Number>, +kind: Nat, +number: Nat) -> Bool:
  match used:
    case Nil{}:
      False{}
    case Con{Number{k, n}, rest}:
      Bool.or(Bool.and(Nat.is_eq(k, kind), Nat.is_le(number, n)), reached(rest, kind, number))

def highest(used: List<&2, Number>, +kind: Nat) -> Nat:
  match used:
    case Nil{}:
      0n
    case Con{Number{k, n}, rest}:
      Nat.max(Bool.pick(Nat, Nat.is_eq(k, kind), n, 0n), highest(rest, kind))

# The number that the game offers for the next new thing of this kind.
def next(map: Sheet, +kind: Nat) -> Nat:
  match map:
    case Sheet{Version{_, used}, _, _}:
      1n+highest(used, kind)

def set(things: List<&2, Thing>, +kind: Nat, +number: Nat, +state: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Thing{+k, +n, which, old}, rest}:
      Thing{k, n, which, Bool.pick(Nat, is_it(k, n, kind, number), state, old)} <> set(rest, kind, number, state)

def without.if(it: Bool, thing: Thing, rest: List<&2, Thing>) -> List<&2, Thing>:
  match it:
    case True{}:
      rest
    case False{}:
      thing <> rest

def without(things: List<&2, Thing>, +kind: Nat, +number: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Thing{+k, +n, which, state}, rest}:
      without.if(is_it(k, n, kind, number), Thing{k, n, which, state}, without(rest, kind, number))

def only_if(ok: Bool, map: Version) -> Maybe<&2, Version>:
  match ok:
    case True{}:
      Some{map}
    case False{}:
      None{}

# Whether this change has given out this number already.
def claimed(claims: List<&2, Number>, +kind: Nat, +number: Nat) -> Bool:
  match claims:
    case Nil{}:
      False{}
    case Con{Number{k, n}, rest}:
      Bool.or(is_it(k, n, kind, number), claimed(rest, kind, number))

# A new number has to be higher than every number of its kind from before this change, and this
# change can't have given it out already. So the new numbers of one change may come in any order.
def one(edit: Edit, map: Version, claims: List<&2, Number>, before: List<&2, Number>) -> Maybe<&2, Version>:
  match edit map:
    case Add{+kind, +number, which, state} Version{+things, used}:
      only_if(
        Bool.and(Bool.not(has(things, kind, number)),
          Bool.and(Bool.not(reached(before, kind, number)), Bool.not(claimed(claims, kind, number)))),
        Version{List.append(&2, Thing, things, [Thing{kind, number, which, state}]), Number{kind, number} <> used})
    case Set{+kind, +number, state} Version{+things, used}:
      only_if(has(things, kind, number), Version{set(things, kind, number, state), used})
    case Remove{+kind, +number} Version{+things, used}:
      only_if(has(things, kind, number), Version{without(things, kind, number), used})

def claim(edit: Edit, claims: List<&2, Number>) -> List<&2, Number>:
  match edit:
    case Add{kind, number, _, _}:
      Number{kind, number} <> claims
    case _:
      claims

# The edits of one change in order. If one of them is refused, all of them are.
def all_of(edits: List<&2, Edit>, map: Maybe<&2, Version>, +claims: List<&2, Number>, +before: List<&2, Number>) -> Maybe<&2, Version>:
  match edits map:
    case _ None{}:
      None{}
    case Nil{} Some{map}:
      Some{map}
    case Con{+edit, rest} Some{map}:
      all_of(rest, one(edit, map, claims, before), claim(edit, claims), before)

def change(edits: List<&2, Edit>, map: Version) -> Maybe<&2, Version>:
  match map:
    case Version{things, +used}:
      all_of(edits, Some{Version{things, used}}, Nil{}, used)

def same_things(a: List<&2, Thing>, b: List<&2, Thing>) -> Bool:
  match a b:
    case Nil{} Nil{}:
      True{}
    case Con{Thing{k, n, w, s}, a} Con{Thing{+l, +m, x, t}, b}:
      Bool.and(is_it(k, n, l, m), Bool.and(Bool.and(Nat.is_eq(w, x), Nat.is_eq(s, t)), same_things(a, b)))
    case _ _:
      False{}

def same_numbers(a: List<&2, Number>, b: List<&2, Number>) -> Bool:
  match a b:
    case Nil{} Nil{}:
      True{}
    case Con{Number{k, n}, a} Con{Number{+l, +m}, b}:
      Bool.and(is_it(k, n, l, m), same_numbers(a, b))
    case _ _:
      False{}

def same(a: Version, b: Version) -> Bool:
  match a b:
    case Version{things, used} Version{others, numbers}:
      Bool.and(same_things(things, others), same_numbers(used, numbers))

# Undo goes back 50 steps at most.
def limit() -> Nat:
  50n

# A change is one step for Undo, and nothing is left to redo. One that is refused, or that gives
# what was there already, numbers given out included, is none.
def commit.if(nothing: Bool, new: Version, +now: Version, past: List<&2, Version>, future: List<&2, Version>) -> Sheet:
  match nothing:
    case True{}:
      Sheet{now, past, future}
    case False{}:
      Sheet{new, List.take(&2, Version, now <> past, limit()), Nil{}}

def commit(new: Maybe<&2, Version>, +now: Version, past: List<&2, Version>, future: List<&2, Version>) -> Sheet:
  match new:
    case None{}:
      Sheet{now, past, future}
    case Some{+new}:
      commit.if(same(new, now), new, now, past, future)

# What was on the map comes back. The numbers given out since then stay given out.
def restore(old: Version, now: Version) -> Version:
  match old now:
    case Version{things, used} Version{_, since}:
      Version{things, List.append(&2, Number, since, used)}

def undo(map: Sheet) -> Sheet:
  match map:
    case Sheet{+now, Con{older, past}, future}:
      Sheet{restore(older, now), past, now <> future}
    case map:
      map

def redo(map: Sheet) -> Sheet:
  match map:
    case Sheet{+now, past, Con{newer, future}}:
      Sheet{restore(newer, now), now <> past, future}
    case map:
      map

def step(map: Sheet, step: Step) -> Sheet:
  match map step:
    case Sheet{+now, past, future} Change{edits}:
      commit(change(edits, now), now, past, future)
    case map Undo{}:
      undo(map)
    case map Redo{}:
      redo(map)
    case Sheet{now, _, _} Reopen{}:
      Sheet{now, Nil{}, Nil{}}

# A new map, and everything that was done to it, latest first.
def run(history: List<&2, Step>) -> Sheet:
  match history:
    case Nil{}:
      Sheet{Version{Nil{}, Nil{}}, Nil{}, Nil{}}
    case Con{latest, before}:
      step(run(before), latest)

def on(map: Sheet) -> List<&2, Thing>:
  match map:
    case Sheet{Version{things, _}, _, _}:
      things
