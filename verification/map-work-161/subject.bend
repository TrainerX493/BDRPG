import Base

# How the editor changes the maps of a project, one input at a time. Maps are numbered from 0. A
# plain number stands for everything on a map: floors, walls, doors, portals, the Start, sizes.

# What the user can do. A change comes with what the map would be after it, or None when the game
# refuses it. What a tool draws isn't modelled: the result can be any map at all.
type Step is Data:
  Open{map: Nat}
  Edit{result: Maybe<&2, Nat>}      # happens at once: a fill, a paste, a setting, Apply in a dialog
  Grab{}                            # a drag begins
  Release{result: Maybe<&2, Nat>}   # the drag ends, and this is what it drew
  Ask{result: Maybe<&2, Nat>}       # "Delete more than the selection?", and what a Yes would give
  Yes{}
  Cancel{}                          # Escape or No: ends the drag or closes the question
  Undo{}
  Redo{}

# One state of a map. No two changes in a project get the same number.
type Version is Data:
  Version{number: Nat, content: Nat}

# One map and what Undo and Redo can bring back. `past` and `future` have the nearest version first.
type Sheet is Data:
  Sheet{now: Version, past: List<&2, Version>, future: List<&2, Version>}

# A question remembers the map and the version that it was about.
type Waiting is Data:
  Nothing{}
  Drag{}
  Question{map: Nat, number: Nat, result: Maybe<&2, Nat>}

# `last` is the number of the latest change in any map.
type World is Data:
  World{maps: List<&2, Sheet>, open: Nat, last: Nat, waiting: Waiting}

def at(-A: Data, items: List<&2, A>, i: Nat) -> Maybe<&2, A>:
  match items i:
    case Nil{} _:
      None{}
    case Con{first, _} 0n:
      Some{first}
    case Con{_, rest} 1n+i:
      at(A, rest, i)

def put(-A: Data, items: List<&2, A>, i: Nat, new: A) -> List<&2, A>:
  match items i:
    case Nil{} _:
      Nil{}
    case Con{_, rest} 0n:
      new <> rest
    case Con{first, rest} 1n+i:
      first <> put(A, rest, i, new)

def first(-A: Data, items: List<&2, A>, n: Nat) -> List<&2, A>:
  match items n:
    case Nil{} _:
      Nil{}
    case Con{_, _} 0n:
      Nil{}
    case Con{item, rest} 1n+n:
      item <> first(A, rest, n)

def is_some(-A: Data, value: Maybe<&2, A>) -> Bool:
  match value:
    case None{}:
      False{}
    case Some{_}:
      True{}

# Undo goes back 50 steps at most.
def limit() -> Nat:
  50n

# What a step makes of the open map. None when nothing changes, and then no number is used up.
def commit.if(same: Bool, now: Version, past: List<&2, Version>, new: Version) -> Maybe<&2, Sheet>:
  match same:
    case True{}:
      None{}
    case False{}:
      Some{Sheet{new, first(Version, now <> past, limit()), Nil{}}}

def commit(map: Sheet, result: Maybe<&2, Nat>, number: Nat) -> Maybe<&2, Sheet>:
  match map result:
    case _ None{}:
      None{}
    case Sheet{Version{n, +old}, past, _} Some{+new}:
      commit.if(Nat.is_eq(new, old), Version{n, old}, past, Version{number, new})

def back(map: Sheet) -> Maybe<&2, Sheet>:
  match map:
    case Sheet{_, Nil{}, _}:
      None{}
    case Sheet{now, Con{older, past}, future}:
      Some{Sheet{older, past, now <> future}}

def forward(map: Sheet) -> Maybe<&2, Sheet>:
  match map:
    case Sheet{_, _, Nil{}}:
      None{}
    case Sheet{now, past, Con{newer, future}}:
      Some{Sheet{newer, now <> past, future}}

def number(map: Maybe<&2, Sheet>) -> Nat:
  match map:
    case None{}:
      0n
    case Some{Sheet{Version{n, _}, _, _}}:
      n

# The world with this new state of the open map, if there is one.
def keep(maps: List<&2, Sheet>, +open: Nat, new: Maybe<&2, Sheet>, last: Nat, waiting: Waiting) -> World:
  match new:
    case None{}:
      World{maps, open, last, waiting}
    case Some{map}:
      World{put(Sheet, maps, open, map), open, last, waiting}

def change(map: Maybe<&2, Sheet>, result: Maybe<&2, Nat>, number: Nat) -> Maybe<&2, Sheet>:
  match map:
    case None{}:
      None{}
    case Some{map}:
      commit(map, result, number)

# Only a change uses up a number.
def used(new: Maybe<&2, Sheet>, +last: Nat) -> Nat:
  match new:
    case None{}:
      last
    case Some{_}:
      1n+last

def edit(+maps: List<&2, Sheet>, +open: Nat, result: Maybe<&2, Nat>, +last: Nat, waiting: Waiting) -> World:
  +new = change(at(Sheet, maps, open), result, 1n+last)
  keep(maps, open, new, used(new, last), waiting)

# Anything else that the user does ends a drag, except a Yes and opening a map that is open already
# or isn't there. A question stays until it's answered or closed, or until a new drag.
def no_drag(waiting: Waiting) -> Waiting:
  match waiting:
    case Drag{}:
      Nothing{}
    case waiting:
      waiting

def turn(map: Maybe<&2, Sheet>, forwards: Bool) -> Maybe<&2, Sheet>:
  match map forwards:
    case None{} _:
      None{}
    case Some{map} True{}:
      forward(map)
    case Some{map} False{}:
      back(map)

# Undo and Redo during a drag only end the drag.
def undo(+maps: List<&2, Sheet>, +open: Nat, +last: Nat, waiting: Waiting, forwards: Bool) -> World:
  match waiting:
    case Drag{}:
      World{maps, open, last, Nothing{}}
    case waiting:
      keep(maps, open, turn(at(Sheet, maps, open), forwards), last, waiting)

# Only for a map that is there. Opening the open map changes nothing.
def go.if(same: Bool, there: Bool, maps: List<&2, Sheet>, open: Nat, last: Nat, waiting: Waiting, map: Nat) -> World:
  match same there:
    case False{} True{}:
      World{maps, map, last, no_drag(waiting)}
    case _ _:
      World{maps, open, last, waiting}

def go(+maps: List<&2, Sheet>, +open: Nat, last: Nat, waiting: Waiting, +map: Nat) -> World:
  go.if(Nat.is_eq(map, open), is_some(Sheet, at(Sheet, maps, map)), maps, open, last, waiting, map)

def release(+maps: List<&2, Sheet>, +open: Nat, +last: Nat, waiting: Waiting, result: Maybe<&2, Nat>) -> World:
  match waiting:
    case Drag{}:
      edit(maps, open, result, last, Nothing{})
    case waiting:
      World{maps, open, last, waiting}

# Only if the same version of the same map is open as when the question came up.
def yes.if(ok: Bool, +maps: List<&2, Sheet>, +open: Nat, +last: Nat, result: Maybe<&2, Nat>) -> World:
  match ok:
    case True{}:
      edit(maps, open, result, last, Nothing{})
    case False{}:
      World{maps, open, last, Nothing{}}

def yes(+maps: List<&2, Sheet>, +open: Nat, +last: Nat, waiting: Waiting) -> World:
  match waiting:
    case Question{map, n, result}:
      yes.if(Bool.and(Nat.is_eq(map, open), Nat.is_eq(n, number(at(Sheet, maps, open)))), maps, open, last, result)
    case waiting:
      World{maps, open, last, waiting}

def step(w: World, step: Step) -> World:
  match w step:
    case World{+maps, +open, +last, +waiting} Open{+map}:
      go(maps, open, last, waiting, map)
    case World{+maps, +open, +last, +waiting} Edit{result}:
      edit(maps, open, result, last, no_drag(waiting))
    case World{+maps, +open, +last, +waiting} Grab{}:
      World{maps, open, last, Drag{}}
    case World{+maps, +open, +last, +waiting} Release{result}:
      release(maps, open, last, waiting, result)
    case World{+maps, +open, +last, +waiting} Ask{result}:
      World{maps, open, last, Question{open, number(at(Sheet, maps, open)), result}}
    case World{+maps, +open, +last, +waiting} Yes{}:
      yes(maps, open, last, waiting)
    case World{+maps, +open, +last, +waiting} Cancel{}:
      World{maps, open, last, Nothing{}}
    case World{+maps, +open, +last, +waiting} Undo{}:
      undo(maps, open, last, waiting, False{})
    case World{+maps, +open, +last, +waiting} Redo{}:
      undo(maps, open, last, waiting, True{})

# A project as it was opened: what is on each map, and map 0 on the screen.
def fresh(start: List<&2, Nat>) -> List<&2, Sheet>:
  match start:
    case Nil{}:
      Nil{}
    case Con{content, rest}:
      Sheet{Version{0n, content}, Nil{}, Nil{}} <> fresh(rest)

# Everything the user did so far, latest first.
def run(start: List<&2, Nat>, history: List<&2, Step>) -> World:
  match history:
    case Nil{}:
      World{fresh(start), 0n, 0n, Nothing{}}
    case Con{latest, before}:
      step(run(start, before), latest)
