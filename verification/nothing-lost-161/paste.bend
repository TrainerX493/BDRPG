import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T
import ./undo.bend as N

# Paste only adds: floors, then sides, then Steps and Ramps, then portals. One thing that doesn't fit,
# and nothing comes at all.

# Of a map that may have been refused: what was there still is, and it's in order.

def there(map: Maybe<&2, M.Version>, +thing: M.Thing) -> Bool:
  match map:
    case None{}:
      True{}
    case Some{map}:
      L.there(M.things(map), thing)

def order(map: Maybe<&2, M.Version>) -> Bool:
  match map:
    case None{}:
      True{}
    case Some{map}:
      L.in_order(M.things(map))

# FLOORS

def floor_there(taken: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +at: M.Place, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(there(M.lay_floor(taken, M.Version{things, f, s, p}, at), thing)):
  match taken:
    case True{}:
      {==}
    case False{}:
      T.there_still(things, M.Floor{1n+f, at}, thing, h)

def floors_there(places: List<&2, M.Place>, map: Maybe<&2, M.Version>, +thing: M.Thing, h: F.True_(there(map, thing))) -> F.True_(there(M.lay_floors(places, map), thing)):
  match places map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{map}:
      h
    case Con{+at, +rest} Some{M.Version{+things, +f, +s, +p}}:
      floors_there(rest, M.lay_floor(M.stands(things, at), M.Version{things, f, s, p}, at), thing, floor_there(M.stands(things, at), things, f, s, p, at, thing, h))

def floor_order(taken: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +at: M.Place, e: {M.stands(things, at) == taken : Bool}, h: F.True_(L.in_order(things))) ->
    F.True_(order(M.lay_floor(taken, M.Version{things, f, s, p}, at))):
  match taken:
    case True{}:
      {==}
    case False{}:
      T.one_more(things, M.Floor{1n+f, at}, h, {==}, F.not_so(L.floor_at(things, at), F.to_no(M.stands(things, at), L.floor_at(things, at), T.stands_is(things, at), e)))

def floors_order(places: List<&2, M.Place>, map: Maybe<&2, M.Version>, h: F.True_(order(map))) -> F.True_(order(M.lay_floors(places, map))):
  match places map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{map}:
      h
    case Con{+at, +rest} Some{M.Version{+things, +f, +s, +p}}:
      floors_order(rest, M.lay_floor(M.stands(things, at), M.Version{things, f, s, p}, at), floor_order(M.stands(things, at), things, f, s, p, at, {==}, h))

# SIDES

def side_there(same: Bool, other: Bool, floor: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +line: M.Line, +sort: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(there(M.lay_side(same, other, floor, M.Version{things, f, s, p}, line, sort), thing)):
  match same other floor:
    case True{} _ _:
      h
    case False{} False{} True{}:
      T.there_still(things, M.Side{1n+s, line, sort}, thing, h)
    case False{} False{} False{}:
      {==}
    case False{} True{} _:
      {==}

def sides_there(drawn: List<&2, M.Drawn>, map: Maybe<&2, M.Version>, +thing: M.Thing, h: F.True_(there(map, thing))) -> F.True_(there(M.lay_sides(drawn, map), thing)):
  match drawn map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{map}:
      h
    case Con{M.Drawn{+line, +sort}, +rest} Some{M.Version{+things, +f, +s, +p}}:
      sides_there(rest, M.lay_side(M.is_side(things, line, sort), M.on(things, line), M.beside(things, line), M.Version{things, f, s, p}, line, sort), thing,
        side_there(M.is_side(things, line, sort), M.on(things, line), M.beside(things, line), things, f, s, p, line, sort, thing, h))

def side_order(same: Bool, other: Bool, floor: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +line: M.Line, +sort: Nat, a: {M.on(things, line) == other : Bool},
    b: {M.beside(things, line) == floor : Bool}, h: F.True_(L.in_order(things))) -> F.True_(order(M.lay_side(same, other, floor, M.Version{things, f, s, p}, line, sort))):
  match same other floor:
    case True{} _ _:
      h
    case False{} False{} True{}:
      T.one_more(things, M.Side{1n+s, line, sort}, h, T.beside_still(things, M.Side{1n+s, line, sort}, line, F.to(M.beside(things, line), L.beside(things, line), T.beside_is(things, line), b)),
        F.not_so(L.side_on(things, line), F.to_no(M.on(things, line), L.side_on(things, line), T.on_is(things, line), a)))
    case False{} False{} False{}:
      {==}
    case False{} True{} _:
      {==}

def sides_order(drawn: List<&2, M.Drawn>, map: Maybe<&2, M.Version>, h: F.True_(order(map))) -> F.True_(order(M.lay_sides(drawn, map))):
  match drawn map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{map}:
      h
    case Con{M.Drawn{+line, +sort}, +rest} Some{M.Version{+things, +f, +s, +p}}:
      sides_order(rest, M.lay_side(M.is_side(things, line, sort), M.on(things, line), M.beside(things, line), M.Version{things, f, s, p}, line, sort),
        side_order(M.is_side(things, line, sort), M.on(things, line), M.beside(things, line), things, f, s, p, line, sort, {==}, {==}, h))

# THE FLOOR AT A PLACE is on the map.

def maybe_floor(things: List<&2, M.Thing>, number: Maybe<&2, Nat>) -> Bool:
  match number:
    case None{}:
      True{}
    case Some{+number}:
      L.floor(things, number)

def one_further(+first: M.Thing, +rest: List<&2, M.Thing>, number: Maybe<&2, Nat>, h: F.True_(maybe_floor(rest, number))) -> F.True_(maybe_floor(first <> rest, number)):
  match number:
    case None{}:
      {==}
    case Some{+number}:
      F.from(L.floor(first <> rest, number), Bool.or(T.is_floor(first, number), L.floor(rest, number)), T.floor_first(first, rest, number), F.right(T.is_floor(first, number), L.floor(rest, number), h))

def this_or(here: Bool, +n: Nat, +at: M.Place, +rest: List<&2, M.Thing>, +more: Maybe<&2, Nat>, h: F.True_(maybe_floor(M.Floor{n, at} <> rest, more))) ->
    F.True_(maybe_floor(M.Floor{n, at} <> rest, Bool.pick(Maybe<&2, Nat>, here, Some{n}, more))):
  match here:
    case True{}:
      F.left(Nat.is_eq(n, n), L.floor(rest, n), F.eq_refl(n))
    case False{}:
      h

def number_there(things: List<&2, M.Thing>, +place: M.Place) -> F.True_(maybe_floor(things, M.number_at(things, place))):
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      this_or(M.same_place(at, place), n, at, rest, M.number_at(rest, place), one_further(M.Floor{n, at}, rest, M.number_at(rest, place), number_there(rest, place)))
    case Con{M.Side{+a, +b, +c}, +rest}:
      one_further(M.Side{a, b, c}, rest, M.number_at(rest, place), number_there(rest, place))
    case Con{M.Portal{+a, +b, +c}, +rest}:
      one_further(M.Portal{a, b, c}, rest, M.number_at(rest, place), number_there(rest, place))
    case Con{M.Finish{+a, +b, +c}, +rest}:
      one_further(M.Finish{a, b, c}, rest, M.number_at(rest, place), number_there(rest, place))
    case Con{M.Start{+a, +b}, +rest}:
      one_further(M.Start{a, b}, rest, M.number_at(rest, place), number_there(rest, place))
    case Con{M.Hung{+a, +b, +c, +d}, +rest}:
      one_further(M.Hung{a, b, c, d}, rest, M.number_at(rest, place), number_there(rest, place))
    case Con{M.Alone{+a, +b, +c}, +rest}:
      one_further(M.Alone{a, b, c}, rest, M.number_at(rest, place), number_there(rest, place))

# STEPS AND RAMPS

def finish_there(from: Maybe<&2, Nat>, to: Maybe<&2, Nat>, copied: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +sort: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(there(M.lay_finish(from, to, copied, M.Version{things, f, s, p}, sort), thing)):
  match from to copied:
    case Some{+a} Some{+b} True{}:
      T.there_still(things, M.Finish{a, b, sort}, thing, h)
    case Some{_} Some{_} False{}:
      {==}
    case Some{_} None{} _:
      {==}
    case None{} _ _:
      {==}

def finishes_there(ways: List<&2, M.Way>, map: Maybe<&2, M.Version>, +copied: List<&2, M.Place>, +thing: M.Thing, h: F.True_(there(map, thing))) ->
    F.True_(there(M.lay_finishes(ways, map, copied), thing)):
  match ways map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{map}:
      h
    case Con{M.Way{+from, +to, +sort}, +rest} Some{M.Version{+things, +f, +s, +p}}:
      +both = Bool.and(M.one_of(copied, from), M.one_of(copied, to))
      finishes_there(rest, M.lay_finish(M.number_at(things, from), M.number_at(things, to), both, M.Version{things, f, s, p}, sort), copied, thing,
        finish_there(M.number_at(things, from), M.number_at(things, to), both, things, f, s, p, sort, thing, h))

def finish_order(from: Maybe<&2, Nat>, to: Maybe<&2, Nat>, copied: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +sort: Nat, a: F.True_(maybe_floor(things, from)),
    b: F.True_(maybe_floor(things, to)), h: F.True_(L.in_order(things))) -> F.True_(order(M.lay_finish(from, to, copied, M.Version{things, f, s, p}, sort))):
  match from to copied:
    case Some{+one} Some{+other} True{}:
      T.one_more(things, M.Finish{one, other, sort}, h, T.both_still(things, M.Finish{one, other, sort}, one, other, F.both(L.floor(things, one), L.floor(things, other), a, b)), {==})
    case Some{_} Some{_} False{}:
      {==}
    case Some{_} None{} _:
      {==}
    case None{} _ _:
      {==}

def finishes_order(ways: List<&2, M.Way>, map: Maybe<&2, M.Version>, +copied: List<&2, M.Place>, h: F.True_(order(map))) -> F.True_(order(M.lay_finishes(ways, map, copied))):
  match ways map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{map}:
      h
    case Con{M.Way{+from, +to, +sort}, +rest} Some{M.Version{+things, +f, +s, +p}}:
      +both = Bool.and(M.one_of(copied, from), M.one_of(copied, to))
      finishes_order(rest, M.lay_finish(M.number_at(things, from), M.number_at(things, to), both, M.Version{things, f, s, p}, sort), copied,
        finish_order(M.number_at(things, from), M.number_at(things, to), both, things, f, s, p, sort, number_there(things, from), number_there(things, to), h))

# PORTALS

def portal_there(from: Maybe<&2, Nat>, to: Maybe<&2, Nat>, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(there(M.lay_portal(from, to, M.Version{things, f, s, p}), thing)):
  match from to:
    case Some{+a} Some{+b}:
      T.there_still(things, M.Portal{1n+p, a, b}, thing, h)
    case Some{_} None{}:
      {==}
    case None{} _:
      {==}

def portals_there(ways: List<&2, M.Way>, map: Maybe<&2, M.Version>, +thing: M.Thing, h: F.True_(there(map, thing))) -> F.True_(there(M.lay_portals(ways, map), thing)):
  match ways map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{map}:
      h
    case Con{M.Way{+from, +to, _}, +rest} Some{M.Version{+things, +f, +s, +p}}:
      portals_there(rest, M.lay_portal(M.number_at(things, from), M.number_at(things, to), M.Version{things, f, s, p}), thing,
        portal_there(M.number_at(things, from), M.number_at(things, to), things, f, s, p, thing, h))

def portal_order(from: Maybe<&2, Nat>, to: Maybe<&2, Nat>, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, a: F.True_(maybe_floor(things, from)), b: F.True_(maybe_floor(things, to)),
    h: F.True_(L.in_order(things))) -> F.True_(order(M.lay_portal(from, to, M.Version{things, f, s, p}))):
  match from to:
    case Some{+one} Some{+other}:
      T.one_more(things, M.Portal{1n+p, one, other}, h, T.both_still(things, M.Portal{1n+p, one, other}, one, other, F.both(L.floor(things, one), L.floor(things, other), a, b)), {==})
    case Some{_} None{}:
      {==}
    case None{} _:
      {==}

def portals_order(ways: List<&2, M.Way>, map: Maybe<&2, M.Version>, h: F.True_(order(map))) -> F.True_(order(M.lay_portals(ways, map))):
  match ways map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{map}:
      h
    case Con{M.Way{+from, +to, _}, +rest} Some{M.Version{+things, +f, +s, +p}}:
      portals_order(rest, M.lay_portal(M.number_at(things, from), M.number_at(things, to), M.Version{things, f, s, p}),
        portal_order(M.number_at(things, from), M.number_at(things, to), things, f, s, p, number_there(things, from), number_there(things, to), h))

# THE WHOLE PASTE

def result_there(new: Maybe<&2, M.Version>, +now: M.Version, +thing: M.Thing, h: F.True_(L.there(M.things(now), thing)), n: F.True_(there(new, thing))) -> F.True_(L.there(N.result(new, now), thing)):
  match new:
    case None{}:
      h
    case Some{_}:
      n

def result_order(new: Maybe<&2, M.Version>, +now: M.Version, h: F.True_(L.in_order(M.things(now))), n: F.True_(order(new))) -> F.True_(L.in_order(N.result(new, now))):
  match new:
    case None{}:
      h
    case Some{_}:
      n

def paste_there(+floors: List<&2, M.Place>, +sides: List<&2, M.Drawn>, +finishes: List<&2, M.Way>, +portals: List<&2, M.Way>, +map: M.Version, +thing: M.Thing, h: F.True_(L.there(M.things(map), thing))) ->
    F.True_(there(M.lay_portals(portals, M.lay_finishes(finishes, M.lay_sides(sides, M.lay_floors(floors, Some{map})), floors)), thing)):
  portals_there(portals, M.lay_finishes(finishes, M.lay_sides(sides, M.lay_floors(floors, Some{map})), floors), thing,
    finishes_there(finishes, M.lay_sides(sides, M.lay_floors(floors, Some{map})), floors, thing,
      sides_there(sides, M.lay_floors(floors, Some{map}), thing, floors_there(floors, Some{map}, thing, h))))

def paste_order(+floors: List<&2, M.Place>, +sides: List<&2, M.Drawn>, +finishes: List<&2, M.Way>, +portals: List<&2, M.Way>, +map: M.Version, h: F.True_(L.in_order(M.things(map)))) ->
    F.True_(order(M.lay_portals(portals, M.lay_finishes(finishes, M.lay_sides(sides, M.lay_floors(floors, Some{map})), floors)))):
  portals_order(portals, M.lay_finishes(finishes, M.lay_sides(sides, M.lay_floors(floors, Some{map})), floors),
    finishes_order(finishes, M.lay_sides(sides, M.lay_floors(floors, Some{map})), floors, sides_order(sides, M.lay_floors(floors, Some{map}), floors_order(floors, Some{map}, h))))
