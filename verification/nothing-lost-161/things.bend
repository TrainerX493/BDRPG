import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F

# What is so of a list of things after one more comes to its end, or after some go. And what only
# the floors in it decide.

# ONE THING OF A LIST

def is_floor(thing: M.Thing, +number: Nat) -> Bool:
  match thing:
    case M.Floor{n, _}:
      Nat.is_eq(n, number)
    case _:
      False{}

def is_at(thing: M.Thing, +place: M.Place) -> Bool:
  match thing:
    case M.Floor{_, at}:
      M.same_place(at, place)
    case _:
      False{}

def is_on(thing: M.Thing, +line: M.Line) -> Bool:
  match thing:
    case M.Side{_, on, _}:
      M.same_line(on, line)
    case _:
      False{}

# Whether none of the others is where this one is.
def alone(thing: M.Thing, others: List<&2, M.Thing>) -> Bool:
  match thing:
    case M.Floor{_, +at}:
      Bool.not(L.floor_at(others, at))
    case M.Side{_, +line, _}:
      Bool.not(L.side_on(others, line))
    case _:
      True{}

def floor_first(thing: M.Thing, +rest: List<&2, M.Thing>, +number: Nat) -> {L.floor(thing <> rest, number) == Bool.or(is_floor(thing, number), L.floor(rest, number)) : Bool}:
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, _, _}:
      {==}
    case M.Portal{_, _, _}:
      {==}
    case M.Finish{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}

def at_first(thing: M.Thing, +rest: List<&2, M.Thing>, +place: M.Place) -> {L.floor_at(thing <> rest, place) == Bool.or(is_at(thing, place), L.floor_at(rest, place)) : Bool}:
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, _, _}:
      {==}
    case M.Portal{_, _, _}:
      {==}
    case M.Finish{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}

def on_first(thing: M.Thing, +rest: List<&2, M.Thing>, +line: M.Line) -> {L.side_on(thing <> rest, line) == Bool.or(is_on(thing, line), L.side_on(rest, line)) : Bool}:
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, _, _}:
      {==}
    case M.Portal{_, _, _}:
      {==}
    case M.Finish{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}

def apart_first(thing: M.Thing, +rest: List<&2, M.Thing>) -> {L.apart(thing <> rest) == Bool.and(alone(thing, rest), L.apart(rest)) : Bool}:
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, _, _}:
      {==}
    case M.Portal{_, _, _}:
      {==}
    case M.Finish{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}

# The model looks for things in the same way as the laws.

def has_is(things: List<&2, M.Thing>, +number: Nat) -> {M.has(things, number) == L.floor(things, number) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(Nat.is_eq(n, number), b), M.has(rest, number), L.floor(rest, number), has_is(rest, number))
    case Con{M.Side{_, _, _}, +rest}:
      has_is(rest, number)
    case Con{M.Portal{_, _, _}, +rest}:
      has_is(rest, number)
    case Con{M.Finish{_, _, _}, +rest}:
      has_is(rest, number)
    case Con{M.Start{_, _}, +rest}:
      has_is(rest, number)
    case Con{M.Hung{_, _, _, _}, +rest}:
      has_is(rest, number)
    case Con{M.Alone{_, _, _}, +rest}:
      has_is(rest, number)

def stands_is(things: List<&2, M.Thing>, +place: M.Place) -> {M.stands(things, place) == L.floor_at(things, place) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(M.same_place(at, place), b), M.stands(rest, place), L.floor_at(rest, place), stands_is(rest, place))
    case Con{M.Side{_, _, _}, +rest}:
      stands_is(rest, place)
    case Con{M.Portal{_, _, _}, +rest}:
      stands_is(rest, place)
    case Con{M.Finish{_, _, _}, +rest}:
      stands_is(rest, place)
    case Con{M.Start{_, _}, +rest}:
      stands_is(rest, place)
    case Con{M.Hung{_, _, _, _}, +rest}:
      stands_is(rest, place)
    case Con{M.Alone{_, _, _}, +rest}:
      stands_is(rest, place)

def on_is(things: List<&2, M.Thing>, +line: M.Line) -> {M.on(things, line) == L.side_on(things, line) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Side{+n, +on, +sort}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(M.same_line(on, line), b), M.on(rest, line), L.side_on(rest, line), on_is(rest, line))
    case Con{M.Floor{_, _}, +rest}:
      on_is(rest, line)
    case Con{M.Portal{_, _, _}, +rest}:
      on_is(rest, line)
    case Con{M.Finish{_, _, _}, +rest}:
      on_is(rest, line)
    case Con{M.Start{_, _}, +rest}:
      on_is(rest, line)
    case Con{M.Hung{_, _, _, _}, +rest}:
      on_is(rest, line)
    case Con{M.Alone{_, _, _}, +rest}:
      on_is(rest, line)

def beside_is(+things: List<&2, M.Thing>, line: M.Line) -> {M.beside(things, line) == L.beside(things, line) : Bool}:
  match line:
    case M.Line{+x, +z, +h, west}:
      match x z west:
        case 0n +z True{}:
          stands_is(things, M.Place{0n, z, h})
        case 1n+(+x) +z True{}:
          F.or_same(M.stands(things, M.Place{1n+x, z, h}), M.stands(things, M.Place{x, z, h}), L.floor_at(things, M.Place{1n+x, z, h}), L.floor_at(things, M.Place{x, z, h}),
            stands_is(things, M.Place{1n+x, z, h}), stands_is(things, M.Place{x, z, h}))
        case +x 0n False{}:
          stands_is(things, M.Place{x, 0n, h})
        case +x 1n+(+z) False{}:
          F.or_same(M.stands(things, M.Place{x, 1n+z, h}), M.stands(things, M.Place{x, z, h}), L.floor_at(things, M.Place{x, 1n+z, h}), L.floor_at(things, M.Place{x, z, h}),
            stands_is(things, M.Place{x, 1n+z, h}), stands_is(things, M.Place{x, z, h}))

def held_is(+things: List<&2, M.Thing>, thing: M.Thing) -> {M.held(things, thing) == L.held(things, thing) : Bool}:
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, line, _}:
      beside_is(things, line)
    case M.Portal{_, +from, +to}:
      F.and_same(M.has(things, from), M.has(things, to), L.floor(things, from), L.floor(things, to), has_is(things, from), has_is(things, to))
    case M.Finish{+one, +other, _}:
      F.and_same(M.has(things, one), M.has(things, other), L.floor(things, one), L.floor(things, other), has_is(things, one), has_is(things, other))
    case M.Start{+floor, _}:
      has_is(things, floor)
    case M.Hung{_, _, +floor, _}:
      has_is(things, floor)
    case M.Alone{_, _, _}:
      {==}

# ONLY THE FLOORS decide what is held.

def floors_of(things: List<&2, M.Thing>) -> List<&2, M.Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{M.Floor{n, at}, rest}:
      M.Floor{n, at} <> floors_of(rest)
    case Con{_, rest}:
      floors_of(rest)

def floor_by(things: List<&2, M.Thing>, +number: Nat) -> {L.floor(things, number) == L.floor(floors_of(things), number) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(Nat.is_eq(n, number), b), L.floor(rest, number), L.floor(floors_of(rest), number), floor_by(rest, number))
    case Con{M.Side{_, _, _}, +rest}:
      floor_by(rest, number)
    case Con{M.Portal{_, _, _}, +rest}:
      floor_by(rest, number)
    case Con{M.Finish{_, _, _}, +rest}:
      floor_by(rest, number)
    case Con{M.Start{_, _}, +rest}:
      floor_by(rest, number)
    case Con{M.Hung{_, _, _, _}, +rest}:
      floor_by(rest, number)
    case Con{M.Alone{_, _, _}, +rest}:
      floor_by(rest, number)

def at_by(things: List<&2, M.Thing>, +place: M.Place) -> {L.floor_at(things, place) == L.floor_at(floors_of(things), place) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(M.same_place(at, place), b), L.floor_at(rest, place), L.floor_at(floors_of(rest), place), at_by(rest, place))
    case Con{M.Side{_, _, _}, +rest}:
      at_by(rest, place)
    case Con{M.Portal{_, _, _}, +rest}:
      at_by(rest, place)
    case Con{M.Finish{_, _, _}, +rest}:
      at_by(rest, place)
    case Con{M.Start{_, _}, +rest}:
      at_by(rest, place)
    case Con{M.Hung{_, _, _, _}, +rest}:
      at_by(rest, place)
    case Con{M.Alone{_, _, _}, +rest}:
      at_by(rest, place)

def beside_by(+things: List<&2, M.Thing>, line: M.Line) -> {L.beside(things, line) == L.beside(floors_of(things), line) : Bool}:
  match line:
    case M.Line{+x, +z, +h, west}:
      match x z west:
        case 0n +z True{}:
          at_by(things, M.Place{0n, z, h})
        case 1n+(+x) +z True{}:
          F.or_same(L.floor_at(things, M.Place{1n+x, z, h}), L.floor_at(things, M.Place{x, z, h}),
            L.floor_at(floors_of(things), M.Place{1n+x, z, h}), L.floor_at(floors_of(things), M.Place{x, z, h}), at_by(things, M.Place{1n+x, z, h}), at_by(things, M.Place{x, z, h}))
        case +x 0n False{}:
          at_by(things, M.Place{x, 0n, h})
        case +x 1n+(+z) False{}:
          F.or_same(L.floor_at(things, M.Place{x, 1n+z, h}), L.floor_at(things, M.Place{x, z, h}),
            L.floor_at(floors_of(things), M.Place{x, 1n+z, h}), L.floor_at(floors_of(things), M.Place{x, z, h}), at_by(things, M.Place{x, 1n+z, h}), at_by(things, M.Place{x, z, h}))

def held_by(+things: List<&2, M.Thing>, thing: M.Thing) -> {L.held(things, thing) == L.held(floors_of(things), thing) : Bool}:
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, line, _}:
      beside_by(things, line)
    case M.Portal{_, +from, +to}:
      F.and_same(L.floor(things, from), L.floor(things, to), L.floor(floors_of(things), from), L.floor(floors_of(things), to), floor_by(things, from), floor_by(things, to))
    case M.Finish{+one, +other, _}:
      F.and_same(L.floor(things, one), L.floor(things, other), L.floor(floors_of(things), one), L.floor(floors_of(things), other), floor_by(things, one), floor_by(things, other))
    case M.Start{+floor, _}:
      floor_by(things, floor)
    case M.Hung{_, _, +floor, _}:
      floor_by(things, floor)
    case M.Alone{_, _, _}:
      {==}

# Two maps with the same floors hold the same things, and have floors in the same places.

def Same_floors(-a: List<&2, M.Thing>, -b: List<&2, M.Thing>) -> Data:
  {floors_of(a) == floors_of(b) : List<&2, M.Thing>}

def same_held(+a: List<&2, M.Thing>, +b: List<&2, M.Thing>, +thing: M.Thing, e: Same_floors(a, b)) -> {L.held(a, thing) == L.held(b, thing) : Bool}:
  %Equal.sym(Bool, L.held(b, thing), L.held(floors_of(b), thing), held_by(b, thing)) : {L.held(a, thing) == _ : Bool}
  %e : {L.held(a, thing) == L.held(_, thing) : Bool}
  held_by(a, thing)

def same_floor(+a: List<&2, M.Thing>, +b: List<&2, M.Thing>, +number: Nat, e: Same_floors(a, b)) -> {L.floor(a, number) == L.floor(b, number) : Bool}:
  %Equal.sym(Bool, L.floor(b, number), L.floor(floors_of(b), number), floor_by(b, number)) : {L.floor(a, number) == _ : Bool}
  %e : {L.floor(a, number) == L.floor(_, number) : Bool}
  floor_by(a, number)

def same_at(+a: List<&2, M.Thing>, +b: List<&2, M.Thing>, +place: M.Place, e: Same_floors(a, b)) -> {L.floor_at(a, place) == L.floor_at(b, place) : Bool}:
  %Equal.sym(Bool, L.floor_at(b, place), L.floor_at(floors_of(b), place), at_by(b, place)) : {L.floor_at(a, place) == _ : Bool}
  %e : {L.floor_at(a, place) == L.floor_at(_, place) : Bool}
  at_by(a, place)

def same_beside(+a: List<&2, M.Thing>, +b: List<&2, M.Thing>, +line: M.Line, e: Same_floors(a, b)) -> {L.beside(a, line) == L.beside(b, line) : Bool}:
  %Equal.sym(Bool, L.beside(b, line), L.beside(floors_of(b), line), beside_by(b, line)) : {L.beside(a, line) == _ : Bool}
  %e : {L.beside(a, line) == L.beside(_, line) : Bool}
  beside_by(a, line)

def same_all_held(things: List<&2, M.Thing>, +a: List<&2, M.Thing>, +b: List<&2, M.Thing>, +e: Same_floors(a, b)) -> {L.all_held(things, a) == L.all_held(things, b) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{+thing, +rest}:
      F.and_same(L.held(a, thing), L.all_held(rest, a), L.held(b, thing), L.all_held(rest, b), same_held(a, b, thing, e), same_all_held(rest, a, b, e))

# ONE MORE THING AT THE END

def there_still(things: List<&2, M.Thing>, +new: M.Thing, +thing: M.Thing, h: F.True_(L.there(things, thing))) -> F.True_(L.there(M.end(things, new), thing)):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(L.there([new], thing)), F.never(h))
    case Con{+t, +rest}:
      F.or_one(M.same(t, thing), L.there(rest, thing), Bool.or(M.same(t, thing), L.there(M.end(rest, new), thing)), h,
        s => F.left(M.same(t, thing), L.there(M.end(rest, new), thing), s), l => F.right(M.same(t, thing), L.there(M.end(rest, new), thing), there_still(rest, new, thing, l)))

def there_last(things: List<&2, M.Thing>, +new: M.Thing) -> F.True_(L.there(M.end(things, new), new)):
  match things:
    case Nil{}:
      F.left(M.same(new, new), False{}, F.thing_refl(new))
    case Con{+t, +rest}:
      F.right(M.same(t, new), L.there(M.end(rest, new), new), there_last(rest, new))

def floor_end(things: List<&2, M.Thing>, +new: M.Thing, +number: Nat) -> {L.floor(M.end(things, new), number) == Bool.or(L.floor(things, number), is_floor(new, number)) : Bool}:
  match things:
    case Nil{}:
      Equal.trans(Bool, L.floor([new], number), Bool.or(is_floor(new, number), False{}), is_floor(new, number), floor_first(new, Nil{}, number), F.or_none(is_floor(new, number)))
    case Con{M.Floor{+n, +at}, +rest}:
      %F.or_three(Nat.is_eq(n, number), L.floor(rest, number), is_floor(new, number)) : {Bool.or(Nat.is_eq(n, number), L.floor(M.end(rest, new), number)) == _ : Bool}
      Equal.cong(Bool, Bool, b => Bool.or(Nat.is_eq(n, number), b), L.floor(M.end(rest, new), number), Bool.or(L.floor(rest, number), is_floor(new, number)), floor_end(rest, new, number))
    case Con{M.Side{_, _, _}, +rest}:
      floor_end(rest, new, number)
    case Con{M.Portal{_, _, _}, +rest}:
      floor_end(rest, new, number)
    case Con{M.Finish{_, _, _}, +rest}:
      floor_end(rest, new, number)
    case Con{M.Start{_, _}, +rest}:
      floor_end(rest, new, number)
    case Con{M.Hung{_, _, _, _}, +rest}:
      floor_end(rest, new, number)
    case Con{M.Alone{_, _, _}, +rest}:
      floor_end(rest, new, number)

def at_end(things: List<&2, M.Thing>, +new: M.Thing, +place: M.Place) -> {L.floor_at(M.end(things, new), place) == Bool.or(L.floor_at(things, place), is_at(new, place)) : Bool}:
  match things:
    case Nil{}:
      Equal.trans(Bool, L.floor_at([new], place), Bool.or(is_at(new, place), False{}), is_at(new, place), at_first(new, Nil{}, place), F.or_none(is_at(new, place)))
    case Con{M.Floor{+n, +at}, +rest}:
      %F.or_three(M.same_place(at, place), L.floor_at(rest, place), is_at(new, place)) : {Bool.or(M.same_place(at, place), L.floor_at(M.end(rest, new), place)) == _ : Bool}
      Equal.cong(Bool, Bool, b => Bool.or(M.same_place(at, place), b), L.floor_at(M.end(rest, new), place), Bool.or(L.floor_at(rest, place), is_at(new, place)), at_end(rest, new, place))
    case Con{M.Side{_, _, _}, +rest}:
      at_end(rest, new, place)
    case Con{M.Portal{_, _, _}, +rest}:
      at_end(rest, new, place)
    case Con{M.Finish{_, _, _}, +rest}:
      at_end(rest, new, place)
    case Con{M.Start{_, _}, +rest}:
      at_end(rest, new, place)
    case Con{M.Hung{_, _, _, _}, +rest}:
      at_end(rest, new, place)
    case Con{M.Alone{_, _, _}, +rest}:
      at_end(rest, new, place)

def on_end(things: List<&2, M.Thing>, +new: M.Thing, +line: M.Line) -> {L.side_on(M.end(things, new), line) == Bool.or(L.side_on(things, line), is_on(new, line)) : Bool}:
  match things:
    case Nil{}:
      Equal.trans(Bool, L.side_on([new], line), Bool.or(is_on(new, line), False{}), is_on(new, line), on_first(new, Nil{}, line), F.or_none(is_on(new, line)))
    case Con{M.Side{+n, +on, +sort}, +rest}:
      %F.or_three(M.same_line(on, line), L.side_on(rest, line), is_on(new, line)) : {Bool.or(M.same_line(on, line), L.side_on(M.end(rest, new), line)) == _ : Bool}
      Equal.cong(Bool, Bool, b => Bool.or(M.same_line(on, line), b), L.side_on(M.end(rest, new), line), Bool.or(L.side_on(rest, line), is_on(new, line)), on_end(rest, new, line))
    case Con{M.Floor{_, _}, +rest}:
      on_end(rest, new, line)
    case Con{M.Portal{_, _, _}, +rest}:
      on_end(rest, new, line)
    case Con{M.Finish{_, _, _}, +rest}:
      on_end(rest, new, line)
    case Con{M.Start{_, _}, +rest}:
      on_end(rest, new, line)
    case Con{M.Hung{_, _, _, _}, +rest}:
      on_end(rest, new, line)
    case Con{M.Alone{_, _, _}, +rest}:
      on_end(rest, new, line)

def floor_still(+things: List<&2, M.Thing>, +new: M.Thing, +number: Nat, h: F.True_(L.floor(things, number))) -> F.True_(L.floor(M.end(things, new), number)):
  F.from(L.floor(M.end(things, new), number), Bool.or(L.floor(things, number), is_floor(new, number)), floor_end(things, new, number), F.left(L.floor(things, number), is_floor(new, number), h))

def at_still(+things: List<&2, M.Thing>, +new: M.Thing, +place: M.Place, h: F.True_(L.floor_at(things, place))) -> F.True_(L.floor_at(M.end(things, new), place)):
  F.from(L.floor_at(M.end(things, new), place), Bool.or(L.floor_at(things, place), is_at(new, place)), at_end(things, new, place), F.left(L.floor_at(things, place), is_at(new, place), h))

def one_still(+things: List<&2, M.Thing>, +new: M.Thing, +one: M.Place, +other: M.Place, h: F.True_(Bool.or(L.floor_at(things, one), L.floor_at(things, other)))) ->
    F.True_(Bool.or(L.floor_at(M.end(things, new), one), L.floor_at(M.end(things, new), other))):
  F.or_one(L.floor_at(things, one), L.floor_at(things, other), Bool.or(L.floor_at(M.end(things, new), one), L.floor_at(M.end(things, new), other)), h,
    x => F.left(L.floor_at(M.end(things, new), one), L.floor_at(M.end(things, new), other), at_still(things, new, one, x)),
    y => F.right(L.floor_at(M.end(things, new), one), L.floor_at(M.end(things, new), other), at_still(things, new, other, y)))

def both_still(+things: List<&2, M.Thing>, +new: M.Thing, +one: Nat, +other: Nat, +h: F.True_(Bool.and(L.floor(things, one), L.floor(things, other)))) ->
    F.True_(Bool.and(L.floor(M.end(things, new), one), L.floor(M.end(things, new), other))):
  F.both(L.floor(M.end(things, new), one), L.floor(M.end(things, new), other), floor_still(things, new, one, F.first(L.floor(things, one), L.floor(things, other), h)),
    floor_still(things, new, other, F.second(L.floor(things, one), L.floor(things, other), h)))

def beside_still(+things: List<&2, M.Thing>, +new: M.Thing, line: M.Line, h: F.True_(L.beside(things, line))) -> F.True_(L.beside(M.end(things, new), line)):
  match line:
    case M.Line{+x, +z, +i, west}:
      match x z west:
        case 0n +z True{}:
          at_still(things, new, M.Place{0n, z, i}, h)
        case 1n+(+x) +z True{}:
          one_still(things, new, M.Place{1n+x, z, i}, M.Place{x, z, i}, h)
        case +x 0n False{}:
          at_still(things, new, M.Place{x, 0n, i}, h)
        case +x 1n+(+z) False{}:
          one_still(things, new, M.Place{x, 1n+z, i}, M.Place{x, z, i}, h)

# Whatever has what it needs still has it.
def held_still(+things: List<&2, M.Thing>, +new: M.Thing, thing: M.Thing, h: F.True_(L.held(things, thing))) -> F.True_(L.held(M.end(things, new), thing)):
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, line, _}:
      beside_still(things, new, line, h)
    case M.Portal{_, +from, +to}:
      both_still(things, new, from, to, h)
    case M.Finish{+one, +other, _}:
      both_still(things, new, one, other, h)
    case M.Start{+floor, _}:
      floor_still(things, new, floor, h)
    case M.Hung{_, _, +floor, _}:
      floor_still(things, new, floor, h)
    case M.Alone{_, _, _}:
      {==}

def all_still(things: List<&2, M.Thing>, +map: List<&2, M.Thing>, +new: M.Thing, +h: F.True_(L.all_held(things, map))) -> F.True_(L.all_held(things, M.end(map, new))):
  match things:
    case Nil{}:
      {==}
    case Con{+thing, +rest}:
      F.both(L.held(M.end(map, new), thing), L.all_held(rest, M.end(map, new)), held_still(map, new, thing, F.first(L.held(map, thing), L.all_held(rest, map), h)),
        all_still(rest, map, new, F.second(L.held(map, thing), L.all_held(rest, map), h)))

def all_end(things: List<&2, M.Thing>, +map: List<&2, M.Thing>, +new: M.Thing, +h: F.True_(L.all_held(things, map)), +n: F.True_(L.held(map, new))) ->
    F.True_(L.all_held(M.end(things, new), map)):
  match things:
    case Nil{}:
      F.both(L.held(map, new), True{}, n, {==})
    case Con{+thing, +rest}:
      F.both(L.held(map, thing), L.all_held(M.end(rest, new), map), F.first(L.held(map, thing), L.all_held(rest, map), h),
        all_end(rest, map, new, F.second(L.held(map, thing), L.all_held(rest, map), h), n))

# A new floor in a free place, and a new side on a free line, are apart from the rest. So is
# anything else.

def alone_still(thing: M.Thing, +rest: List<&2, M.Thing>, +new: M.Thing, +before: F.True_(alone(thing, rest)), +free: F.True_(alone(new, thing <> rest))) ->
    F.True_(alone(thing, M.end(rest, new))):
  match thing new:
    case M.Floor{+n, +at} M.Floor{+m, +place}:
      F.not_so(L.floor_at(M.end(rest, M.Floor{m, place}), at), F.from_no(L.floor_at(M.end(rest, M.Floor{m, place}), at), Bool.or(L.floor_at(rest, at), M.same_place(place, at)),
        at_end(rest, M.Floor{m, place}, at), F.neither(L.floor_at(rest, at), M.same_place(place, at), F.isnt(L.floor_at(rest, at), before),
          F.from_no(M.same_place(place, at), M.same_place(at, place), F.place_sym(place, at),
            F.neither_left(M.same_place(at, place), L.floor_at(rest, place), F.isnt(Bool.or(M.same_place(at, place), L.floor_at(rest, place)), free))))))
    case M.Floor{+m, +place} M.Side{+a, +b, +c}:
      F.not_so(L.floor_at(M.end(rest, M.Side{a, b, c}), place), F.from_no(L.floor_at(M.end(rest, M.Side{a, b, c}), place), Bool.or(L.floor_at(rest, place), False{}),
        at_end(rest, M.Side{a, b, c}, place), F.neither(L.floor_at(rest, place), False{}, F.isnt(L.floor_at(rest, place), before), {==})))
    case M.Floor{+m, +place} M.Portal{+a, +b, +c}:
      F.not_so(L.floor_at(M.end(rest, M.Portal{a, b, c}), place), F.from_no(L.floor_at(M.end(rest, M.Portal{a, b, c}), place), Bool.or(L.floor_at(rest, place), False{}),
        at_end(rest, M.Portal{a, b, c}, place), F.neither(L.floor_at(rest, place), False{}, F.isnt(L.floor_at(rest, place), before), {==})))
    case M.Floor{+m, +place} M.Finish{+a, +b, +c}:
      F.not_so(L.floor_at(M.end(rest, M.Finish{a, b, c}), place), F.from_no(L.floor_at(M.end(rest, M.Finish{a, b, c}), place), Bool.or(L.floor_at(rest, place), False{}),
        at_end(rest, M.Finish{a, b, c}, place), F.neither(L.floor_at(rest, place), False{}, F.isnt(L.floor_at(rest, place), before), {==})))
    case M.Floor{+m, +place} M.Start{+a, +b}:
      F.not_so(L.floor_at(M.end(rest, M.Start{a, b}), place), F.from_no(L.floor_at(M.end(rest, M.Start{a, b}), place), Bool.or(L.floor_at(rest, place), False{}),
        at_end(rest, M.Start{a, b}, place), F.neither(L.floor_at(rest, place), False{}, F.isnt(L.floor_at(rest, place), before), {==})))
    case M.Floor{+m, +place} M.Hung{+a, +b, +c, +d}:
      F.not_so(L.floor_at(M.end(rest, M.Hung{a, b, c, d}), place), F.from_no(L.floor_at(M.end(rest, M.Hung{a, b, c, d}), place), Bool.or(L.floor_at(rest, place), False{}),
        at_end(rest, M.Hung{a, b, c, d}, place), F.neither(L.floor_at(rest, place), False{}, F.isnt(L.floor_at(rest, place), before), {==})))
    case M.Floor{+m, +place} M.Alone{+a, +b, +c}:
      F.not_so(L.floor_at(M.end(rest, M.Alone{a, b, c}), place), F.from_no(L.floor_at(M.end(rest, M.Alone{a, b, c}), place), Bool.or(L.floor_at(rest, place), False{}),
        at_end(rest, M.Alone{a, b, c}, place), F.neither(L.floor_at(rest, place), False{}, F.isnt(L.floor_at(rest, place), before), {==})))
    case M.Side{+n, +on, +sort} M.Side{+m, +line, +other}:
      F.not_so(L.side_on(M.end(rest, M.Side{m, line, other}), on), F.from_no(L.side_on(M.end(rest, M.Side{m, line, other}), on), Bool.or(L.side_on(rest, on), M.same_line(line, on)),
        on_end(rest, M.Side{m, line, other}, on), F.neither(L.side_on(rest, on), M.same_line(line, on), F.isnt(L.side_on(rest, on), before),
          F.from_no(M.same_line(line, on), M.same_line(on, line), F.line_sym(line, on),
            F.neither_left(M.same_line(on, line), L.side_on(rest, line), F.isnt(Bool.or(M.same_line(on, line), L.side_on(rest, line)), free))))))
    case M.Side{+m, +on, +s} M.Floor{+a, +b}:
      F.not_so(L.side_on(M.end(rest, M.Floor{a, b}), on), F.from_no(L.side_on(M.end(rest, M.Floor{a, b}), on), Bool.or(L.side_on(rest, on), False{}),
        on_end(rest, M.Floor{a, b}, on), F.neither(L.side_on(rest, on), False{}, F.isnt(L.side_on(rest, on), before), {==})))
    case M.Side{+m, +on, +s} M.Portal{+a, +b, +c}:
      F.not_so(L.side_on(M.end(rest, M.Portal{a, b, c}), on), F.from_no(L.side_on(M.end(rest, M.Portal{a, b, c}), on), Bool.or(L.side_on(rest, on), False{}),
        on_end(rest, M.Portal{a, b, c}, on), F.neither(L.side_on(rest, on), False{}, F.isnt(L.side_on(rest, on), before), {==})))
    case M.Side{+m, +on, +s} M.Finish{+a, +b, +c}:
      F.not_so(L.side_on(M.end(rest, M.Finish{a, b, c}), on), F.from_no(L.side_on(M.end(rest, M.Finish{a, b, c}), on), Bool.or(L.side_on(rest, on), False{}),
        on_end(rest, M.Finish{a, b, c}, on), F.neither(L.side_on(rest, on), False{}, F.isnt(L.side_on(rest, on), before), {==})))
    case M.Side{+m, +on, +s} M.Start{+a, +b}:
      F.not_so(L.side_on(M.end(rest, M.Start{a, b}), on), F.from_no(L.side_on(M.end(rest, M.Start{a, b}), on), Bool.or(L.side_on(rest, on), False{}),
        on_end(rest, M.Start{a, b}, on), F.neither(L.side_on(rest, on), False{}, F.isnt(L.side_on(rest, on), before), {==})))
    case M.Side{+m, +on, +s} M.Hung{+a, +b, +c, +d}:
      F.not_so(L.side_on(M.end(rest, M.Hung{a, b, c, d}), on), F.from_no(L.side_on(M.end(rest, M.Hung{a, b, c, d}), on), Bool.or(L.side_on(rest, on), False{}),
        on_end(rest, M.Hung{a, b, c, d}, on), F.neither(L.side_on(rest, on), False{}, F.isnt(L.side_on(rest, on), before), {==})))
    case M.Side{+m, +on, +s} M.Alone{+a, +b, +c}:
      F.not_so(L.side_on(M.end(rest, M.Alone{a, b, c}), on), F.from_no(L.side_on(M.end(rest, M.Alone{a, b, c}), on), Bool.or(L.side_on(rest, on), False{}),
        on_end(rest, M.Alone{a, b, c}, on), F.neither(L.side_on(rest, on), False{}, F.isnt(L.side_on(rest, on), before), {==})))
    case M.Portal{_, _, _} _:
      {==}
    case M.Finish{_, _, _} _:
      {==}
    case M.Start{_, _} _:
      {==}
    case M.Hung{_, _, _, _} _:
      {==}
    case M.Alone{_, _, _} _:
      {==}

def alone_less(new: M.Thing, +thing: M.Thing, +rest: List<&2, M.Thing>, h: F.True_(alone(new, thing <> rest))) -> F.True_(alone(new, rest)):
  match new:
    case M.Floor{+n, +at}:
      F.not_so(L.floor_at(rest, at), F.neither_right(is_at(thing, at), L.floor_at(rest, at),
        F.to_no(L.floor_at(thing <> rest, at), Bool.or(is_at(thing, at), L.floor_at(rest, at)), at_first(thing, rest, at), F.isnt(L.floor_at(thing <> rest, at), h))))
    case M.Side{+n, +line, +sort}:
      F.not_so(L.side_on(rest, line), F.neither_right(is_on(thing, line), L.side_on(rest, line),
        F.to_no(L.side_on(thing <> rest, line), Bool.or(is_on(thing, line), L.side_on(rest, line)), on_first(thing, rest, line), F.isnt(L.side_on(thing <> rest, line), h))))
    case M.Portal{_, _, _}:
      {==}
    case M.Finish{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}

def alone_none(new: M.Thing) -> F.True_(alone(new, Nil{})):
  match new:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, _, _}:
      {==}
    case M.Portal{_, _, _}:
      {==}
    case M.Finish{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}

def apart_end(things: List<&2, M.Thing>, +new: M.Thing, +h: F.True_(L.apart(things)), +free: F.True_(alone(new, things))) -> F.True_(L.apart(M.end(things, new))):
  match things:
    case Nil{}:
      F.from(L.apart([new]), Bool.and(alone(new, Nil{}), True{}), apart_first(new, Nil{}), F.both(alone(new, Nil{}), True{}, alone_none(new), {==}))
    case Con{+thing, +rest}:
      +parts = {F.to(L.apart(thing <> rest), Bool.and(alone(thing, rest), L.apart(rest)), apart_first(thing, rest), h) : F.True_(Bool.and(alone(thing, rest), L.apart(rest)))}
      F.from(L.apart(thing <> M.end(rest, new)), Bool.and(alone(thing, M.end(rest, new)), L.apart(M.end(rest, new))), apart_first(thing, M.end(rest, new)),
        F.both(alone(thing, M.end(rest, new)), L.apart(M.end(rest, new)), alone_still(thing, rest, new, F.first(alone(thing, rest), L.apart(rest), parts), free),
          apart_end(rest, new, F.second(alone(thing, rest), L.apart(rest), parts), alone_less(new, thing, rest, free))))

# So a map stays in order when something comes to it that has what it needs and a place of its own.
def one_more(+things: List<&2, M.Thing>, +new: M.Thing, +h: F.True_(L.in_order(things)), +held: F.True_(L.held(M.end(things, new), new)), +free: F.True_(alone(new, things))) ->
    F.True_(L.in_order(M.end(things, new))):
  F.both(L.all_held(M.end(things, new), M.end(things, new)), L.apart(M.end(things, new)),
    all_end(things, M.end(things, new), new, all_still(things, things, new, F.first(L.all_held(things, things), L.apart(things), h)), held),
    apart_end(things, new, F.second(L.all_held(things, things), L.apart(things), h), free))

# Nothing but a floor changes which floors there are.
def floors_end(things: List<&2, M.Thing>, +new: M.Thing, +none: {floors_of([new]) == Nil{} : List<&2, M.Thing>}) -> Same_floors(M.end(things, new), things):
  match things:
    case Nil{}:
      none
    case Con{M.Floor{+n, +at}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Floor{n, at} <> m, floors_of(M.end(rest, new)), floors_of(rest), floors_end(rest, new, none))
    case Con{M.Side{_, _, _}, +rest}:
      floors_end(rest, new, none)
    case Con{M.Portal{_, _, _}, +rest}:
      floors_end(rest, new, none)
    case Con{M.Finish{_, _, _}, +rest}:
      floors_end(rest, new, none)
    case Con{M.Start{_, _}, +rest}:
      floors_end(rest, new, none)
    case Con{M.Hung{_, _, _, _}, +rest}:
      floors_end(rest, new, none)
    case Con{M.Alone{_, _, _}, +rest}:
      floors_end(rest, new, none)
