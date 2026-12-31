import Base
import ./subject.bend as M

# What the laws mean. They use what the user asked for and what was on the map, and never what the
# model keeps for Undo and Redo. A history has the latest step first, and `step <> before` is one
# more step after `before`.

# What is on the map after everything in `history`. `start` is the map as the project file has it.
def now(start: M.Version, history: List<&2, M.Step>) -> List<&2, M.Thing>:
  M.on_map(M.run(start, history))

# What is on the map after one more change.
def after(start: M.Version, history: List<&2, M.Step>, request: M.Request) -> List<&2, M.Thing>:
  now(start, M.Change{request} <> history)

# Whether exactly this thing is there: the same number, in the same place, and the same in everything.
def there(things: List<&2, M.Thing>, +thing: M.Thing) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{first, rest}:
      Bool.or(M.same(first, thing), there(rest, thing))

# WHAT A THING NEEDS

# Whether a floor with this number is there, wherever it is.
def floor(things: List<&2, M.Thing>, +number: Nat) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{M.Floor{n, _}, rest}:
      Bool.or(Nat.is_eq(n, number), floor(rest, number))
    case Con{_, rest}:
      floor(rest, number)

def floor_at(things: List<&2, M.Thing>, +place: M.Place) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{M.Floor{_, at}, rest}:
      Bool.or(M.same_place(at, place), floor_at(rest, place))
    case Con{_, rest}:
      floor_at(rest, place)

# Whether a floor is on one of the two sides of a line, at the same elevation: at the place whose west
# or north side it is, or at the one across.
def beside(+things: List<&2, M.Thing>, line: M.Line) -> Bool:
  match line:
    case M.Line{+x, +z, +h, west}:
      match x z west:
        case 0n z True{}:
          floor_at(things, M.Place{0n, z, h})
        case 1n+(+x) z True{}:
          Bool.or(floor_at(things, M.Place{1n+x, z, h}), floor_at(things, M.Place{x, z, h}))
        case x 0n False{}:
          floor_at(things, M.Place{x, 0n, h})
        case x 1n+(+z) False{}:
          Bool.or(floor_at(things, M.Place{x, 1n+z, h}), floor_at(things, M.Place{x, z, h}))

# Whether everything that this thing needs is there. A floor needs nothing. A wall, a door or an
# opening needs a floor on at least one of its two sides. A portal needs both of its floors, and so
# does a Step or a Ramp. The Start, an anchor of a floor and an older ramp request need their floor.
def held(+things: List<&2, M.Thing>, thing: M.Thing) -> Bool:
  match thing:
    case M.Floor{_, _}:
      True{}
    case M.Side{_, line, _}:
      beside(things, line)
    case M.Portal{_, from, to}:
      Bool.and(floor(things, from), floor(things, to))
    case M.Finish{one, other, _}:
      Bool.and(floor(things, one), floor(things, other))
    case M.Start{number, _}:
      floor(things, number)
    case M.Hung{_, _, number, _}:
      floor(things, number)
    case M.Alone{_, _, _}:
      True{}

def all_held(things: List<&2, M.Thing>, +map: List<&2, M.Thing>) -> Bool:
  match things:
    case Nil{}:
      True{}
    case Con{thing, rest}:
      Bool.and(held(map, thing), all_held(rest, map))

def side_on(things: List<&2, M.Thing>, +line: M.Line) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{M.Side{_, on, _}, rest}:
      Bool.or(M.same_line(on, line), side_on(rest, line))
    case Con{_, rest}:
      side_on(rest, line)

# No two floors are in one place, and no two sides on one line.
def apart(things: List<&2, M.Thing>) -> Bool:
  match things:
    case Nil{}:
      True{}
    case Con{M.Floor{_, at}, +rest}:
      Bool.and(Bool.not(floor_at(rest, at)), apart(rest))
    case Con{M.Side{_, line, _}, +rest}:
      Bool.and(Bool.not(side_on(rest, line)), apart(rest))
    case Con{_, rest}:
      apart(rest)

# Nothing lacks what it needs, and no two floors or sides are in one place.
def in_order(things: List<&2, M.Thing>) -> Bool:
  +things = things
  Bool.and(all_held(things, things), apart(things))

# WHAT THE USER ASKED FOR

def place_in(places: List<&2, M.Place>, +place: M.Place) -> Bool:
  match places:
    case Nil{}:
      False{}
    case Con{p, rest}:
      Bool.or(M.same_place(p, place), place_in(rest, place))

def line_in(lines: List<&2, M.Line>, +line: M.Line) -> Bool:
  match lines:
    case Nil{}:
      False{}
    case Con{l, rest}:
      Bool.or(M.same_line(l, line), line_in(rest, line))

def cell_in(cells: List<&2, M.Cell>, +x: Nat, +z: Nat) -> Bool:
  match cells:
    case Nil{}:
      False{}
    case Con{M.Cell{y, w}, rest}:
      Bool.or(Bool.and(Nat.is_eq(y, x), Nat.is_eq(w, z)), cell_in(rest, x, z))

def pair_in(pairs: List<&2, M.Tie>, +one: Nat, +other: Nat) -> Bool:
  match pairs:
    case Nil{}:
      False{}
    case Con{M.Tie{+a, +b}, rest}:
      Bool.or(Bool.or(Bool.and(Nat.is_eq(a, one), Nat.is_eq(b, other)), Bool.and(Nat.is_eq(a, other), Nat.is_eq(b, one))),
        pair_in(rest, one, other))

# Whether the user asked to take this thing away: a floor at one of these places, or a side on one of
# these lines.
def picked(floors: List<&2, M.Place>, sides: List<&2, M.Line>, thing: M.Thing) -> Bool:
  match thing:
    case M.Floor{_, +at}:
      place_in(floors, at)
    case M.Side{_, +line, _}:
      line_in(sides, line)
    case _:
      False{}

# WHAT ELSE A THING MAY BECOME

# Whether this floor is now in one of the painted cells, at the painted height.
def painted(things: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +number: Nat) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{M.Floor{n, M.Place{x, z, h}}, rest}:
      Bool.or(Bool.and(Nat.is_eq(n, number), Bool.and(cell_in(cells, x, z), Nat.is_eq(h, height))), painted(rest, cells, height, number))
    case Con{_, rest}:
      painted(rest, cells, height, number)

# A floor in a painted cell may come to the painted height, from at most 0.70 away.
def lifted(cells: List<&2, M.Cell>, +height: Nat, place: M.Place) -> M.Place:
  match place:
    case M.Place{+x, +z, +h}:
      Bool.pick(M.Place, Bool.and(cell_in(cells, x, z), Bool.and(Nat.is_le(h, Nat.add(70n, height)), Nat.is_le(height, Nat.add(70n, h)))),
        M.Place{x, z, height}, M.Place{x, z, h})

# A side comes along when no floor is left beside it, and only then.
def raised(+things: List<&2, M.Thing>, +height: Nat, +line: M.Line) -> M.Line:
  Bool.pick(M.Line, beside(things, line), line, M.raise(line, height))

# What a thing may have become when it isn't there as it was. `things` is the map after the change.
def changed(request: M.Request, +things: List<&2, M.Thing>, thing: M.Thing) -> M.Thing:
  match request thing:
    case M.Paint{cells, height, _, True{}} M.Floor{n, at}:
      M.Floor{n, lifted(cells, height, at)}
    case M.Paint{_, height, _, True{}} M.Side{n, line, sort}:
      M.Side{n, raised(things, height, line), sort}
    case M.Paint{+cells, +height, finish, _} M.Finish{+a, +b, sort}:
      M.Finish{a, b, Bool.pick(Nat, Bool.or(painted(things, cells, height, a), painted(things, cells, height, b)), finish, sort)}
    case M.Draw{lines, sort} M.Side{n, +line, old}:
      M.Side{n, line, Bool.pick(Nat, line_in(lines, line), sort, old)}
    case M.Connect{pairs, finish} M.Finish{+a, +b, sort}:
      M.Finish{a, b, Bool.pick(Nat, pair_in(pairs, a, b), finish, sort)}
    case M.Begin{+number} M.Start{+old, facing}:
      Bool.pick(M.Thing, Bool.and(floor(things, number), Bool.not(Nat.is_eq(old, number))), M.Start{number, 0n}, M.Start{old, facing})
    case M.Face{facing} M.Start{number, _}:
      M.Start{number, facing}
    case M.Set{kind, number, state} M.Alone{+k, +n, old}:
      M.Alone{k, n, Bool.pick(Nat, Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number)), state, old)}
    case _ thing:
      thing

# LAW 1.

# What may be so of a thing that was there, once `request` is done: it's still there, or there the way
# that the request asked for. Only Erase takes something away: what the user picked, and what lacks
# something that it needs.
def safe(request: M.Request, +things: List<&2, M.Thing>, +thing: M.Thing) -> Bool:
  match request:
    case M.Erase{floors, sides}:
      Bool.or(there(things, thing), Bool.or(picked(floors, sides, thing), Bool.not(held(things, thing))))
    case request:
      Bool.or(there(things, thing), there(things, changed(request, things, thing)))

# Whatever was done to the map before, and whatever the user asks for now: nothing that is on the map
# gets lost.
law nothing_else_goes:
  for start: M.Version
  for history: List<&2, M.Step>
  for request: M.Request
  for thing: M.Thing
  for was: {there(now(start, history), thing) == True{} : Bool}
  {safe(request, after(start, history, request), thing) == True{} : Bool}

# LAW 2. Without it, an editor whose Erase does nothing would pass, and so would one whose Erase only
# puts the floor somewhere else.

# What is there after an Erase was there before, and the user didn't pick it.
law what_you_pick_is_gone:
  for start: M.Version
  for history: List<&2, M.Step>
  for floors: List<&2, M.Place>
  for sides: List<&2, M.Line>
  for thing: M.Thing
  for left: {there(after(start, history, M.Erase{floors, sides}), thing) == True{} : Bool}
  {Bool.and(there(now(start, history), thing), Bool.not(picked(floors, sides, thing))) == True{} : Bool}

# LAW 3. Without it, a wall could stay in the air when its floor goes, a portal could lose an end, and
# a floor could be laid over another one.

# When the project file is in order, the map always is. The game opens no other files.
law everything_has_its_place:
  for start: M.Version
  for history: List<&2, M.Step>
  for opened: {in_order(M.things(start)) == True{} : Bool}
  {in_order(now(start, history)) == True{} : Bool}

# LAW 4.

# What the map holds, and what each Undo and each Redo has to bring back, nearest first.
type Trail is Data:
  Trail{here: List<&2, M.Thing>, undos: List<&2, List<&2, M.Thing>>, redos: List<&2, List<&2, M.Thing>>}

def up_to(maps: List<&2, List<&2, M.Thing>>, n: Nat) -> List<&2, List<&2, M.Thing>>:
  match maps n:
    case Nil{} _:
      Nil{}
    case Con{_, _} 0n:
      Nil{}
    case Con{map, rest} 1n+n:
      map <> up_to(rest, n)

# A change is one step for Undo, of which there are at most 50, and leaves nothing to redo. When the
# map is the same after it, it is none.
def moved(same: Bool, new: List<&2, M.Thing>, trail: Trail) -> Trail:
  match same trail:
    case True{} trail:
      trail
    case False{} Trail{here, undos, _}:
      Trail{new, up_to(here <> undos, 50n), Nil{}}

def back(trail: Trail) -> Trail:
  match trail:
    case Trail{here, Con{older, undos}, redos}:
      Trail{older, undos, here <> redos}
    case trail:
      trail

def forth(trail: Trail) -> Trail:
  match trail:
    case Trail{here, undos, Con{newer, redos}}:
      Trail{newer, here <> undos, redos}
    case trail:
      trail

# After saving and opening, everything is there, and there's nothing to undo or redo.
def opened(trail: Trail) -> Trail:
  match trail:
    case Trail{here, _, _}:
      Trail{here, Nil{}, Nil{}}

# By what was on the map before and after each change, and by nothing else.
def trail(+start: M.Version, history: List<&2, M.Step>) -> Trail:
  match history:
    case Nil{}:
      Trail{M.things(start), Nil{}, Nil{}}
    case Con{M.Change{+request}, +before}:
      moved(M.same_all(after(start, before, request), now(start, before)), after(start, before, request), trail(start, before))
    case Con{M.Undo{}, before}:
      back(trail(start, before))
    case Con{M.Redo{}, before}:
      forth(trail(start, before))
    case Con{M.Reopen{}, before}:
      opened(trail(start, before))

def here(trail: Trail) -> List<&2, M.Thing>:
  match trail:
    case Trail{here, _, _}:
      here

# Undo brings back exactly what was there before the last change, Redo exactly what Undo took away,
# and opening exactly what was saved.
law it_all_comes_back:
  for start: M.Version
  for history: List<&2, M.Step>
  {now(start, history) == here(trail(start, history)) : List<&2, M.Thing>}
