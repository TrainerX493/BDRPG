import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F

# What one step does to the maps, whatever the world is.

# A step of the model either leaves every map, or does one of these to the open one.
type Effect is Data:
  Stays{}
  Made{result: Maybe<&2, Nat>}
  Turned{forwards: Bool}

def open_of(w: M.World) -> Nat:
  match w:
    case M.World{_, open, _, _}:
      open

def last_of(w: M.World) -> Nat:
  match w:
    case M.World{_, _, last, _}:
      last

def waiting_of(w: M.World) -> M.Waiting:
  match w:
    case M.World{_, _, _, waiting}:
      waiting

def is_drag(waiting: M.Waiting) -> Bool:
  match waiting:
    case M.Drag{}:
      True{}
    case _:
      False{}

# The state of map `map` in this world.
def sheet(w: M.World, map: Nat) -> Maybe<&2, M.Sheet>:
  M.at(M.Sheet, L.maps(w), map)

# Whether a Yes still finds the version that the question was about.
def finds(w: M.World, map: Nat, n: Nat) -> Bool:
  match w:
    case M.World{+maps, +open, _, _}:
      Bool.and(Nat.is_eq(map, open), Nat.is_eq(n, M.number(M.at(M.Sheet, maps, open))))

def answered(+w: M.World, waiting: M.Waiting) -> Effect:
  match waiting:
    case M.Question{map, n, result}:
      Bool.pick(Effect, finds(w, map, n), Made{result}, Stays{})
    case _:
      Stays{}

def effect(+w: M.World, step: M.Step) -> Effect:
  match step:
    case M.Edit{result}:
      Made{result}
    case M.Release{result}:
      Bool.pick(Effect, is_drag(waiting_of(w)), Made{result}, Stays{})
    case M.Yes{}:
      answered(w, waiting_of(w))
    case M.Undo{}:
      Bool.pick(Effect, is_drag(waiting_of(w)), Stays{}, Turned{False{}})
    case M.Redo{}:
      Bool.pick(Effect, is_drag(waiting_of(w)), Stays{}, Turned{True{}})
    case _:
      Stays{}

# The new state of the open map, if it gets one, and the number of the latest change then.
def made(map: Maybe<&2, M.Sheet>, last: Nat, effect: Effect) -> Maybe<&2, M.Sheet>:
  match effect:
    case Stays{}:
      None{}
    case Made{result}:
      M.change(map, result, 1n+last)
    case Turned{forwards}:
      M.turn(map, forwards)

# Only a change uses up a number.
def changed(map: Maybe<&2, M.Sheet>, last: Nat, effect: Effect) -> Maybe<&2, M.Sheet>:
  match effect:
    case Made{result}:
      M.change(map, result, 1n+last)
    case _:
      None{}

def last_after(map: Maybe<&2, M.Sheet>, +last: Nat, effect: Effect) -> Nat:
  M.used(changed(map, last, effect), last)

def put_if(maps: List<&2, M.Sheet>, open: Nat, new: Maybe<&2, M.Sheet>) -> List<&2, M.Sheet>:
  match new:
    case None{}:
      maps
    case Some{new}:
      M.put(M.Sheet, maps, open, new)

# That is all that a step does. First the pieces that the model's steps are made of.

def keep_maps(-maps: List<&2, M.Sheet>, -open: Nat, new: Maybe<&2, M.Sheet>, -last: Nat, -waiting: M.Waiting) ->
    {L.maps(M.keep(maps, open, new, last, waiting)) == put_if(maps, open, new) : List<&2, M.Sheet>}:
  match new:
    case None{}:
      {==}
    case Some{_}:
      {==}

def keep_last(-maps: List<&2, M.Sheet>, -open: Nat, new: Maybe<&2, M.Sheet>, -last: Nat, -waiting: M.Waiting) ->
    {last_of(M.keep(maps, open, new, last, waiting)) == last : Nat}:
  match new:
    case None{}:
      {==}
    case Some{_}:
      {==}

def keep_open(-maps: List<&2, M.Sheet>, -open: Nat, new: Maybe<&2, M.Sheet>, -last: Nat, -waiting: M.Waiting) ->
    {open_of(M.keep(maps, open, new, last, waiting)) == open : Nat}:
  match new:
    case None{}:
      {==}
    case Some{_}:
      {==}

def keep_waiting(-maps: List<&2, M.Sheet>, -open: Nat, new: Maybe<&2, M.Sheet>, -last: Nat, -waiting: M.Waiting) ->
    {waiting_of(M.keep(maps, open, new, last, waiting)) == waiting : M.Waiting}:
  match new:
    case None{}:
      {==}
    case Some{_}:
      {==}

def go_maps(same: Bool, there: Bool, -maps: List<&2, M.Sheet>, -open: Nat, -last: Nat, -waiting: M.Waiting, -map: Nat) ->
    {L.maps(M.go.if(same, there, maps, open, last, waiting, map)) == maps : List<&2, M.Sheet>}:
  match same there:
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}

def go_last(same: Bool, there: Bool, -maps: List<&2, M.Sheet>, -open: Nat, -last: Nat, -waiting: M.Waiting, -map: Nat) ->
    {last_of(M.go.if(same, there, maps, open, last, waiting, map)) == last : Nat}:
  match same there:
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}

def yes_maps(ok: Bool, +maps: List<&2, M.Sheet>, +open: Nat, +last: Nat, +result: Maybe<&2, Nat>) ->
    {L.maps(M.yes.if(ok, maps, open, last, result)) ==
      put_if(maps, open, made(M.at(M.Sheet, maps, open), last, Bool.pick(Effect, ok, Made{result}, Stays{}))) : List<&2, M.Sheet>}:
  match ok:
    case True{}:
      keep_maps(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last), M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.Nothing{})
    case False{}:
      {==}

def yes_last(ok: Bool, +maps: List<&2, M.Sheet>, +open: Nat, +last: Nat, +result: Maybe<&2, Nat>) ->
    {last_of(M.yes.if(ok, maps, open, last, result)) ==
      last_after(M.at(M.Sheet, maps, open), last, Bool.pick(Effect, ok, Made{result}, Stays{})) : Nat}:
  match ok:
    case True{}:
      keep_last(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last), M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.Nothing{})
    case False{}:
      {==}

# Now the maps after any step.
def step_maps(w: M.World, step: M.Step) ->
    {L.maps(M.step(w, step)) == put_if(L.maps(w), open_of(w), made(sheet(w, open_of(w)), last_of(w), effect(w, step))) : List<&2, M.Sheet>}:
  match w step:
    case M.World{+maps, +open, +last, +waiting} M.Open{+map}:
      go_maps(Nat.is_eq(map, open), M.is_some(M.Sheet, M.at(M.Sheet, maps, map)), maps, open, last, waiting, map)
    case M.World{+maps, +open, +last, +waiting} M.Edit{+result}:
      keep_maps(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last), M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.no_drag(waiting))
    case M.World{_, _, _, _} M.Grab{}:
      {==}
    case M.World{+maps, +open, +last, M.Drag{}} M.Release{+result}:
      keep_maps(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last), M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.Nothing{})
    case M.World{_, _, _, M.Nothing{}} M.Release{_}:
      {==}
    case M.World{_, _, _, M.Question{_, _, _}} M.Release{_}:
      {==}
    case M.World{_, _, _, _} M.Ask{_}:
      {==}
    case M.World{_, _, _, M.Nothing{}} M.Yes{}:
      {==}
    case M.World{_, _, _, M.Drag{}} M.Yes{}:
      {==}
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Yes{}:
      yes_maps(Bool.and(Nat.is_eq(map, open), Nat.is_eq(n, M.number(M.at(M.Sheet, maps, open)))), maps, open, last, result)
    case M.World{_, _, _, _} M.Cancel{}:
      {==}
    case M.World{_, _, _, M.Drag{}} M.Undo{}:
      {==}
    case M.World{+maps, +open, +last, M.Nothing{}} M.Undo{}:
      keep_maps(maps, open, M.turn(M.at(M.Sheet, maps, open), False{}), last, M.Nothing{})
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Undo{}:
      keep_maps(maps, open, M.turn(M.at(M.Sheet, maps, open), False{}), last, M.Question{map, n, result})
    case M.World{_, _, _, M.Drag{}} M.Redo{}:
      {==}
    case M.World{+maps, +open, +last, M.Nothing{}} M.Redo{}:
      keep_maps(maps, open, M.turn(M.at(M.Sheet, maps, open), True{}), last, M.Nothing{})
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Redo{}:
      keep_maps(maps, open, M.turn(M.at(M.Sheet, maps, open), True{}), last, M.Question{map, n, result})

# And the number of the latest change.
def step_last(w: M.World, step: M.Step) ->
    {last_of(M.step(w, step)) == last_after(sheet(w, open_of(w)), last_of(w), effect(w, step)) : Nat}:
  match w step:
    case M.World{+maps, +open, +last, +waiting} M.Open{+map}:
      go_last(Nat.is_eq(map, open), M.is_some(M.Sheet, M.at(M.Sheet, maps, map)), maps, open, last, waiting, map)
    case M.World{+maps, +open, +last, +waiting} M.Edit{+result}:
      keep_last(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last), M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.no_drag(waiting))
    case M.World{_, _, _, _} M.Grab{}:
      {==}
    case M.World{+maps, +open, +last, M.Drag{}} M.Release{+result}:
      keep_last(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last), M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.Nothing{})
    case M.World{_, _, _, M.Nothing{}} M.Release{_}:
      {==}
    case M.World{_, _, _, M.Question{_, _, _}} M.Release{_}:
      {==}
    case M.World{_, _, _, _} M.Ask{_}:
      {==}
    case M.World{_, _, _, M.Nothing{}} M.Yes{}:
      {==}
    case M.World{_, _, _, M.Drag{}} M.Yes{}:
      {==}
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Yes{}:
      yes_last(Bool.and(Nat.is_eq(map, open), Nat.is_eq(n, M.number(M.at(M.Sheet, maps, open)))), maps, open, last, result)
    case M.World{_, _, _, _} M.Cancel{}:
      {==}
    case M.World{_, _, _, M.Drag{}} M.Undo{}:
      {==}
    case M.World{+maps, +open, +last, M.Nothing{}} M.Undo{}:
      keep_last(maps, open, M.turn(M.at(M.Sheet, maps, open), False{}), last, M.Nothing{})
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Undo{}:
      keep_last(maps, open, M.turn(M.at(M.Sheet, maps, open), False{}), last, M.Question{map, n, result})
    case M.World{_, _, _, M.Drag{}} M.Redo{}:
      {==}
    case M.World{+maps, +open, +last, M.Nothing{}} M.Redo{}:
      keep_last(maps, open, M.turn(M.at(M.Sheet, maps, open), True{}), last, M.Nothing{})
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Redo{}:
      keep_last(maps, open, M.turn(M.at(M.Sheet, maps, open), True{}), last, M.Question{map, n, result})
