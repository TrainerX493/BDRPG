import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T

# Two ways to change a map that is in order and leave it in order: to change only sorts and states, and
# to take things away.

# THE SHAPE of a thing is what is left without its sort, its state, and where the Start faces.

def shape(thing: M.Thing) -> M.Thing:
  match thing:
    case M.Side{number, on, _}:
      M.Side{number, on, 0n}
    case M.Finish{one, other, _}:
      M.Finish{one, other, 0n}
    case M.Start{floor, _}:
      M.Start{floor, 0n}
    case M.Alone{kind, number, _}:
      M.Alone{kind, number, 0n}
    case thing:
      thing

def shapes(things: List<&2, M.Thing>) -> List<&2, M.Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{thing, rest}:
      shape(thing) <> shapes(rest)

def Same_shapes(-a: List<&2, M.Thing>, -b: List<&2, M.Thing>) -> Data:
  {shapes(a) == shapes(b) : List<&2, M.Thing>}

def shape_floors(things: List<&2, M.Thing>) -> T.Same_floors(shapes(things), things):
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Floor{n, at} <> m, T.floors_of(shapes(rest)), T.floors_of(rest), shape_floors(rest))
    case Con{M.Side{_, _, _}, +rest}:
      shape_floors(rest)
    case Con{M.Portal{_, _, _}, +rest}:
      shape_floors(rest)
    case Con{M.Finish{_, _, _}, +rest}:
      shape_floors(rest)
    case Con{M.Start{_, _}, +rest}:
      shape_floors(rest)
    case Con{M.Hung{_, _, _, _}, +rest}:
      shape_floors(rest)
    case Con{M.Alone{_, _, _}, +rest}:
      shape_floors(rest)

def shape_held(+map: List<&2, M.Thing>, thing: M.Thing) -> {L.held(map, shape(thing)) == L.held(map, thing) : Bool}:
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

def shapes_held(things: List<&2, M.Thing>, +map: List<&2, M.Thing>) -> {L.all_held(shapes(things), map) == L.all_held(things, map) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{+thing, +rest}:
      F.and_same(L.held(map, shape(thing)), L.all_held(shapes(rest), map), L.held(map, thing), L.all_held(rest, map), shape_held(map, thing), shapes_held(rest, map))

def shape_on(things: List<&2, M.Thing>, +line: M.Line) -> {L.side_on(shapes(things), line) == L.side_on(things, line) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Side{+n, +on, +sort}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(M.same_line(on, line), b), L.side_on(shapes(rest), line), L.side_on(rest, line), shape_on(rest, line))
    case Con{M.Floor{_, _}, +rest}:
      shape_on(rest, line)
    case Con{M.Portal{_, _, _}, +rest}:
      shape_on(rest, line)
    case Con{M.Finish{_, _, _}, +rest}:
      shape_on(rest, line)
    case Con{M.Start{_, _}, +rest}:
      shape_on(rest, line)
    case Con{M.Hung{_, _, _, _}, +rest}:
      shape_on(rest, line)
    case Con{M.Alone{_, _, _}, +rest}:
      shape_on(rest, line)

def shape_apart(things: List<&2, M.Thing>) -> {L.apart(shapes(things)) == L.apart(things) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      F.and_same(Bool.not(L.floor_at(shapes(rest), at)), L.apart(shapes(rest)), Bool.not(L.floor_at(rest, at)), L.apart(rest),
        F.not_same(L.floor_at(shapes(rest), at), L.floor_at(rest, at), T.same_at(shapes(rest), rest, at, shape_floors(rest))), shape_apart(rest))
    case Con{M.Side{+n, +on, +sort}, +rest}:
      F.and_same(Bool.not(L.side_on(shapes(rest), on)), L.apart(shapes(rest)), Bool.not(L.side_on(rest, on)), L.apart(rest),
        F.not_same(L.side_on(shapes(rest), on), L.side_on(rest, on), shape_on(rest, on)), shape_apart(rest))
    case Con{M.Portal{_, _, _}, +rest}:
      shape_apart(rest)
    case Con{M.Finish{_, _, _}, +rest}:
      shape_apart(rest)
    case Con{M.Start{_, _}, +rest}:
      shape_apart(rest)
    case Con{M.Hung{_, _, _, _}, +rest}:
      shape_apart(rest)
    case Con{M.Alone{_, _, _}, +rest}:
      shape_apart(rest)

def shape_order(+things: List<&2, M.Thing>) -> {L.in_order(shapes(things)) == L.in_order(things) : Bool}:
  F.and_same(L.all_held(shapes(things), shapes(things)), L.apart(shapes(things)), L.all_held(things, things), L.apart(things),
    Equal.trans(Bool, L.all_held(shapes(things), shapes(things)), L.all_held(things, shapes(things)), L.all_held(things, things),
      shapes_held(things, shapes(things)), T.same_all_held(things, shapes(things), things, shape_floors(things))),
    shape_apart(things))

# A map with the shapes of one that is in order is in order.
def reshaped(+new: List<&2, M.Thing>, +old: List<&2, M.Thing>, +e: Same_shapes(new, old), h: F.True_(L.in_order(old))) -> F.True_(L.in_order(new)):
  F.to(L.in_order(shapes(new)), L.in_order(new), shape_order(new),
    {%Equal.sym(List<&2, M.Thing>, shapes(new), shapes(old), e) : F.True_(L.in_order(_)); F.from(L.in_order(shapes(old)), L.in_order(old), shape_order(old), h) :
      F.True_(L.in_order(shapes(new)))})

# And it has the same floors.
def reshaped_floors(+new: List<&2, M.Thing>, +old: List<&2, M.Thing>, e: Same_shapes(new, old)) -> T.Same_floors(new, old):
  %shape_floors(new) : {_ == T.floors_of(old) : List<&2, M.Thing>}
  %shape_floors(old) : {T.floors_of(shapes(new)) == _ : List<&2, M.Thing>}
  Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => T.floors_of(m), shapes(new), shapes(old), e)

# WHAT IS LEFT of a list when some things go. `stay` says for each whether it stays.

def left_of(things: List<&2, M.Thing>, stay: List<&2, Bool>) -> List<&2, M.Thing>:
  match things stay:
    case Con{thing, rest} Con{keep, stay}:
      M.put(keep, thing, left_of(rest, stay))
    case _ _:
      Nil{}

def left_was(things: List<&2, M.Thing>, stay: List<&2, Bool>, +thing: M.Thing, h: F.True_(L.there(left_of(things, stay), thing))) -> F.True_(L.there(things, thing)):
  match things stay:
    case Nil{} Nil{}:
      h
    case Nil{} Con{_, _}:
      h
    case Con{+t, +rest} Nil{}:
      Empty.absurd(F.True_(L.there(t <> rest, thing)), F.never(h))
    case Con{+t, +rest} Con{True{}, +stay}:
      F.or_one(M.same(t, thing), L.there(left_of(rest, stay), thing), Bool.or(M.same(t, thing), L.there(rest, thing)), h,
        s => F.left(M.same(t, thing), L.there(rest, thing), s), l => F.right(M.same(t, thing), L.there(rest, thing), left_was(rest, stay, thing, l)))
    case Con{+t, +rest} Con{False{}, +stay}:
      F.right(M.same(t, thing), L.there(rest, thing), left_was(rest, stay, thing, h))

def left_at(things: List<&2, M.Thing>, stay: List<&2, Bool>, +place: M.Place, h: F.True_(L.floor_at(left_of(things, stay), place))) -> F.True_(L.floor_at(things, place)):
  match things stay:
    case Nil{} Nil{}:
      h
    case Nil{} Con{_, _}:
      h
    case Con{+t, +rest} Nil{}:
      Empty.absurd(F.True_(L.floor_at(t <> rest, place)), F.never(h))
    case Con{+t, +rest} Con{True{}, +stay}:
      F.from(L.floor_at(t <> rest, place), Bool.or(T.is_at(t, place), L.floor_at(rest, place)), T.at_first(t, rest, place),
        F.or_one(T.is_at(t, place), L.floor_at(left_of(rest, stay), place), Bool.or(T.is_at(t, place), L.floor_at(rest, place)),
          F.to(L.floor_at(t <> left_of(rest, stay), place), Bool.or(T.is_at(t, place), L.floor_at(left_of(rest, stay), place)), T.at_first(t, left_of(rest, stay), place), h),
          s => F.left(T.is_at(t, place), L.floor_at(rest, place), s), l => F.right(T.is_at(t, place), L.floor_at(rest, place), left_at(rest, stay, place, l))))
    case Con{+t, +rest} Con{False{}, +stay}:
      F.from(L.floor_at(t <> rest, place), Bool.or(T.is_at(t, place), L.floor_at(rest, place)), T.at_first(t, rest, place),
        F.right(T.is_at(t, place), L.floor_at(rest, place), left_at(rest, stay, place, h)))

def left_on(things: List<&2, M.Thing>, stay: List<&2, Bool>, +line: M.Line, h: F.True_(L.side_on(left_of(things, stay), line))) -> F.True_(L.side_on(things, line)):
  match things stay:
    case Nil{} Nil{}:
      h
    case Nil{} Con{_, _}:
      h
    case Con{+t, +rest} Nil{}:
      Empty.absurd(F.True_(L.side_on(t <> rest, line)), F.never(h))
    case Con{+t, +rest} Con{True{}, +stay}:
      F.from(L.side_on(t <> rest, line), Bool.or(T.is_on(t, line), L.side_on(rest, line)), T.on_first(t, rest, line),
        F.or_one(T.is_on(t, line), L.side_on(left_of(rest, stay), line), Bool.or(T.is_on(t, line), L.side_on(rest, line)),
          F.to(L.side_on(t <> left_of(rest, stay), line), Bool.or(T.is_on(t, line), L.side_on(left_of(rest, stay), line)), T.on_first(t, left_of(rest, stay), line), h),
          s => F.left(T.is_on(t, line), L.side_on(rest, line), s), l => F.right(T.is_on(t, line), L.side_on(rest, line), left_on(rest, stay, line, l))))
    case Con{+t, +rest} Con{False{}, +stay}:
      F.from(L.side_on(t <> rest, line), Bool.or(T.is_on(t, line), L.side_on(rest, line)), T.on_first(t, rest, line),
        F.right(T.is_on(t, line), L.side_on(rest, line), left_on(rest, stay, line, h)))

def alone_left(thing: M.Thing, +rest: List<&2, M.Thing>, +stay: List<&2, Bool>, h: F.True_(T.alone(thing, rest))) -> F.True_(T.alone(thing, left_of(rest, stay))):
  match thing:
    case M.Floor{+n, +at}:
      +h = h
      F.not_so(L.floor_at(left_of(rest, stay), at), F.deny(L.floor_at(left_of(rest, stay), at), y => F.clash(L.floor_at(rest, at), F.isnt(L.floor_at(rest, at), h), left_at(rest, stay, at, y))))
    case M.Side{+n, +on, +sort}:
      +h = h
      F.not_so(L.side_on(left_of(rest, stay), on), F.deny(L.side_on(left_of(rest, stay), on), y => F.clash(L.side_on(rest, on), F.isnt(L.side_on(rest, on), h), left_on(rest, stay, on, y))))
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

def apart_left(things: List<&2, M.Thing>, stay: List<&2, Bool>, +h: F.True_(L.apart(things))) -> F.True_(L.apart(left_of(things, stay))):
  match things stay:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{_, _}:
      {==}
    case Con{_, _} Nil{}:
      {==}
    case Con{+t, +rest} Con{True{}, +stay}:
      +parts = {F.to(L.apart(t <> rest), Bool.and(T.alone(t, rest), L.apart(rest)), T.apart_first(t, rest), h) : F.True_(Bool.and(T.alone(t, rest), L.apart(rest)))}
      F.from(L.apart(t <> left_of(rest, stay)), Bool.and(T.alone(t, left_of(rest, stay)), L.apart(left_of(rest, stay))), T.apart_first(t, left_of(rest, stay)),
        F.both(T.alone(t, left_of(rest, stay)), L.apart(left_of(rest, stay)), alone_left(t, rest, stay, F.first(T.alone(t, rest), L.apart(rest), parts)),
          apart_left(rest, stay, F.second(T.alone(t, rest), L.apart(rest), parts))))
    case Con{+t, +rest} Con{False{}, +stay}:
      apart_left(rest, stay, F.second(T.alone(t, rest), L.apart(rest), F.to(L.apart(t <> rest), Bool.and(T.alone(t, rest), L.apart(rest)), T.apart_first(t, rest), h)))

def held_left(things: List<&2, M.Thing>, stay: List<&2, Bool>, +map: List<&2, M.Thing>, +h: F.True_(L.all_held(things, map))) -> F.True_(L.all_held(left_of(things, stay), map)):
  match things stay:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{_, _}:
      {==}
    case Con{_, _} Nil{}:
      {==}
    case Con{+t, +rest} Con{True{}, +stay}:
      F.both(L.held(map, t), L.all_held(left_of(rest, stay), map), F.first(L.held(map, t), L.all_held(rest, map), h),
        held_left(rest, stay, map, F.second(L.held(map, t), L.all_held(rest, map), h)))
    case Con{+t, +rest} Con{False{}, +stay}:
      held_left(rest, stay, map, F.second(L.held(map, t), L.all_held(rest, map), h))
