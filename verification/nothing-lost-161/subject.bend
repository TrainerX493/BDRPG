import Base

# What the editor makes of one map, one step at a time: what is on it, and what the user asks for.
# Cells are counted from 0, from a corner that is far enough out. Elevations are hundredths of the
# toolbar's Elevation, from a height that is low enough.

# A cell at an elevation.
type Place is Data:
  Place{x: Nat, z: Nat, height: Nat}

type Cell is Data:
  Cell{x: Nat, z: Nat}

# The west side of a place, or its north side. Its east side is the west side of the next one.
type Line is Data:
  Line{x: Nat, z: Nat, height: Nat, west: Bool}

type Thing is Data:
  Floor{number: Nat, at: Place}
  Side{number: Nat, on: Line, sort: Nat}                      # a wall, a door or an opening
  Portal{number: Nat, from: Nat, to: Nat}                     # from one floor to another
  Finish{one: Nat, other: Nat, sort: Nat}                     # Step or Ramp, painted between two floors
  Start{floor: Nat, facing: Nat}                              # it faces 0, which is North, at first
  Hung{kind: Nat, number: Nat, floor: Nat, state: Nat}        # an anchor of a floor, an older ramp request
  Alone{kind: Nat, number: Nat, state: Nat}                   # a Custom Surface, an anchor of one, a setting

# Two floors.
type Tie is Data:
  Tie{one: Nat, other: Nat}

# A side to draw.
type Drawn is Data:
  Drawn{on: Line, sort: Nat}

# From one place to another.
type Way is Data:
  Way{from: Place, to: Place, sort: Nat}

# What the user asks for. The places are those that the brush, the fill or the selection covers.
type Request is Data:
  Erase{floors: List<&2, Place>, sides: List<&2, Line>}       # Erase, a fill that erases, Delete, Cut
  Paint{cells: List<&2, Cell>, height: Nat, finish: Nat, moves: Bool}   # Floor, or a fill that adds floors
  Draw{sides: List<&2, Line>, sort: Nat}                      # Wall, Door, Clear
  Connect{pairs: List<&2, Tie>, finish: Nat}                 # Finish only, Smooth uphill
  Begin{floor: Nat}                                           # Set start here
  Face{facing: Nat}
  Set{kind: Nat, number: Nat, state: Nat}                     # the wall height, Auto Wall
  Paste{floors: List<&2, Place>, sides: List<&2, Drawn>, finishes: List<&2, Way>, portals: List<&2, Way>}

# What the user can do to the map.
type Step is Data:
  Change{request: Request}
  Undo{}
  Redo{}
  Reopen{}                                                    # save the project, close it and open it again

# One state of the map, and the highest number that a floor, a side and a portal ever got.
type Version is Data:
  Version{things: List<&2, Thing>, floors: Nat, sides: Nat, portals: Nat}

# The map, and what Undo and Redo can bring back. `past` and `future` have the nearest state first.
type Sheet is Data:
  Sheet{now: Version, past: List<&2, Version>, future: List<&2, Version>}

# WHAT IS THE SAME, AND WHAT IS WHERE

def same_bool(a: Bool, b: Bool) -> Bool:
  match a:
    case True{}:
      b
    case False{}:
      Bool.not(b)

def same_place(a: Place, b: Place) -> Bool:
  match a b:
    case Place{x, z, h} Place{y, w, i}:
      Bool.and(Nat.is_eq(x, y), Bool.and(Nat.is_eq(z, w), Nat.is_eq(h, i)))

def same_line(a: Line, b: Line) -> Bool:
  match a b:
    case Line{x, z, h, west} Line{y, w, i, other}:
      Bool.and(Nat.is_eq(x, y), Bool.and(Nat.is_eq(z, w), Bool.and(Nat.is_eq(h, i), same_bool(west, other))))

def same(a: Thing, b: Thing) -> Bool:
  match a b:
    case Floor{n, p} Floor{m, q}:
      Bool.and(Nat.is_eq(n, m), same_place(p, q))
    case Side{n, l, s} Side{m, k, t}:
      Bool.and(Nat.is_eq(n, m), Bool.and(same_line(l, k), Nat.is_eq(s, t)))
    case Portal{n, f, t} Portal{m, g, u}:
      Bool.and(Nat.is_eq(n, m), Bool.and(Nat.is_eq(f, g), Nat.is_eq(t, u)))
    case Finish{a, b, s} Finish{c, d, t}:
      Bool.and(Nat.is_eq(a, c), Bool.and(Nat.is_eq(b, d), Nat.is_eq(s, t)))
    case Start{f, s} Start{g, t}:
      Bool.and(Nat.is_eq(f, g), Nat.is_eq(s, t))
    case Hung{k, n, f, s} Hung{l, m, g, t}:
      Bool.and(Nat.is_eq(k, l), Bool.and(Nat.is_eq(n, m), Bool.and(Nat.is_eq(f, g), Nat.is_eq(s, t))))
    case Alone{k, n, s} Alone{l, m, t}:
      Bool.and(Nat.is_eq(k, l), Bool.and(Nat.is_eq(n, m), Nat.is_eq(s, t)))
    case _ _:
      False{}

# Whether a floor is at this place.
def stands(things: List<&2, Thing>, +place: Place) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{Floor{_, at}, rest}:
      Bool.or(same_place(at, place), stands(rest, place))
    case Con{_, rest}:
      stands(rest, place)

# Whether the floor with this number is on the map.
def has(things: List<&2, Thing>, +number: Nat) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{Floor{n, _}, rest}:
      Bool.or(Nat.is_eq(n, number), has(rest, number))
    case Con{_, rest}:
      has(rest, number)

# Whether a floor is on one of the two sides of a line, at its elevation.
def beside(+things: List<&2, Thing>, line: Line) -> Bool:
  match line:
    case Line{+x, +z, +h, west}:
      match x z west:
        case 0n z True{}:
          stands(things, Place{0n, z, h})
        case 1n+(+x) z True{}:
          Bool.or(stands(things, Place{1n+x, z, h}), stands(things, Place{x, z, h}))
        case x 0n False{}:
          stands(things, Place{x, 0n, h})
        case x 1n+(+z) False{}:
          Bool.or(stands(things, Place{x, 1n+z, h}), stands(things, Place{x, z, h}))

# Whether what this thing needs is on the map. A side needs one floor beside it, a portal and a Step
# or Ramp need both of their floors.
def held(+things: List<&2, Thing>, thing: Thing) -> Bool:
  match thing:
    case Floor{_, _}:
      True{}
    case Side{_, line, _}:
      beside(things, line)
    case Portal{_, from, to}:
      Bool.and(has(things, from), has(things, to))
    case Finish{one, other, _}:
      Bool.and(has(things, one), has(things, other))
    case Start{floor, _}:
      has(things, floor)
    case Hung{_, _, floor, _}:
      has(things, floor)
    case Alone{_, _, _}:
      True{}

# ERASE

def one_of(places: List<&2, Place>, +place: Place) -> Bool:
  match places:
    case Nil{}:
      False{}
    case Con{p, rest}:
      Bool.or(same_place(p, place), one_of(rest, place))

def among(lines: List<&2, Line>, +line: Line) -> Bool:
  match lines:
    case Nil{}:
      False{}
    case Con{l, rest}:
      Bool.or(same_line(l, line), among(rest, line))

def put(keep: Bool, thing: Thing, rest: List<&2, Thing>) -> List<&2, Thing>:
  match keep:
    case True{}:
      thing <> rest
    case False{}:
      rest

# Without the floors at these places and the sides on these lines.
def without(things: List<&2, Thing>, +floors: List<&2, Place>, +sides: List<&2, Line>) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Floor{n, +at}, rest}:
      put(Bool.not(one_of(floors, at)), Floor{n, at}, without(rest, floors, sides))
    case Con{Side{n, +line, sort}, rest}:
      put(Bool.not(among(sides, line)), Side{n, line, sort}, without(rest, floors, sides))
    case Con{thing, rest}:
      thing <> without(rest, floors, sides)

# Only what has what it needs in `left`.
def hold(things: List<&2, Thing>, +left: List<&2, Thing>) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{+thing, rest}:
      put(held(left, thing), thing, hold(rest, left))

def erase(things: List<&2, Thing>, floors: List<&2, Place>, sides: List<&2, Line>) -> List<&2, Thing>:
  +left = without(things, floors, sides)
  hold(left, left)

# PAINT FLOORS

def covers(cells: List<&2, Cell>, +x: Nat, +z: Nat) -> Bool:
  match cells:
    case Nil{}:
      False{}
    case Con{Cell{y, w}, rest}:
      Bool.or(Bool.and(Nat.is_eq(y, x), Nat.is_eq(w, z)), covers(rest, x, z))

# At most 0.70 apart.
def near(+a: Nat, +b: Nat) -> Bool:
  Bool.and(Nat.is_le(a, Nat.add(70n, b)), Nat.is_le(b, Nat.add(70n, a)))

# Where the floor at this place is after Floor was painted over these cells at this height. It comes
# there when it's near enough and the place is free.
def lifted(place: Place, +before: List<&2, Thing>, +cells: List<&2, Cell>, +height: Nat) -> Place:
  match place:
    case Place{+x, +z, +h}:
      Bool.pick(Place, Bool.and(covers(cells, x, z), Bool.and(near(h, height), Bool.not(stands(before, Place{x, z, height})))),
        Place{x, z, height}, Place{x, z, h})

def lift_floors(things: List<&2, Thing>, +before: List<&2, Thing>, +cells: List<&2, Cell>, +height: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Floor{n, at}, rest}:
      Floor{n, lifted(at, before, cells, height)} <> lift_floors(rest, before, cells, height)
    case Con{thing, rest}:
      thing <> lift_floors(rest, before, cells, height)

def raise(line: Line, height: Nat) -> Line:
  match line:
    case Line{x, z, _, west}:
      Line{x, z, height, west}

# A side goes along when no floor is left beside it.
def lift_sides(things: List<&2, Thing>, +floors: List<&2, Thing>, +height: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Side{n, +line, sort}, rest}:
      Side{n, Bool.pick(Line, beside(floors, line), line, raise(line, height)), sort} <> lift_sides(rest, floors, height)
    case Con{thing, rest}:
      thing <> lift_sides(rest, floors, height)

def on(things: List<&2, Thing>, +line: Line) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{Side{_, l, _}, rest}:
      Bool.or(same_line(l, line), on(rest, line))
    case Con{_, rest}:
      on(rest, line)

# Whether two floors are in one place, or two sides on one line.
def crowded(things: List<&2, Thing>) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{Floor{_, at}, +rest}:
      Bool.or(stands(rest, at), crowded(rest))
    case Con{Side{_, line, _}, +rest}:
      Bool.or(on(rest, line), crowded(rest))
    case Con{_, rest}:
      crowded(rest)

def end(things: List<&2, Thing>, thing: Thing) -> List<&2, Thing>:
  List.append(&2, Thing, things, [thing])

def add_floor(taken: Bool, map: Version, place: Place) -> Version:
  match taken map:
    case True{} map:
      map
    case False{} Version{things, +floors, sides, portals}:
      Version{end(things, Floor{1n+floors, place}), 1n+floors, sides, portals}

def add_floors(cells: List<&2, Cell>, map: Version, +height: Nat) -> Version:
  match cells map:
    case Nil{} map:
      map
    case Con{Cell{+x, +z}, rest} Version{+things, floors, sides, portals}:
      add_floors(rest, add_floor(stands(things, Place{x, z, height}), Version{things, floors, sides, portals}, Place{x, z, height}), height)

# STEPS AND RAMPS

def is_pair(a: Nat, b: Nat, +c: Nat, +d: Nat) -> Bool:
  +a = a
  +b = b
  Bool.or(Bool.and(Nat.is_eq(a, c), Nat.is_eq(b, d)), Bool.and(Nat.is_eq(a, d), Nat.is_eq(b, c)))

def joined(things: List<&2, Thing>, +one: Nat, +other: Nat) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{Finish{a, b, _}, rest}:
      Bool.or(is_pair(a, b, one, other), joined(rest, one, other))
    case Con{_, rest}:
      joined(rest, one, other)

def refinish(things: List<&2, Thing>, +one: Nat, +other: Nat, +sort: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Finish{+a, +b, old}, rest}:
      Finish{a, b, Bool.pick(Nat, is_pair(a, b, one, other), sort, old)} <> refinish(rest, one, other, sort)
    case Con{thing, rest}:
      thing <> refinish(rest, one, other, sort)

def finish.if(there: Bool, both: Bool, things: List<&2, Thing>, +one: Nat, +other: Nat, +sort: Nat) -> List<&2, Thing>:
  match there both:
    case True{} _:
      refinish(things, one, other, sort)
    case False{} True{}:
      end(things, Finish{one, other, sort})
    case False{} False{}:
      things

# Paint the finish of these pairs of floors.
def connect(pairs: List<&2, Tie>, things: List<&2, Thing>, +sort: Nat) -> List<&2, Thing>:
  match pairs:
    case Nil{}:
      things
    case Con{Tie{+one, +other}, rest}:
      +things = things
      connect(rest, finish.if(joined(things, one, other), Bool.and(has(things, one), has(things, other)), things, one, other, sort), sort)

def one_apart(a: Nat, b: Nat) -> Bool:
  match a b:
    case 0n 1n+b:
      Nat.is_eq(b, 0n)
    case 1n+a 0n:
      Nat.is_eq(a, 0n)
    case 1n+a 1n+b:
      one_apart(a, b)
    case 0n 0n:
      False{}

# How many floors in this cell are near enough to this height.
def count_near(things: List<&2, Thing>, +x: Nat, +z: Nat, +height: Nat) -> Nat:
  match things:
    case Nil{}:
      0n
    case Con{Floor{_, Place{y, w, h}}, rest}:
      Nat.add(Bool.pick(Nat, Bool.and(Bool.and(Nat.is_eq(y, x), Nat.is_eq(w, z)), near(h, height)), 1n, 0n), count_near(rest, x, z, height))
    case Con{_, rest}:
      count_near(rest, x, z, height)

# Whether two floors share a finish: side by side, at most 0.70 apart, and neither could pair up
# with another one there.
def meet(+things: List<&2, Thing>, a: Place, b: Place) -> Bool:
  match a b:
    case Place{+x, +z, +h} Place{+y, +w, +i}:
      Bool.and(Bool.or(Bool.and(Nat.is_eq(x, y), one_apart(z, w)), Bool.and(one_apart(x, y), Nat.is_eq(z, w))),
        Bool.and(near(h, i), Bool.and(Nat.is_eq(count_near(things, y, w, h), 1n), Nat.is_eq(count_near(things, x, z, i), 1n))))

def put_pair(meets: Bool, pair: Tie, rest: List<&2, Tie>) -> List<&2, Tie>:
  match meets:
    case True{}:
      pair <> rest
    case False{}:
      rest

# This floor with each one that it shares a finish with.
def pairs_of(others: List<&2, Thing>, +things: List<&2, Thing>, +number: Nat, +place: Place) -> List<&2, Tie>:
  match others:
    case Nil{}:
      Nil{}
    case Con{Floor{other, there}, rest}:
      put_pair(meet(things, place, there), Tie{number, other}, pairs_of(rest, things, number, place))
    case Con{_, rest}:
      pairs_of(rest, things, number, place)

def painted(place: Place, +cells: List<&2, Cell>, +height: Nat) -> Bool:
  match place:
    case Place{x, z, h}:
      Bool.and(covers(cells, x, z), Nat.is_eq(h, height))

def pairs_if(here: Bool, +things: List<&2, Thing>, number: Nat, place: Place) -> List<&2, Tie>:
  match here:
    case True{}:
      pairs_of(things, things, number, place)
    case False{}:
      Nil{}

# The same for every painted floor.
def pairs_all(floors: List<&2, Thing>, +things: List<&2, Thing>, +cells: List<&2, Cell>, +height: Nat) -> List<&2, Tie>:
  match floors:
    case Nil{}:
      Nil{}
    case Con{Floor{n, +place}, rest}:
      List.append(&2, Tie, pairs_if(painted(place, cells, height), things, n, place), pairs_all(rest, things, cells, height))
    case Con{_, rest}:
      pairs_all(rest, things, cells, height)

def finish_all(map: Version, cells: List<&2, Cell>, height: Nat, finish: Nat) -> Version:
  match map:
    case Version{+things, floors, sides, portals}:
      Version{connect(pairs_all(things, things, cells, height), things, finish), floors, sides, portals}

def unless(no: Bool, map: Version) -> Maybe<&2, Version>:
  match no:
    case True{}:
      None{}
    case False{}:
      Some{map}

# The floors of these cells that are near come to this height, with the sides that no other floor
# holds. It's refused when two would come to one place.
def lift(moves: Bool, map: Version, +cells: List<&2, Cell>, +height: Nat) -> Maybe<&2, Version>:
  match moves map:
    case False{} map:
      Some{map}
    case True{} Version{+things, floors, sides, portals}:
      +up = lift_floors(things, things, cells, height)
      +all = lift_sides(up, up, height)
      unless(crowded(all), Version{all, floors, sides, portals})

def paint.if(map: Maybe<&2, Version>, +cells: List<&2, Cell>, +height: Nat, finish: Nat) -> Maybe<&2, Version>:
  match map:
    case None{}:
      None{}
    case Some{map}:
      Some{finish_all(add_floors(cells, map, height), cells, height, finish)}

# DRAW SIDES

def resort(things: List<&2, Thing>, +line: Line, +sort: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Side{n, +l, old}, rest}:
      Side{n, l, Bool.pick(Nat, same_line(l, line), sort, old)} <> resort(rest, line, sort)
    case Con{thing, rest}:
      thing <> resort(rest, line, sort)

def draw.if(there: Bool, floor: Bool, map: Version, +line: Line, sort: Nat) -> Version:
  match there floor map:
    case True{} _ Version{things, floors, sides, portals}:
      Version{resort(things, line, sort), floors, sides, portals}
    case False{} True{} Version{things, floors, +sides, portals}:
      Version{end(things, Side{1n+sides, line, sort}), floors, 1n+sides, portals}
    case False{} False{} map:
      map

def draw(lines: List<&2, Line>, map: Version, +sort: Nat) -> Version:
  match lines map:
    case Nil{} map:
      map
    case Con{+line, rest} Version{+things, floors, sides, portals}:
      draw(rest, draw.if(on(things, line), beside(things, line), Version{things, floors, sides, portals}, line, sort), sort)

# THE START AND SETTINGS

def starts(things: List<&2, Thing>, +floor: Nat) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{Start{f, _}, rest}:
      Bool.or(Nat.is_eq(f, floor), starts(rest, floor))
    case Con{_, rest}:
      starts(rest, floor)

def no_start(things: List<&2, Thing>) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Start{_, _}, rest}:
      no_start(rest)
    case Con{thing, rest}:
      thing <> no_start(rest)

# Nothing changes when the Start is there already, or when there's no such floor.
def begin(already: Bool, floor: Bool, things: List<&2, Thing>, number: Nat) -> List<&2, Thing>:
  match already floor:
    case True{} _:
      things
    case False{} False{}:
      things
    case False{} True{}:
      end(no_start(things), Start{number, 0n})

def face(things: List<&2, Thing>, +facing: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Start{floor, _}, rest}:
      Start{floor, facing} <> face(rest, facing)
    case Con{thing, rest}:
      thing <> face(rest, facing)

def is_set(things: List<&2, Thing>, +kind: Nat, +number: Nat) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{Alone{k, n, _}, rest}:
      Bool.or(Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number)), is_set(rest, kind, number))
    case Con{_, rest}:
      is_set(rest, kind, number)

def reset(things: List<&2, Thing>, +kind: Nat, +number: Nat, +state: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Alone{+k, +n, old}, rest}:
      Alone{k, n, Bool.pick(Nat, Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number)), state, old)} <> reset(rest, kind, number, state)
    case Con{thing, rest}:
      thing <> reset(rest, kind, number, state)

def set(there: Bool, things: List<&2, Thing>, kind: Nat, number: Nat, state: Nat) -> List<&2, Thing>:
  match there:
    case True{}:
      reset(things, kind, number, state)
    case False{}:
      end(things, Alone{kind, number, state})

# PASTE

# New floors at these places. None when one is taken.
def lay_floor(taken: Bool, map: Version, place: Place) -> Maybe<&2, Version>:
  match taken:
    case True{}:
      None{}
    case False{}:
      Some{add_floor(False{}, map, place)}

def lay_floors(places: List<&2, Place>, map: Maybe<&2, Version>) -> Maybe<&2, Version>:
  match places map:
    case _ None{}:
      None{}
    case Nil{} Some{map}:
      Some{map}
    case Con{+place, rest} Some{Version{+things, floors, sides, portals}}:
      lay_floors(rest, lay_floor(stands(things, place), Version{things, floors, sides, portals}, place))

# Whether there's a side of this sort on this line, and whether there's one at all.
def is_side(things: List<&2, Thing>, +line: Line, +sort: Nat) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{Side{_, l, s}, rest}:
      Bool.or(Bool.and(same_line(l, line), Nat.is_eq(s, sort)), is_side(rest, line, sort))
    case Con{_, rest}:
      is_side(rest, line, sort)

# One that is there already stays. Another sort there, or no floor beside it, and nothing is pasted.
def lay_side(same: Bool, other: Bool, floor: Bool, map: Version, line: Line, sort: Nat) -> Maybe<&2, Version>:
  match same other floor map:
    case True{} _ _ map:
      Some{map}
    case False{} False{} True{} Version{things, floors, +sides, portals}:
      Some{Version{end(things, Side{1n+sides, line, sort}), floors, 1n+sides, portals}}
    case _ _ _ _:
      None{}

def lay_sides(drawn: List<&2, Drawn>, map: Maybe<&2, Version>) -> Maybe<&2, Version>:
  match drawn map:
    case _ None{}:
      None{}
    case Nil{} Some{map}:
      Some{map}
    case Con{Drawn{+line, +sort}, rest} Some{Version{+things, floors, sides, portals}}:
      lay_sides(rest, lay_side(is_side(things, line, sort), on(things, line), beside(things, line), Version{things, floors, sides, portals}, line, sort))

def number_at(things: List<&2, Thing>, +place: Place) -> Maybe<&2, Nat>:
  match things:
    case Nil{}:
      None{}
    case Con{Floor{n, at}, rest}:
      Bool.pick(Maybe<&2, Nat>, same_place(at, place), Some{n}, number_at(rest, place))
    case Con{_, rest}:
      number_at(rest, place)

# Both ends are floors of the copy, so no pair of older floors gets another finish.
def lay_finish(from: Maybe<&2, Nat>, to: Maybe<&2, Nat>, copied: Bool, map: Version, sort: Nat) -> Maybe<&2, Version>:
  match from to copied map:
    case Some{a} Some{b} True{} Version{things, floors, sides, portals}:
      Some{Version{end(things, Finish{a, b, sort}), floors, sides, portals}}
    case _ _ _ _:
      None{}

def lay_finishes(ways: List<&2, Way>, map: Maybe<&2, Version>, +copied: List<&2, Place>) -> Maybe<&2, Version>:
  match ways map:
    case _ None{}:
      None{}
    case Nil{} Some{map}:
      Some{map}
    case Con{Way{+from, +to, sort}, rest} Some{Version{+things, floors, sides, portals}}:
      lay_finishes(rest, lay_finish(number_at(things, from), number_at(things, to),
        Bool.and(one_of(copied, from), one_of(copied, to)), Version{things, floors, sides, portals}, sort), copied)

def lay_portal(from: Maybe<&2, Nat>, to: Maybe<&2, Nat>, map: Version) -> Maybe<&2, Version>:
  match from to map:
    case Some{a} Some{b} Version{things, floors, sides, +portals}:
      Some{Version{end(things, Portal{1n+portals, a, b}), floors, sides, 1n+portals}}
    case _ _ _:
      None{}

def lay_portals(ways: List<&2, Way>, map: Maybe<&2, Version>) -> Maybe<&2, Version>:
  match ways map:
    case _ None{}:
      None{}
    case Nil{} Some{map}:
      Some{map}
    case Con{Way{from, to, _}, rest} Some{Version{+things, floors, sides, portals}}:
      lay_portals(rest, lay_portal(number_at(things, from), number_at(things, to), Version{things, floors, sides, portals}))

# ONE STEP

# What a request makes of a map. None when it's refused.
def made(request: Request, map: Version) -> Maybe<&2, Version>:
  match request map:
    case Erase{floors, sides} Version{things, f, s, p}:
      Some{Version{erase(things, floors, sides), f, s, p}}
    case Paint{+cells, +height, finish, moves} map:
      paint.if(lift(moves, map, cells, height), cells, height, finish)
    case Draw{lines, sort} map:
      Some{draw(lines, map, sort)}
    case Connect{pairs, finish} Version{things, f, s, p}:
      Some{Version{connect(pairs, things, finish), f, s, p}}
    case Begin{+floor} Version{+things, f, s, p}:
      Some{Version{begin(starts(things, floor), has(things, floor), things, floor), f, s, p}}
    case Face{facing} Version{things, f, s, p}:
      Some{Version{face(things, facing), f, s, p}}
    case Set{+kind, +number, state} Version{+things, f, s, p}:
      Some{Version{set(is_set(things, kind, number), things, kind, number, state), f, s, p}}
    case Paste{+floors, sides, finishes, portals} map:
      lay_portals(portals, lay_finishes(finishes, lay_sides(sides, lay_floors(floors, Some{map})), floors))

def things(map: Version) -> List<&2, Thing>:
  match map:
    case Version{things, _, _, _}:
      things

def same_all(a: List<&2, Thing>, b: List<&2, Thing>) -> Bool:
  match a b:
    case Nil{} Nil{}:
      True{}
    case Con{x, a} Con{y, b}:
      Bool.and(same(x, y), same_all(a, b))
    case _ _:
      False{}

# Undo goes back 50 steps at most.
def limit() -> Nat:
  50n

# A change is one step for Undo, and nothing is left to redo. One that is refused, or that gives what
# is there already, is none.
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
      commit.if(same_all(things(new), things(now)), new, now, past, future)

# What was on the map comes back. The numbers given out since then stay given out.
def restore(old: Version, now: Version) -> Version:
  match old now:
    case Version{things, _, _, _} Version{_, floors, sides, portals}:
      Version{things, floors, sides, portals}

def undo(sheet: Sheet) -> Sheet:
  match sheet:
    case Sheet{+now, Con{older, past}, future}:
      Sheet{restore(older, now), past, now <> future}
    case sheet:
      sheet

def redo(sheet: Sheet) -> Sheet:
  match sheet:
    case Sheet{+now, past, Con{newer, future}}:
      Sheet{restore(newer, now), now <> past, future}
    case sheet:
      sheet

def step(sheet: Sheet, step: Step) -> Sheet:
  match sheet step:
    case Sheet{+now, past, future} Change{request}:
      commit(made(request, now), now, past, future)
    case sheet Undo{}:
      undo(sheet)
    case sheet Redo{}:
      redo(sheet)
    case Sheet{now, _, _} Reopen{}:
      Sheet{now, Nil{}, Nil{}}

# A map as the project file has it, and everything that was done to it, latest first.
def run(start: Version, history: List<&2, Step>) -> Sheet:
  match history:
    case Nil{}:
      Sheet{start, Nil{}, Nil{}}
    case Con{latest, before}:
      step(run(start, before), latest)

def on_map(sheet: Sheet) -> List<&2, Thing>:
  match sheet:
    case Sheet{map, _, _}:
      things(map)
