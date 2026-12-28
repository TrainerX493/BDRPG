import Base
import ./subject.bend as M

# What the law means. It uses what the user did and what each map holds, and never a version
# number, a drag or a question as the model remembers them. A history has the latest step first,
# and `step <> before` is one more step after `before`.

# What the user has of a map: what is on it, and what each Undo and each Redo would bring back,
# nearest first.
type Row is Data:
  Row{now: Nat, undos: List<&2, Nat>, redos: List<&2, Nat>}

def contents(versions: List<&2, M.Version>) -> List<&2, Nat>:
  match versions:
    case Nil{}:
      Nil{}
    case Con{M.Version{_, content}, rest}:
      content <> contents(rest)

def row.of(map: Maybe<&2, M.Sheet>) -> Maybe<&2, Row>:
  match map:
    case None{}:
      None{}
    case Some{M.Sheet{M.Version{_, now}, past, future}}:
      Some{Row{now, contents(past), contents(future)}}

def maps(w: M.World) -> List<&2, M.Sheet>:
  match w:
    case M.World{maps, _, _, _}:
      maps

# None for a map that the project doesn't have.
def row(start: List<&2, Nat>, history: List<&2, M.Step>, map: Nat) -> Maybe<&2, Row>:
  row.of(M.at(M.Sheet, maps(M.run(start, history)), map))

# What a map holds when the project is opened: what the project has there, with nothing to undo or
# redo.
def opened(start: List<&2, Nat>, map: Nat) -> Maybe<&2, Row>:
  match start map:
    case Nil{} _:
      None{}
    case Con{content, _} 0n:
      Some{Row{content, Nil{}, Nil{}}}
    case Con{_, rest} 1n+map:
      opened(rest, map)

def now(row: Maybe<&2, Row>) -> Maybe<&2, Nat>:
  match row:
    case None{}:
      None{}
    case Some{Row{now, _, _}}:
      Some{now}

# The map on the screen: the last one that the user opened, of those that the project has.
def has(start: List<&2, Nat>, map: Nat) -> Bool:
  match start map:
    case Nil{} _:
      False{}
    case Con{_, _} 0n:
      True{}
    case Con{_, rest} 1n+map:
      has(rest, map)

def open(+start: List<&2, Nat>, history: List<&2, M.Step>) -> Nat:
  match history:
    case Nil{}:
      0n
    case Con{M.Open{+map}, before}:
      Bool.pick(Nat, has(start, map), map, open(start, before))
    case Con{_, before}:
      open(start, before)

# Whether a drag goes on. It ends with the button, with Escape, and with anything else that the
# user does, except a Yes and opening a map that is open already or isn't there.
def dragging(+start: List<&2, Nat>, history: List<&2, M.Step>) -> Bool:
  match history:
    case Nil{}:
      False{}
    case Con{M.Grab{}, _}:
      True{}
    case Con{M.Yes{}, before}:
      dragging(start, before)
    case Con{M.Open{+map}, +before}:
      Bool.and(Nat.is_eq(open(start, M.Open{map} <> before), open(start, before)), dragging(start, before))
    case Con{_, _}:
      False{}

# The question on the screen: what a Yes would give, and everything before it came up.
type Asked is Data:
  Asked{result: Maybe<&2, Nat>, before: List<&2, M.Step>}

def question(history: List<&2, M.Step>) -> Maybe<&2, Asked>:
  match history:
    case Nil{}:
      None{}
    case Con{M.Ask{result}, before}:
      Some{Asked{result, before}}
    case Con{M.Grab{}, _}:
      None{}
    case Con{M.Yes{}, _}:
      None{}
    case Con{M.Cancel{}, _}:
      None{}
    case Con{_, before}:
      question(before)

# What each thing does to the map that it is for.

def up_to(items: List<&2, Nat>, n: Nat) -> List<&2, Nat>:
  match items n:
    case Nil{} _:
      Nil{}
    case Con{_, _} 0n:
      Nil{}
    case Con{item, rest} 1n+n:
      item <> up_to(rest, n)

# A change is one step for Undo, of which there are at most 50, and nothing is left to redo. One
# that is refused, or that gives what is there already, leaves everything.
def edited.if(same: Bool, new: Nat, now: Nat, undos: List<&2, Nat>, redos: List<&2, Nat>) -> Row:
  match same:
    case True{}:
      Row{now, undos, redos}
    case False{}:
      Row{new, up_to(now <> undos, 50n), Nil{}}

def edited(result: Maybe<&2, Nat>, row: Maybe<&2, Row>) -> Maybe<&2, Row>:
  match result row:
    case None{} row:
      row
    case Some{_} None{}:
      None{}
    case Some{+new} Some{Row{+now, undos, redos}}:
      Some{edited.if(Nat.is_eq(new, now), new, now, undos, redos)}

def undone(row: Maybe<&2, Row>) -> Maybe<&2, Row>:
  match row:
    case Some{Row{now, Con{older, undos}, redos}}:
      Some{Row{older, undos, now <> redos}}
    case row:
      row

def redone(row: Maybe<&2, Row>) -> Maybe<&2, Row>:
  match row:
    case Some{Row{now, undos, Con{newer, redos}}}:
      Some{Row{newer, now <> undos, redos}}
    case row:
      row

# THE LAW.

# After this step, the map is as it says here.
def Becomes(-start: List<&2, Nat>, -history: List<&2, M.Step>, -step: M.Step, -map: Nat, -new: Maybe<&2, Row>) -> Type:
  {row(start, step <> history, map) == new : Maybe<&2, Row>}

def Same(-start: List<&2, Nat>, -history: List<&2, M.Step>, -step: M.Step, -map: Nat) -> Type:
  Becomes(start, history, step, map, row(start, history, map))

# Nothing has changed this map since the question came up: every step since then left it as it was.
def Untouched(history: List<&2, M.Step>, -start: List<&2, Nat>, -map: Nat) -> Type:
  match history:
    case Nil{}:
      Unit
    case Con{M.Ask{_}, _}:
      Unit
    case Con{+step, +before}:
      Pair(Same(start, before, step, map), Untouched(before, start, map))

# A Yes either changes nothing, or it was about this map, the map holds exactly what it held when
# the question came up, and it becomes what the question promised. If the question was about this
# map and nothing has changed the map since, it does become that. Without a question a Yes changes
# nothing.
def Answers(asked: Maybe<&2, Asked>, -start: List<&2, Nat>, +history: List<&2, M.Step>, -map: Nat) -> Type:
  match asked:
    case None{}:
      Same(start, history, M.Yes{}, map)
    case Some{Asked{result, +before}}:
      Pair(
        Or(Same(start, history, M.Yes{}, map),
          Pair({open(start, before) == map : Nat},
            Pair({now(row(start, history, map)) == now(row(start, before, map)) : Maybe<&2, Nat>},
              Becomes(start, history, M.Yes{}, map, edited(result, row(start, history, map)))))),
        {open(start, before) == map : Nat} -> Untouched(history, start, map) ->
          Becomes(start, history, M.Yes{}, map, edited(result, row(start, history, map))))

# What a step does to the map on the screen.
def Does(step: M.Step, -start: List<&2, Nat>, +history: List<&2, M.Step>, -map: Nat) -> Type:
  match step:
    case M.Edit{result}:
      Becomes(start, history, M.Edit{result}, map, edited(result, row(start, history, map)))
    case M.Release{result}:
      Becomes(start, history, M.Release{result}, map,
        Bool.pick(Maybe<&2, Row>, dragging(start, history), edited(result, row(start, history, map)), row(start, history, map)))
    case M.Yes{}:
      Answers(question(history), start, history, map)
    case M.Undo{}:
      Becomes(start, history, M.Undo{}, map,
        Bool.pick(Maybe<&2, Row>, dragging(start, history), row(start, history, map), undone(row(start, history, map))))
    case M.Redo{}:
      Becomes(start, history, M.Redo{}, map,
        Bool.pick(Maybe<&2, Row>, dragging(start, history), row(start, history, map), redone(row(start, history, map))))
    case step:
      Same(start, history, step, map)

def Choice(b: Bool, yes: Type, no: Type) -> Type:
  match b:
    case True{}:
      yes
    case False{}:
      no

def Follows(+start: List<&2, Nat>, +history: List<&2, M.Step>, +step: M.Step, +map: Nat) -> Type:
  Choice(Nat.is_eq(map, open(start, history)), Does(step, start, history, map), Same(start, history, step, map))

# What a map holds after `history`: at first what it was opened with, and then what the latest step
# makes of it.
def Keeps(+start: List<&2, Nat>, history: List<&2, M.Step>, +map: Nat) -> Type:
  match history:
    case Nil{}:
      {row(start, Nil{}, map) == opened(start, map) : Maybe<&2, Row>}
    case Con{+step, +before}:
      Follows(start, before, step, map)

# For every project, after everything that the user may have done, on every map.
law every_map_keeps_its_own_work:
  for start: List<&2, Nat>
  for history: List<&2, M.Step>
  for map: Nat
  Keeps(start, history, map)
