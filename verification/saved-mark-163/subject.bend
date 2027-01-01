import Base

# How the editor knows when to show its unsaved mark, one step at a time. A plain number stands for
# a folder, for a map's name, and for everything on a map: floors, walls, portals, the Start, sizes.

# One map, as a project file has it. `used` counts the numbers that it gave to its floors, sides and
# so on. The file has that too, so that no number is given out again.
type Sheet is Data:
  Sheet{name: Nat, content: Nat, used: Nat}
  Gone{}                                      # the empty place of a deleted map

# What the user can do to a map. What a tool draws and what Undo brings back isn't worked out here.
# It can be anything.
type Act is Data:
  Open{}
  Change{content: Nat, numbers: Nat}   # a stroke, a fill, a setting: what is on the map after it,
                                       # and how many new numbers it used
  Undo{content: Nat}                   # Undo or Redo: what is on the map after it. The numbers
                                       # stay used
  Rename{name: Nat}
  Delete{}

type Step is Data:
  On{map: Nat, act: Act}
  Add{name: Nat}                       # a new, empty map
  Refused{}                            # anything that the editor refuses to do
  Save{works: Bool}                    # into the project's folder
  SaveAs{folder: Nat, works: Bool}     # into this folder, which is then the project's

# A project is a list of maps. A map's number is its place there, from 0. A new map comes last, and
# a deleted one leaves its place empty. So the list also says which map numbers were used.

# What the editor remembers: the project's maps, a copy of them from the last save, the numbers of
# the maps that aren't as in the copy, and whether a map was added, renamed or deleted since.
type Editor is Data:
  Editor{maps: List<&2, Sheet>, saved: List<&2, Sheet>, unsaved: List<&2, Nat>, maps_changed: Bool}

# A project file in a folder.
type Written is Data:
  Written{folder: Nat, maps: List<&2, Sheet>}

# The editor, the project's folder, and every file that was written, latest first.
type World is Data:
  World{editor: Editor, folder: Nat, disk: List<&2, Written>}

def sheet(maps: List<&2, Sheet>, map: Nat) -> Sheet:
  Maybe.default(&2, Sheet, List.get(&2, Sheet, maps, map), Gone{})

# Whether two maps have the same on them. Their names don't count.
def same(a: Sheet, b: Sheet) -> Bool:
  match a b:
    case Sheet{_, content, used} Sheet{_, was, had}:
      Bool.and(Nat.is_eq(content, was), Nat.is_eq(used, had))
    case _ _:
      False{}

def without(numbers: List<&2, Nat>, +map: Nat) -> List<&2, Nat>:
  match numbers:
    case Nil{}:
      Nil{}
    case Con{+first, +rest}:
      +kept = without(rest, map)
      Bool.pick(List<&2, Nat>, Nat.is_eq(first, map), kept, first <> kept)

# Compares a map with its copy. The editor does this with the map on the screen.
def compare(editor: Editor, +map: Nat) -> Editor:
  match editor:
    case Editor{+maps, +saved, +unsaved, maps_changed}:
      Editor{maps, saved, Bool.pick(List<&2, Nat>, same(sheet(maps, map), sheet(saved, map)),
        without(unsaved, map), map <> unsaved), maps_changed}

def put(editor: Editor, map: Nat, new: Sheet) -> Editor:
  match editor:
    case Editor{maps, saved, unsaved, maps_changed}:
      Editor{List.set(&2, Sheet, maps, map, new), saved, unsaved, maps_changed}

def note(editor: Editor, new: Bool) -> Editor:
  match editor:
    case Editor{maps, saved, unsaved, maps_changed}:
      Editor{maps, saved, unsaved, Bool.or(new, maps_changed)}

# `now` is the map as it was. Nothing happens to one that isn't there.
def act(what: Act, now: Sheet, editor: Editor, +map: Nat) -> Editor:
  match what now:
    case Open{} Sheet{_, _, _}:
      compare(editor, map)
    case Change{content, numbers} Sheet{name, _, used}:
      compare(put(editor, map, Sheet{name, content, Nat.add(numbers, used)}), map)
    case Undo{content} Sheet{name, _, used}:
      compare(put(editor, map, Sheet{name, content, used}), map)
    case Rename{+name} Sheet{old, content, used}:
      note(put(editor, map, Sheet{name, content, used}), Nat.is_ne(name, old))
    case Delete{} Sheet{_, _, _}:
      note(put(editor, map, Gone{}), True{})
    case _ _:
      editor

def on(editor: Editor, +map: Nat, what: Act) -> Editor:
  match editor:
    case Editor{+maps, saved, unsaved, maps_changed}:
      act(what, sheet(maps, map), Editor{maps, saved, unsaved, maps_changed}, map)

def add(editor: Editor, name: Nat) -> Editor:
  match editor:
    case Editor{maps, saved, unsaved, _}:
      Editor{List.append(&2, Sheet, maps, [Sheet{name, 0n, 0n}]), saved, unsaved, True{}}

# Writes the whole project into this folder. Then nothing is unsaved.
def save(editor: Editor, +folder: Nat, disk: List<&2, Written>) -> World:
  match editor:
    case Editor{+maps, _, _, _}:
      World{Editor{maps, maps, Nil{}, False{}}, folder, Written{folder, maps} <> disk}

def step(world: World, step: Step) -> World:
  match world step:
    case World{editor, folder, disk} On{map, what}:
      World{on(editor, map, what), folder, disk}
    case World{editor, folder, disk} Add{name}:
      World{add(editor, name), folder, disk}
    case World{editor, folder, disk} Save{True{}}:
      save(editor, folder, disk)
    case World{editor, _, disk} SaveAs{folder, True{}}:
      save(editor, folder, disk)
    case world _:
      world

# A project that was opened from this folder, or just made there, and then everything that the user
# did, latest first.
def run(+start: List<&2, Sheet>, +home: Nat, history: List<&2, Step>) -> World:
  match history:
    case Nil{}:
      World{Editor{start, start, Nil{}, False{}}, home, [Written{home, start}]}
    case Con{latest, before}:
      step(run(start, home, before), latest)

# Whether the editor shows its unsaved mark.
def mark(world: World) -> Bool:
  match world:
    case World{Editor{_, _, Nil{}, False{}}, _, _}:
      False{}
    case _:
      True{}

# What the project file in a folder has.
def file.in(disk: List<&2, Written>, +folder: Nat) -> Maybe<&2, List<&2, Sheet>>:
  match disk:
    case Nil{}:
      None{}
    case Con{Written{there, maps}, older}:
      Bool.pick(Maybe<&2, List<&2, Sheet>>, Nat.is_eq(there, folder), Some{maps}, file.in(older, folder))

def file(world: World, folder: Nat) -> Maybe<&2, List<&2, Sheet>>:
  match world:
    case World{_, _, disk}:
      file.in(disk, folder)
