import Base
import ./subject.bend as M

# What the laws mean. They go by what the user did, by what the project's file has and by whether
# the mark is there, and never by what the editor remembers. A history has the latest step first,
# and `step <> before` is one more step after `before`.

# What this makes of a map.
def after(act: M.Act, map: M.Sheet) -> M.Sheet:
  match act map:
    case M.Change{content, numbers} M.Sheet{name, _, used}:
      M.Sheet{name, content, Nat.add(numbers, used)}
    case M.Undo{content} M.Sheet{name, _, used}:
      M.Sheet{name, content, used}
    case M.Rename{name} M.Sheet{_, content, used}:
      M.Sheet{name, content, used}
    case M.Delete{} _:
      M.Gone{}
    case _ map:
      map

# The same maps, but with this done to the one with this number.
def with(maps: List<&2, M.Sheet>, map: Nat, act: M.Act) -> List<&2, M.Sheet>:
  match maps map:
    case Nil{} _:
      Nil{}
    case Con{first, rest} 0n:
      after(act, first) <> rest
    case Con{first, rest} 1n+map:
      first <> with(rest, map, act)

# Everything in the project: what it had when it was opened, and what the user did since.
def project(start: List<&2, M.Sheet>, history: List<&2, M.Step>) -> List<&2, M.Sheet>:
  match history:
    case Nil{}:
      start
    case Con{M.On{map, act}, before}:
      with(project(start, before), map, act)
    case Con{M.Add{name}, before}:
      List.append(&2, M.Sheet, project(start, before), [M.Sheet{name, 0n, 0n}])
    case Con{_, before}:
      project(start, before)

# The project's folder: the last one that a Save As saved it to, or else the one it was opened from.
def folder(home: Nat, history: List<&2, M.Step>) -> Nat:
  match history:
    case Nil{}:
      home
    case Con{M.SaveAs{folder, True{}}, _}:
      folder
    case Con{_, before}:
      folder(home, before)

# LAW 1. Whatever the user did: when there is no mark, the project's file has everything in the
# project.
law no_mark_means_all_is_saved:
  for start: List<&2, M.Sheet>
  for home: Nat
  for history: List<&2, M.Step>
  for no_mark: {M.mark(M.run(start, home, history)) == False{} : Bool}
  {M.file(M.run(start, home, history), folder(home, history)) ==
    Some{project(start, history)} : Maybe<&2, List<&2, M.Sheet>>}

# LAW 2. Without it, an editor that always shows the mark would pass.

# Everything in the project at the last save that worked, or when it was opened.
def saved(start: List<&2, M.Sheet>, history: List<&2, M.Step>) -> List<&2, M.Sheet>:
  match history:
    case Nil{}:
      start
    case Con{M.Save{True{}}, before}:
      project(start, before)
    case Con{M.SaveAs{_, True{}}, before}:
      project(start, before)
    case Con{_, before}:
      saved(start, before)

# Whether the user renamed a map since then.
def renamed(history: List<&2, M.Step>) -> Bool:
  match history:
    case Nil{}:
      False{}
    case Con{M.Save{True{}}, _}:
      False{}
    case Con{M.SaveAs{_, True{}}, _}:
      False{}
    case Con{M.On{_, M.Rename{_}}, _}:
      True{}
    case Con{_, before}:
      renamed(before)

# Whatever the user did: when everything is as it was at the last save that worked, there is no
# mark, unless a map was renamed since.
law the_mark_goes_away_again:
  for start: List<&2, M.Sheet>
  for home: Nat
  for history: List<&2, M.Step>
  for as_saved: {project(start, history) == saved(start, history) : List<&2, M.Sheet>}
  for no_new_name: {renamed(history) == False{} : Bool}
  {M.mark(M.run(start, home, history)) == False{} : Bool}
