import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T
import ./tools.bend as W

# Floors that come to another height, and their sides. A side either still has a floor where it is, or
# it has one where it goes. It isn't left behind, and it isn't taken from a floor that stays.

def lift_floor(thing: M.Thing, +before: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat) -> M.Thing:
  match thing:
    case M.Floor{n, at}:
      M.Floor{n, M.lifted(at, before, cells, height)}
    case thing:
      thing

def lift_side(thing: M.Thing, +floors: List<&2, M.Thing>, +height: Nat) -> M.Thing:
  match thing:
    case M.Side{n, +line, sort}:
      M.Side{n, Bool.pick(M.Line, M.beside(floors, line), line, M.raise(line, height)), sort}
    case thing:
      thing

def lift_floor_first(thing: M.Thing, +rest: List<&2, M.Thing>, +before: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat) ->
    {M.lift_floors(thing <> rest, before, cells, height) == lift_floor(thing, before, cells, height) <> M.lift_floors(rest, before, cells, height) : List<&2, M.Thing>}:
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

def lift_side_first(thing: M.Thing, +rest: List<&2, M.Thing>, +floors: List<&2, M.Thing>, +height: Nat) ->
    {M.lift_sides(thing <> rest, floors, height) == lift_side(thing, floors, height) <> M.lift_sides(rest, floors, height) : List<&2, M.Thing>}:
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

def floors_there(things: List<&2, M.Thing>, +before: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(L.there(M.lift_floors(things, before, cells, height), lift_floor(thing, before, cells, height))):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(False{}), F.never(h))
    case Con{+first, +rest}:
      %Equal.sym(List<&2, M.Thing>, M.lift_floors(first <> rest, before, cells, height), lift_floor(first, before, cells, height) <> M.lift_floors(rest, before, cells, height),
        lift_floor_first(first, rest, before, cells, height)) : F.True_(L.there(_, lift_floor(thing, before, cells, height)))
      W.one_by_one(first, rest, thing, lift_floor(first, before, cells, height), M.lift_floors(rest, before, cells, height), lift_floor(thing, before, cells, height), h,
        s => {%F.thing_true(first, thing, s) : F.True_(M.same(lift_floor(first, before, cells, height), lift_floor(_, before, cells, height))); F.thing_refl(lift_floor(first, before, cells, height)) :
          F.True_(M.same(lift_floor(first, before, cells, height), lift_floor(thing, before, cells, height)))},
        l => floors_there(rest, before, cells, height, thing, l))

def sides_there(things: List<&2, M.Thing>, +floors: List<&2, M.Thing>, +height: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(L.there(M.lift_sides(things, floors, height), lift_side(thing, floors, height))):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(False{}), F.never(h))
    case Con{+first, +rest}:
      %Equal.sym(List<&2, M.Thing>, M.lift_sides(first <> rest, floors, height), lift_side(first, floors, height) <> M.lift_sides(rest, floors, height), lift_side_first(first, rest, floors, height)) :
        F.True_(L.there(_, lift_side(thing, floors, height)))
      W.one_by_one(first, rest, thing, lift_side(first, floors, height), M.lift_sides(rest, floors, height), lift_side(thing, floors, height), h,
        s => {%F.thing_true(first, thing, s) : F.True_(M.same(lift_side(first, floors, height), lift_side(_, floors, height))); F.thing_refl(lift_side(first, floors, height)) :
          F.True_(M.same(lift_side(first, floors, height), lift_side(thing, floors, height)))},
        l => sides_there(rest, floors, height, thing, l))

def lift_side_floors(things: List<&2, M.Thing>, +floors: List<&2, M.Thing>, +height: Nat) -> T.Same_floors(M.lift_sides(things, floors, height), things):
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Floor{n, at} <> m, T.floors_of(M.lift_sides(rest, floors, height)), T.floors_of(rest), lift_side_floors(rest, floors, height))
    case Con{M.Side{_, _, _}, +rest}:
      lift_side_floors(rest, floors, height)
    case Con{M.Portal{_, _, _}, +rest}:
      lift_side_floors(rest, floors, height)
    case Con{M.Finish{_, _, _}, +rest}:
      lift_side_floors(rest, floors, height)
    case Con{M.Start{_, _}, +rest}:
      lift_side_floors(rest, floors, height)
    case Con{M.Hung{_, _, _, _}, +rest}:
      lift_side_floors(rest, floors, height)
    case Con{M.Alone{_, _, _}, +rest}:
      lift_side_floors(rest, floors, height)

# A floor that comes to another height keeps its number.
def lift_floor_floor(things: List<&2, M.Thing>, +before: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +number: Nat) ->
    {L.floor(M.lift_floors(things, before, cells, height), number) == L.floor(things, number) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(Nat.is_eq(n, number), b), L.floor(M.lift_floors(rest, before, cells, height), number), L.floor(rest, number),
        lift_floor_floor(rest, before, cells, height, number))
    case Con{M.Side{_, _, _}, +rest}:
      lift_floor_floor(rest, before, cells, height, number)
    case Con{M.Portal{_, _, _}, +rest}:
      lift_floor_floor(rest, before, cells, height, number)
    case Con{M.Finish{_, _, _}, +rest}:
      lift_floor_floor(rest, before, cells, height, number)
    case Con{M.Start{_, _}, +rest}:
      lift_floor_floor(rest, before, cells, height, number)
    case Con{M.Hung{_, _, _, _}, +rest}:
      lift_floor_floor(rest, before, cells, height, number)
    case Con{M.Alone{_, _, _}, +rest}:
      lift_floor_floor(rest, before, cells, height, number)

# WHERE A FLOOR WAS, there is one now, or there's one at the painted height of that cell.

def came(comes: Bool, +x: Nat, +z: Nat, +h: Nat, +height: Nat, +rest: List<&2, M.Thing>) ->
    F.True_(Bool.or(Bool.or(M.same_place(Bool.pick(M.Place, comes, M.Place{x, z, height}, M.Place{x, z, h}), M.Place{x, z, h}), M.stands(rest, M.Place{x, z, h})),
      Bool.or(M.same_place(Bool.pick(M.Place, comes, M.Place{x, z, height}, M.Place{x, z, h}), M.Place{x, z, height}), M.stands(rest, M.Place{x, z, height})))):
  match comes:
    case True{}:
      F.right(Bool.or(M.same_place(M.Place{x, z, height}, M.Place{x, z, h}), M.stands(rest, M.Place{x, z, h})),
        Bool.or(M.same_place(M.Place{x, z, height}, M.Place{x, z, height}), M.stands(rest, M.Place{x, z, height})),
        F.left(M.same_place(M.Place{x, z, height}, M.Place{x, z, height}), M.stands(rest, M.Place{x, z, height}), F.place_refl(M.Place{x, z, height})))
    case False{}:
      F.left(Bool.or(M.same_place(M.Place{x, z, h}, M.Place{x, z, h}), M.stands(rest, M.Place{x, z, h})),
        Bool.or(M.same_place(M.Place{x, z, h}, M.Place{x, z, height}), M.stands(rest, M.Place{x, z, height})),
        F.left(M.same_place(M.Place{x, z, h}, M.Place{x, z, h}), M.stands(rest, M.Place{x, z, h}), F.place_refl(M.Place{x, z, h})))

def more_or(+p: Bool, +q: Bool, +a: Bool, +b: Bool, h: F.True_(Bool.or(a, b))) -> F.True_(Bool.or(Bool.or(p, a), Bool.or(q, b))):
  F.or_one(a, b, Bool.or(Bool.or(p, a), Bool.or(q, b)), h,
    x => F.left(Bool.or(p, a), Bool.or(q, b), F.right(p, a, x)), y => F.right(Bool.or(p, a), Bool.or(q, b), F.right(q, b, y)))

def came_from(+at: M.Place, +x: Nat, +z: Nat, +h: Nat, +height: Nat, +rest: List<&2, M.Thing>, +before: List<&2, M.Thing>, +cells: List<&2, M.Cell>,
    s: F.True_(M.same_place(at, M.Place{x, z, h}))) ->
    F.True_(Bool.or(Bool.or(M.same_place(M.lifted(at, before, cells, height), M.Place{x, z, h}), M.stands(rest, M.Place{x, z, h})),
      Bool.or(M.same_place(M.lifted(at, before, cells, height), M.Place{x, z, height}), M.stands(rest, M.Place{x, z, height})))):
  %Equal.sym(M.Place, at, M.Place{x, z, h}, F.place_true(at, M.Place{x, z, h}, s)) :
    F.True_(Bool.or(Bool.or(M.same_place(M.lifted(_, before, cells, height), M.Place{x, z, h}), M.stands(rest, M.Place{x, z, h})),
      Bool.or(M.same_place(M.lifted(_, before, cells, height), M.Place{x, z, height}), M.stands(rest, M.Place{x, z, height}))))
  came(Bool.and(M.covers(cells, x, z), Bool.and(M.near(h, height), Bool.not(M.stands(before, M.Place{x, z, height})))), x, z, h, height, rest)

def goes(things: List<&2, M.Thing>, +before: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +x: Nat, +z: Nat, +h: Nat,
    here: F.True_(M.stands(things, M.Place{x, z, h}))) ->
    F.True_(Bool.or(M.stands(M.lift_floors(things, before, cells, height), M.Place{x, z, h}), M.stands(M.lift_floors(things, before, cells, height), M.Place{x, z, height}))):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(False{}), F.never(here))
    case Con{M.Floor{+n, +at}, +rest}:
      +up = M.lift_floors(rest, before, cells, height)
      +new = M.lifted(at, before, cells, height)
      F.or_one(M.same_place(at, M.Place{x, z, h}), M.stands(rest, M.Place{x, z, h}),
        Bool.or(Bool.or(M.same_place(new, M.Place{x, z, h}), M.stands(up, M.Place{x, z, h})), Bool.or(M.same_place(new, M.Place{x, z, height}), M.stands(up, M.Place{x, z, height}))),
        here, s => came_from(at, x, z, h, height, up, before, cells, s),
        l => more_or(M.same_place(new, M.Place{x, z, h}), M.same_place(new, M.Place{x, z, height}), M.stands(up, M.Place{x, z, h}), M.stands(up, M.Place{x, z, height}),
          goes(rest, before, cells, height, x, z, h, l)))
    case Con{M.Side{_, _, _}, +rest}:
      goes(rest, before, cells, height, x, z, h, here)
    case Con{M.Portal{_, _, _}, +rest}:
      goes(rest, before, cells, height, x, z, h, here)
    case Con{M.Finish{_, _, _}, +rest}:
      goes(rest, before, cells, height, x, z, h, here)
    case Con{M.Start{_, _}, +rest}:
      goes(rest, before, cells, height, x, z, h, here)
    case Con{M.Hung{_, _, _, _}, +rest}:
      goes(rest, before, cells, height, x, z, h, here)
    case Con{M.Alone{_, _, _}, +rest}:
      goes(rest, before, cells, height, x, z, h, here)

def two_sides(+a: Bool, +b: Bool, +here: Bool, +there: Bool, +up: Bool, +over: Bool, was: F.True_(Bool.or(a, b)), +none: F.False_(Bool.or(here, there)),
    x: F.True_(a) -> F.True_(Bool.or(here, up)), y: F.True_(b) -> F.True_(Bool.or(there, over))) -> F.True_(Bool.or(up, over)):
  F.or_one(a, b, Bool.or(up, over), was, w => F.left(up, over, F.either(here, up, x(w), F.neither_left(here, there, none))),
    w => F.right(up, over, F.either(there, over, y(w), F.neither_right(here, there, none))))

# So a side that had a floor has one where the model puts it.
def side_goes.if(stays: Bool, +things: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, line: M.Line,
    e: {M.beside(M.lift_floors(things, things, cells, height), line) == stays : Bool}, was: F.True_(M.beside(things, line))) ->
    F.True_(M.beside(M.lift_floors(things, things, cells, height), Bool.pick(M.Line, stays, line, M.raise(line, height)))):
  match stays line:
    case True{} line:
      e
    case False{} M.Line{+x, +z, +h, west}:
      match x z west:
        case 0n +z True{}:
          +up = M.lift_floors(things, things, cells, height)
          F.either(M.stands(up, M.Place{0n, z, h}), M.stands(up, M.Place{0n, z, height}), goes(things, things, cells, height, 0n, z, h, was), e)
        case 1n+(+x) +z True{}:
          +e = e
          +up = M.lift_floors(things, things, cells, height)
          two_sides(M.stands(things, M.Place{1n+x, z, h}), M.stands(things, M.Place{x, z, h}), M.stands(up, M.Place{1n+x, z, h}), M.stands(up, M.Place{x, z, h}),
            M.stands(up, M.Place{1n+x, z, height}), M.stands(up, M.Place{x, z, height}), was, e,
            w => goes(things, things, cells, height, 1n+x, z, h, w), w => goes(things, things, cells, height, x, z, h, w))
        case +x 0n False{}:
          +up = M.lift_floors(things, things, cells, height)
          F.either(M.stands(up, M.Place{x, 0n, h}), M.stands(up, M.Place{x, 0n, height}), goes(things, things, cells, height, x, 0n, h, was), e)
        case +x 1n+(+z) False{}:
          +e = e
          +up = M.lift_floors(things, things, cells, height)
          two_sides(M.stands(things, M.Place{x, 1n+z, h}), M.stands(things, M.Place{x, z, h}), M.stands(up, M.Place{x, 1n+z, h}), M.stands(up, M.Place{x, z, h}),
            M.stands(up, M.Place{x, 1n+z, height}), M.stands(up, M.Place{x, z, height}), was, e,
            w => goes(things, things, cells, height, x, 1n+z, h, w), w => goes(things, things, cells, height, x, z, h, w))

def side_goes(+things: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +line: M.Line, was: F.True_(L.beside(things, line))) ->
    F.True_(L.beside(M.lift_floors(things, things, cells, height), Bool.pick(M.Line, M.beside(M.lift_floors(things, things, cells, height), line), line, M.raise(line, height)))):
  +up = M.lift_floors(things, things, cells, height)
  +new = Bool.pick(M.Line, M.beside(up, line), line, M.raise(line, height))
  F.to(M.beside(up, new), L.beside(up, new), T.beside_is(up, new),
    side_goes.if(M.beside(up, line), things, cells, height, line, {==}, F.from(M.beside(things, line), L.beside(things, line), T.beside_is(things, line), was)))

# LAW 3. Everything still has what it needs.

def both_numbers(+things: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +one: Nat, +other: Nat, h: F.True_(Bool.and(L.floor(things, one), L.floor(things, other)))) ->
    F.True_(Bool.and(L.floor(M.lift_floors(things, things, cells, height), one), L.floor(M.lift_floors(things, things, cells, height), other))):
  +up = M.lift_floors(things, things, cells, height)
  F.from(Bool.and(L.floor(up, one), L.floor(up, other)), Bool.and(L.floor(things, one), L.floor(things, other)),
    F.and_same(L.floor(up, one), L.floor(up, other), L.floor(things, one), L.floor(things, other), lift_floor_floor(things, things, cells, height, one), lift_floor_floor(things, things, cells, height, other)), h)

def one_held(thing: M.Thing, +things: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, h: F.True_(L.held(things, thing))) ->
    F.True_(L.held(M.lift_floors(things, things, cells, height), lift_side(lift_floor(thing, things, cells, height), M.lift_floors(things, things, cells, height), height))):
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, +line, _}:
      side_goes(things, cells, height, line, h)
    case M.Portal{_, +from, +to}:
      both_numbers(things, cells, height, from, to, h)
    case M.Finish{+one, +other, _}:
      both_numbers(things, cells, height, one, other, h)
    case M.Start{+floor, _}:
      F.from(L.floor(M.lift_floors(things, things, cells, height), floor), L.floor(things, floor), lift_floor_floor(things, things, cells, height, floor), h)
    case M.Hung{_, _, +floor, _}:
      F.from(L.floor(M.lift_floors(things, things, cells, height), floor), L.floor(things, floor), lift_floor_floor(things, things, cells, height, floor), h)
    case M.Alone{_, _, _}:
      {==}

def lifted_first(+first: M.Thing, +rest: List<&2, M.Thing>, +before: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +floors: List<&2, M.Thing>) ->
    {M.lift_sides(M.lift_floors(first <> rest, before, cells, height), floors, height) ==
      lift_side(lift_floor(first, before, cells, height), floors, height) <> M.lift_sides(M.lift_floors(rest, before, cells, height), floors, height) : List<&2, M.Thing>}:
  %Equal.sym(List<&2, M.Thing>, M.lift_floors(first <> rest, before, cells, height), lift_floor(first, before, cells, height) <> M.lift_floors(rest, before, cells, height),
    lift_floor_first(first, rest, before, cells, height)) :
    {M.lift_sides(_, floors, height) == lift_side(lift_floor(first, before, cells, height), floors, height) <> M.lift_sides(M.lift_floors(rest, before, cells, height), floors, height) : List<&2, M.Thing>}
  lift_side_first(lift_floor(first, before, cells, height), M.lift_floors(rest, before, cells, height), floors, height)

def all_lifted(some: List<&2, M.Thing>, +things: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +h: F.True_(L.all_held(some, things))) ->
    F.True_(L.all_held(M.lift_sides(M.lift_floors(some, things, cells, height), M.lift_floors(things, things, cells, height), height), M.lift_floors(things, things, cells, height))):
  match some:
    case Nil{}:
      {==}
    case Con{+first, +rest}:
      +up = M.lift_floors(things, things, cells, height)
      +new = lift_side(lift_floor(first, things, cells, height), up, height)
      +more = M.lift_sides(M.lift_floors(rest, things, cells, height), up, height)
      %Equal.sym(List<&2, M.Thing>, M.lift_sides(M.lift_floors(first <> rest, things, cells, height), up, height), new <> more, lifted_first(first, rest, things, cells, height, up)) :
        F.True_(L.all_held(_, up))
      F.both(L.held(up, new), L.all_held(more, up), one_held(first, things, cells, height, F.first(L.held(things, first), L.all_held(rest, things), h)),
        all_lifted(rest, things, cells, height, F.second(L.held(things, first), L.all_held(rest, things), h)))

# And nothing is in one place twice: the model refuses that.

def not_both(a: Bool, -b: Bool) -> {Bool.or(a, Bool.not(b)) == Bool.not(Bool.and(Bool.not(a), b)) : Bool}:
  match a:
    case True{}:
      {==}
    case False{}:
      {==}

def crowded_is(things: List<&2, M.Thing>) -> {M.crowded(things) == Bool.not(L.apart(things)) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      %not_both(L.floor_at(rest, at), L.apart(rest)) : {Bool.or(M.stands(rest, at), M.crowded(rest)) == _ : Bool}
      F.or_same(M.stands(rest, at), M.crowded(rest), L.floor_at(rest, at), Bool.not(L.apart(rest)), T.stands_is(rest, at), crowded_is(rest))
    case Con{M.Side{+n, +line, +sort}, +rest}:
      %not_both(L.side_on(rest, line), L.apart(rest)) : {Bool.or(M.on(rest, line), M.crowded(rest)) == _ : Bool}
      F.or_same(M.on(rest, line), M.crowded(rest), L.side_on(rest, line), Bool.not(L.apart(rest)), T.on_is(rest, line), crowded_is(rest))
    case Con{M.Portal{_, _, _}, +rest}:
      crowded_is(rest)
    case Con{M.Finish{_, _, _}, +rest}:
      crowded_is(rest)
    case Con{M.Start{_, _}, +rest}:
      crowded_is(rest)
    case Con{M.Hung{_, _, _, _}, +rest}:
      crowded_is(rest)
    case Con{M.Alone{_, _, _}, +rest}:
      crowded_is(rest)

def twice_not(b: Bool, h: F.False_(Bool.not(b))) -> F.True_(b):
  match b:
    case True{}:
      {==}
    case False{}:
      Equal.sym(Bool, True{}, False{}, h)

def lift_order(+things: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, h: F.True_(L.in_order(things)),
    c: F.False_(M.crowded(M.lift_sides(M.lift_floors(things, things, cells, height), M.lift_floors(things, things, cells, height), height)))) ->
    F.True_(L.in_order(M.lift_sides(M.lift_floors(things, things, cells, height), M.lift_floors(things, things, cells, height), height))):
  +up = M.lift_floors(things, things, cells, height)
  +all = M.lift_sides(up, up, height)
  F.both(L.all_held(all, all), L.apart(all),
    F.from(L.all_held(all, all), L.all_held(all, up), T.same_all_held(all, all, up, lift_side_floors(up, up, height)), all_lifted(things, things, cells, height, F.first(L.all_held(things, things), L.apart(things), h))),
    twice_not(L.apart(all), F.to_no(M.crowded(all), Bool.not(L.apart(all)), crowded_is(all), c)))
