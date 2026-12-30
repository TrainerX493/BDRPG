import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T
import ./tools.bend as W
import ./lift.bend as U
import ./undo.bend as N

# Floor, and a Fill that adds floors: floors come up or down with their sides, new ones come where none
# is, and the connections of the painted floors get the finish.

# NEW FLOORS

def add_one(taken: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +at: M.Place, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(L.there(M.things(M.add_floor(taken, M.Version{things, f, s, p}, at)), thing)):
  match taken:
    case True{}:
      h
    case False{}:
      T.there_still(things, M.Floor{1n+f, at}, thing, h)

def add_there(cells: List<&2, M.Cell>, map: M.Version, +height: Nat, +thing: M.Thing, h: F.True_(L.there(M.things(map), thing))) ->
    F.True_(L.there(M.things(M.add_floors(cells, map, height)), thing)):
  match cells map:
    case Nil{} map:
      h
    case Con{M.Cell{+x, +z}, +rest} M.Version{+things, +f, +s, +p}:
      add_there(rest, M.add_floor(M.stands(things, M.Place{x, z, height}), M.Version{things, f, s, p}, M.Place{x, z, height}), height, thing,
        add_one(M.stands(things, M.Place{x, z, height}), things, f, s, p, M.Place{x, z, height}, thing, h))

def add_order.if(taken: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +at: M.Place, e: {M.stands(things, at) == taken : Bool}, h: F.True_(L.in_order(things))) ->
    F.True_(L.in_order(M.things(M.add_floor(taken, M.Version{things, f, s, p}, at)))):
  match taken:
    case True{}:
      h
    case False{}:
      T.one_more(things, M.Floor{1n+f, at}, h, {==}, F.not_so(L.floor_at(things, at), F.to_no(M.stands(things, at), L.floor_at(things, at), T.stands_is(things, at), e)))

def add_order(cells: List<&2, M.Cell>, map: M.Version, +height: Nat, h: F.True_(L.in_order(M.things(map)))) -> F.True_(L.in_order(M.things(M.add_floors(cells, map, height)))):
  match cells map:
    case Nil{} map:
      h
    case Con{M.Cell{+x, +z}, +rest} M.Version{+things, +f, +s, +p}:
      add_order(rest, M.add_floor(M.stands(things, M.Place{x, z, height}), M.Version{things, f, s, p}, M.Place{x, z, height}), height,
        add_order.if(M.stands(things, M.Place{x, z, height}), things, f, s, p, M.Place{x, z, height}, {==}, h))

# New floors at the painted height change nothing about what holds a side at any other height. So the
# law, which asks after they came, and the model, which asked before, agree on which sides go along.

def elsewhere(+y: Nat, +w: Nat, +height: Nat, +x: Nat, +z: Nat, +h: Nat, no: F.False_(Nat.is_eq(height, h))) -> F.False_(M.same_place(M.Place{y, w, height}, M.Place{x, z, h})):
  %Equal.sym(Bool, Nat.is_eq(height, h), False{}, no) : F.False_(Bool.and(Nat.is_eq(y, x), Bool.and(Nat.is_eq(w, z), _)))
  %Equal.sym(Bool, Bool.and(Nat.is_eq(w, z), False{}), False{}, F.and_none(Nat.is_eq(w, z))) : F.False_(Bool.and(Nat.is_eq(y, x), _))
  F.and_none(Nat.is_eq(y, x))

def added_at(taken: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +at: M.Place, +place: M.Place, no: F.False_(M.same_place(at, place))) ->
    {L.floor_at(M.things(M.add_floor(taken, M.Version{things, f, s, p}, at)), place) == L.floor_at(things, place) : Bool}:
  match taken:
    case True{}:
      {==}
    case False{}:
      Equal.trans(Bool, L.floor_at(M.end(things, M.Floor{1n+f, at}), place), Bool.or(L.floor_at(things, place), M.same_place(at, place)), L.floor_at(things, place),
        T.at_end(things, M.Floor{1n+f, at}, place),
        {%Equal.sym(Bool, M.same_place(at, place), False{}, no) : {Bool.or(L.floor_at(things, place), _) == L.floor_at(things, place) : Bool}; F.or_none(L.floor_at(things, place)) :
          {Bool.or(L.floor_at(things, place), M.same_place(at, place)) == L.floor_at(things, place) : Bool}})

def new_floors(cells: List<&2, M.Cell>, map: M.Version, +height: Nat, +x: Nat, +z: Nat, +h: Nat, +no: F.False_(Nat.is_eq(height, h))) ->
    {L.floor_at(M.things(M.add_floors(cells, map, height)), M.Place{x, z, h}) == L.floor_at(M.things(map), M.Place{x, z, h}) : Bool}:
  match cells map:
    case Nil{} map:
      {==}
    case Con{M.Cell{+y, +w}, +rest} M.Version{+things, +f, +s, +p}:
      +next = M.add_floor(M.stands(things, M.Place{y, w, height}), M.Version{things, f, s, p}, M.Place{y, w, height})
      Equal.trans(Bool, L.floor_at(M.things(M.add_floors(rest, next, height)), M.Place{x, z, h}), L.floor_at(M.things(next), M.Place{x, z, h}), L.floor_at(things, M.Place{x, z, h}),
        new_floors(rest, next, height, x, z, h, no), added_at(M.stands(things, M.Place{y, w, height}), things, f, s, p, M.Place{y, w, height}, M.Place{x, z, h}, elsewhere(y, w, height, x, z, h, no)))

def high(line: M.Line) -> Nat:
  match line:
    case M.Line{_, _, h, _}:
      h

def new_beside(+cells: List<&2, M.Cell>, +map: M.Version, +height: Nat, line: M.Line, +no: F.False_(Nat.is_eq(height, high(line)))) ->
    {L.beside(M.things(M.add_floors(cells, map, height)), line) == L.beside(M.things(map), line) : Bool}:
  match line:
    case M.Line{+x, +z, +h, west}:
      match x z west:
        case 0n +z True{}:
          new_floors(cells, map, height, 0n, z, h, no)
        case 1n+(+x) +z True{}:
          +new = M.things(M.add_floors(cells, map, height))
          F.or_same(L.floor_at(new, M.Place{1n+x, z, h}), L.floor_at(new, M.Place{x, z, h}), L.floor_at(M.things(map), M.Place{1n+x, z, h}), L.floor_at(M.things(map), M.Place{x, z, h}),
            new_floors(cells, map, height, 1n+x, z, h, no), new_floors(cells, map, height, x, z, h, no))
        case +x 0n False{}:
          new_floors(cells, map, height, x, 0n, h, no)
        case +x 1n+(+z) False{}:
          +new = M.things(M.add_floors(cells, map, height))
          F.or_same(L.floor_at(new, M.Place{x, 1n+z, h}), L.floor_at(new, M.Place{x, z, h}), L.floor_at(M.things(map), M.Place{x, 1n+z, h}), L.floor_at(M.things(map), M.Place{x, z, h}),
            new_floors(cells, map, height, x, 1n+z, h, no), new_floors(cells, map, height, x, z, h, no))

# WHICH CONNECTIONS GET THE FINISH: only those of a painted floor.

def painted_by(things: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +number: Nat) ->
    {L.painted(things, cells, height, number) == L.painted(T.floors_of(things), cells, height, number) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, M.Place{+x, +z, +h}}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(Bool.and(Nat.is_eq(n, number), Bool.and(L.cell_in(cells, x, z), Nat.is_eq(h, height))), b),
        L.painted(rest, cells, height, number), L.painted(T.floors_of(rest), cells, height, number), painted_by(rest, cells, height, number))
    case Con{M.Side{_, _, _}, +rest}:
      painted_by(rest, cells, height, number)
    case Con{M.Portal{_, _, _}, +rest}:
      painted_by(rest, cells, height, number)
    case Con{M.Finish{_, _, _}, +rest}:
      painted_by(rest, cells, height, number)
    case Con{M.Start{_, _}, +rest}:
      painted_by(rest, cells, height, number)
    case Con{M.Hung{_, _, _, _}, +rest}:
      painted_by(rest, cells, height, number)
    case Con{M.Alone{_, _, _}, +rest}:
      painted_by(rest, cells, height, number)

def same_painted(+a: List<&2, M.Thing>, +b: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +number: Nat, e: T.Same_floors(a, b)) ->
    {L.painted(a, cells, height, number) == L.painted(b, cells, height, number) : Bool}:
  %Equal.sym(Bool, L.painted(b, cells, height, number), L.painted(T.floors_of(b), cells, height, number), painted_by(b, cells, height, number)) : {L.painted(a, cells, height, number) == _ : Bool}
  %e : {L.painted(a, cells, height, number) == L.painted(_, cells, height, number) : Bool}
  painted_by(a, cells, height, number)

def covers_is(cells: List<&2, M.Cell>, +x: Nat, +z: Nat) -> {M.covers(cells, x, z) == L.cell_in(cells, x, z) : Bool}:
  match cells:
    case Nil{}:
      {==}
    case Con{M.Cell{+y, +w}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(Bool.and(Nat.is_eq(y, x), Nat.is_eq(w, z)), b), M.covers(rest, x, z), L.cell_in(rest, x, z), covers_is(rest, x, z))

def pair_append(some: List<&2, M.Tie>, +more: List<&2, M.Tie>, +a: Nat, +b: Nat) ->
    {L.pair_in(List.append(&2, M.Tie, some, more), a, b) == Bool.or(L.pair_in(some, a, b), L.pair_in(more, a, b)) : Bool}:
  match some:
    case Nil{}:
      {==}
    case Con{M.Tie{+c, +d}, +rest}:
      +it = Bool.or(Bool.and(Nat.is_eq(c, a), Nat.is_eq(d, b)), Bool.and(Nat.is_eq(c, b), Nat.is_eq(d, a)))
      %F.or_three(it, L.pair_in(rest, a, b), L.pair_in(more, a, b)) : {Bool.or(it, L.pair_in(List.append(&2, M.Tie, rest, more), a, b)) == _ : Bool}
      Equal.cong(Bool, Bool, t => Bool.or(it, t), L.pair_in(List.append(&2, M.Tie, rest, more), a, b), Bool.or(L.pair_in(rest, a, b), L.pair_in(more, a, b)), pair_append(rest, more, a, b))

# Every pair of a floor has that floor in it.

def with_this.if(meets: Bool, +number: Nat, +other: Nat, +rest: List<&2, M.Tie>, +a: Nat, +b: Nat, h: F.True_(L.pair_in(M.put_pair(meets, M.Tie{number, other}, rest), a, b)),
    l: F.True_(L.pair_in(rest, a, b)) -> F.True_(Bool.or(Nat.is_eq(number, a), Nat.is_eq(number, b)))) -> F.True_(Bool.or(Nat.is_eq(number, a), Nat.is_eq(number, b))):
  match meets:
    case True{}:
      F.or_one(Bool.or(Bool.and(Nat.is_eq(number, a), Nat.is_eq(other, b)), Bool.and(Nat.is_eq(number, b), Nat.is_eq(other, a))), L.pair_in(rest, a, b), Bool.or(Nat.is_eq(number, a), Nat.is_eq(number, b)), h,
        i => F.or_one(Bool.and(Nat.is_eq(number, a), Nat.is_eq(other, b)), Bool.and(Nat.is_eq(number, b), Nat.is_eq(other, a)), Bool.or(Nat.is_eq(number, a), Nat.is_eq(number, b)), i,
          x => F.left(Nat.is_eq(number, a), Nat.is_eq(number, b), F.first(Nat.is_eq(number, a), Nat.is_eq(other, b), x)),
          y => F.right(Nat.is_eq(number, a), Nat.is_eq(number, b), F.first(Nat.is_eq(number, b), Nat.is_eq(other, a), y))), l)
    case False{}:
      l(h)

def with_this(others: List<&2, M.Thing>, +things: List<&2, M.Thing>, +number: Nat, +place: M.Place, +a: Nat, +b: Nat, h: F.True_(L.pair_in(M.pairs_of(others, things, number, place), a, b))) ->
    F.True_(Bool.or(Nat.is_eq(number, a), Nat.is_eq(number, b))):
  match others:
    case Nil{}:
      Empty.absurd(F.True_(Bool.or(Nat.is_eq(number, a), Nat.is_eq(number, b))), F.never(h))
    case Con{M.Floor{+other, +there}, +rest}:
      with_this.if(M.meet(things, place, there), number, other, M.pairs_of(rest, things, number, place), a, b, h, l => with_this(rest, things, number, place, a, b, l))
    case Con{M.Side{_, _, _}, +rest}:
      with_this(rest, things, number, place, a, b, h)
    case Con{M.Portal{_, _, _}, +rest}:
      with_this(rest, things, number, place, a, b, h)
    case Con{M.Finish{_, _, _}, +rest}:
      with_this(rest, things, number, place, a, b, h)
    case Con{M.Start{_, _}, +rest}:
      with_this(rest, things, number, place, a, b, h)
    case Con{M.Hung{_, _, _, _}, +rest}:
      with_this(rest, things, number, place, a, b, h)
    case Con{M.Alone{_, _, _}, +rest}:
      with_this(rest, things, number, place, a, b, h)

def first_painted(+p: Bool, +i: Bool, +j: Bool, +m: Bool, +n: Bool, +yes: F.True_(p), h: F.True_(Bool.or(i, j))) -> F.True_(Bool.or(Bool.or(Bool.and(i, p), m), Bool.or(Bool.and(j, p), n))):
  F.or_one(i, j, Bool.or(Bool.or(Bool.and(i, p), m), Bool.or(Bool.and(j, p), n)), h,
    x => F.left(Bool.or(Bool.and(i, p), m), Bool.or(Bool.and(j, p), n), F.left(Bool.and(i, p), m, F.both(i, p, x, yes))),
    y => F.right(Bool.or(Bool.and(i, p), m), Bool.or(Bool.and(j, p), n), F.left(Bool.and(j, p), n, F.both(j, p, y, yes))))

def of_painted.if(here: Bool, +things: List<&2, M.Thing>, +n: Nat, +x: Nat, +z: Nat, +h: Nat, +cells: List<&2, M.Cell>, +height: Nat, +rest: List<&2, M.Thing>, +a: Nat, +b: Nat,
    e: {Bool.and(M.covers(cells, x, z), Nat.is_eq(h, height)) == here : Bool}, i: F.True_(L.pair_in(M.pairs_if(here, things, n, M.Place{x, z, h}), a, b))) ->
    F.True_(Bool.or(L.painted(M.Floor{n, M.Place{x, z, h}} <> rest, cells, height, a), L.painted(M.Floor{n, M.Place{x, z, h}} <> rest, cells, height, b))):
  match here:
    case True{}:
      first_painted(Bool.and(L.cell_in(cells, x, z), Nat.is_eq(h, height)), Nat.is_eq(n, a), Nat.is_eq(n, b), L.painted(rest, cells, height, a), L.painted(rest, cells, height, b),
        {%covers_is(cells, x, z) : F.True_(Bool.and(_, Nat.is_eq(h, height))); e : F.True_(Bool.and(L.cell_in(cells, x, z), Nat.is_eq(h, height)))},
        with_this(things, things, n, M.Place{x, z, h}, a, b, i))
    case False{}:
      Empty.absurd(F.True_(Bool.or(L.painted(M.Floor{n, M.Place{x, z, h}} <> rest, cells, height, a), L.painted(M.Floor{n, M.Place{x, z, h}} <> rest, cells, height, b))), F.never(i))

def of_painted(floors: List<&2, M.Thing>, +things: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +a: Nat, +b: Nat, h: F.True_(L.pair_in(M.pairs_all(floors, things, cells, height), a, b))) ->
    F.True_(Bool.or(L.painted(floors, cells, height, a), L.painted(floors, cells, height, b))):
  match floors:
    case Nil{}:
      h
    case Con{M.Floor{+n, M.Place{+x, +z, +i}}, +rest}:
      +these = M.pairs_if(M.painted(M.Place{x, z, i}, cells, height), things, n, M.Place{x, z, i})
      +more = M.pairs_all(rest, things, cells, height)
      +p = Bool.and(L.cell_in(cells, x, z), Nat.is_eq(i, height))
      F.or_one(L.pair_in(these, a, b), L.pair_in(more, a, b),
        Bool.or(Bool.or(Bool.and(Nat.is_eq(n, a), p), L.painted(rest, cells, height, a)), Bool.or(Bool.and(Nat.is_eq(n, b), p), L.painted(rest, cells, height, b))),
        F.to(L.pair_in(List.append(&2, M.Tie, these, more), a, b), Bool.or(L.pair_in(these, a, b), L.pair_in(more, a, b)), pair_append(these, more, a, b), h),
        t => of_painted.if(Bool.and(M.covers(cells, x, z), Nat.is_eq(i, height)), things, n, x, z, i, cells, height, rest, a, b, {==}, t),
        l => U.more_or(Bool.and(Nat.is_eq(n, a), p), Bool.and(Nat.is_eq(n, b), p), L.painted(rest, cells, height, a), L.painted(rest, cells, height, b), of_painted(rest, things, cells, height, a, b, l)))
    case Con{M.Side{_, _, _}, +rest}:
      of_painted(rest, things, cells, height, a, b, h)
    case Con{M.Portal{_, _, _}, +rest}:
      of_painted(rest, things, cells, height, a, b, h)
    case Con{M.Finish{_, _, _}, +rest}:
      of_painted(rest, things, cells, height, a, b, h)
    case Con{M.Start{_, _}, +rest}:
      of_painted(rest, things, cells, height, a, b, h)
    case Con{M.Hung{_, _, _, _}, +rest}:
      of_painted(rest, things, cells, height, a, b, h)
    case Con{M.Alone{_, _, _}, +rest}:
      of_painted(rest, things, cells, height, a, b, h)

# LAW 1. `new` is the map after new floors came, and `done` is the one after the finish was painted.

def done(new: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat) -> List<&2, M.Thing>:
  +new = new
  M.connect(M.pairs_all(new, new, cells, height), new, finish)

def done_is(map: M.Version, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat) -> {M.things(M.finish_all(map, cells, height, finish)) == done(M.things(map), cells, height, finish) : List<&2, M.Thing>}:
  match map:
    case M.Version{_, _, _, _}:
      {==}

def done_floors(+new: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat) -> T.Same_floors(done(new, cells, height, finish), new):
  W.connect_floors(M.pairs_all(new, new, cells, height), new, finish)

def done_there(+new: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat, +thing: M.Thing, h: F.True_(L.there(new, thing))) ->
    F.True_(L.there(done(new, cells, height, finish), W.connected(thing, M.pairs_all(new, new, cells, height), finish))):
  W.connect_there(M.pairs_all(new, new, cells, height), new, finish, thing, h)

# A Step or a Ramp is as it was, or a floor of it was painted and it has the brush's finish.
def finish_safe.if(got: Bool, +new: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat, +a: Nat, +b: Nat, +old: Nat,
    e: {L.pair_in(M.pairs_all(new, new, cells, height), a, b) == got : Bool}, h: F.True_(L.there(done(new, cells, height, finish), M.Finish{a, b, Bool.pick(Nat, got, finish, old)}))) ->
    F.True_(Bool.or(L.there(done(new, cells, height, finish), M.Finish{a, b, old}), L.there(done(new, cells, height, finish),
      M.Finish{a, b, Bool.pick(Nat, Bool.or(L.painted(done(new, cells, height, finish), cells, height, a), L.painted(done(new, cells, height, finish), cells, height, b)), finish, old)}))):
  match got:
    case True{}:
      +all = done(new, cells, height, finish)
      +p = Bool.or(L.painted(all, cells, height, a), L.painted(all, cells, height, b))
      F.right(L.there(all, M.Finish{a, b, old}), L.there(all, M.Finish{a, b, Bool.pick(Nat, p, finish, old)}),
        {%Equal.sym(Bool, p, True{}, F.from(p, Bool.or(L.painted(new, cells, height, a), L.painted(new, cells, height, b)),
          F.or_same(L.painted(all, cells, height, a), L.painted(all, cells, height, b), L.painted(new, cells, height, a), L.painted(new, cells, height, b),
            same_painted(all, new, cells, height, a, done_floors(new, cells, height, finish)), same_painted(all, new, cells, height, b, done_floors(new, cells, height, finish))),
          of_painted(new, new, cells, height, a, b, e))) : F.True_(L.there(all, M.Finish{a, b, Bool.pick(Nat, _, finish, old)})); h :
          F.True_(L.there(all, M.Finish{a, b, Bool.pick(Nat, p, finish, old)}))})
    case False{}:
      +all = done(new, cells, height, finish)
      F.left(L.there(all, M.Finish{a, b, old}), L.there(all,
        M.Finish{a, b, Bool.pick(Nat, Bool.or(L.painted(all, cells, height, a), L.painted(all, cells, height, b)), finish, old)}), h)

def finish_safe(moves: Bool, +new: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat, +a: Nat, +b: Nat, +old: Nat, h: F.True_(L.there(new, M.Finish{a, b, old}))) ->
    F.True_(L.safe(M.Paint{cells, height, finish, moves}, done(new, cells, height, finish), M.Finish{a, b, old})):
  match moves:
    case True{}:
      finish_safe.if(L.pair_in(M.pairs_all(new, new, cells, height), a, b), new, cells, height, finish, a, b, old, {==}, done_there(new, cells, height, finish, M.Finish{a, b, old}, h))
    case False{}:
      finish_safe.if(L.pair_in(M.pairs_all(new, new, cells, height), a, b), new, cells, height, finish, a, b, old, {==}, done_there(new, cells, height, finish, M.Finish{a, b, old}, h))

# Without moving floors, everything else is as it was.
def still_safe(thing: M.Thing, +new: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat, h: F.True_(L.there(new, thing))) ->
    F.True_(L.safe(M.Paint{cells, height, finish, False{}}, done(new, cells, height, finish), thing)):
  match thing:
    case M.Finish{+one, +other, +sort}:
      finish_safe(False{}, new, cells, height, finish, one, other, sort, h)
    case M.Floor{+a, +b}:
      F.left(L.there(done(new, cells, height, finish), M.Floor{a, b}), L.there(done(new, cells, height, finish), M.Floor{a, b}), done_there(new, cells, height, finish, M.Floor{a, b}, h))
    case M.Side{+a, +b, +c}:
      F.left(L.there(done(new, cells, height, finish), M.Side{a, b, c}), L.there(done(new, cells, height, finish), M.Side{a, b, c}), done_there(new, cells, height, finish, M.Side{a, b, c}, h))
    case M.Portal{+a, +b, +c}:
      F.left(L.there(done(new, cells, height, finish), M.Portal{a, b, c}), L.there(done(new, cells, height, finish), M.Portal{a, b, c}), done_there(new, cells, height, finish, M.Portal{a, b, c}, h))
    case M.Start{+a, +b}:
      F.left(L.there(done(new, cells, height, finish), M.Start{a, b}), L.there(done(new, cells, height, finish), M.Start{a, b}), done_there(new, cells, height, finish, M.Start{a, b}, h))
    case M.Hung{+a, +b, +c, +d}:
      F.left(L.there(done(new, cells, height, finish), M.Hung{a, b, c, d}), L.there(done(new, cells, height, finish), M.Hung{a, b, c, d}), done_there(new, cells, height, finish, M.Hung{a, b, c, d}, h))
    case M.Alone{+a, +b, +c}:
      F.left(L.there(done(new, cells, height, finish), M.Alone{a, b, c}), L.there(done(new, cells, height, finish), M.Alone{a, b, c}), done_there(new, cells, height, finish, M.Alone{a, b, c}, h))

# A floor stays, or it comes to the painted height from near.
def floor_safe.if(c: Bool, n: Bool, taken: Bool, +all: List<&2, M.Thing>, +number: Nat, +up: M.Place, +at: M.Place,
    h: F.True_(L.there(all, M.Floor{number, Bool.pick(M.Place, Bool.and(c, Bool.and(n, Bool.not(taken))), up, at)}))) ->
    F.True_(Bool.or(L.there(all, M.Floor{number, at}), L.there(all, M.Floor{number, Bool.pick(M.Place, Bool.and(c, n), up, at)}))):
  match c n taken:
    case True{} True{} False{}:
      F.right(L.there(all, M.Floor{number, at}), L.there(all, M.Floor{number, up}), h)
    case True{} True{} True{}:
      F.left(L.there(all, M.Floor{number, at}), L.there(all, M.Floor{number, up}), h)
    case True{} False{} _:
      F.left(L.there(all, M.Floor{number, at}), L.there(all, M.Floor{number, at}), h)
    case False{} _ _:
      F.left(L.there(all, M.Floor{number, at}), L.there(all, M.Floor{number, at}), h)

def floor_safe(+cells: List<&2, M.Cell>, +height: Nat, at: M.Place, +number: Nat, +before: List<&2, M.Thing>, +all: List<&2, M.Thing>, h: F.True_(L.there(all, M.Floor{number, M.lifted(at, before, cells, height)}))) ->
    F.True_(Bool.or(L.there(all, M.Floor{number, at}), L.there(all, M.Floor{number, L.lifted(cells, height, at)}))):
  match at:
    case M.Place{+x, +z, +i}:
      %covers_is(cells, x, z) : F.True_(Bool.or(L.there(all, M.Floor{number, M.Place{x, z, i}}),
        L.there(all, M.Floor{number, Bool.pick(M.Place, Bool.and(_, Bool.and(Nat.is_le(i, Nat.add(70n, height)), Nat.is_le(height, Nat.add(70n, i)))), M.Place{x, z, height}, M.Place{x, z, i})})))
      floor_safe.if(M.covers(cells, x, z), M.near(i, height), M.stands(before, M.Place{x, z, height}), all, number, M.Place{x, z, height}, M.Place{x, z, i}, h)

# A side goes where the law says: the model asks before the new floors come, the law after everything.
def pick_same(b: Bool, +line: M.Line) -> {line == Bool.pick(M.Line, b, line, line) : M.Line}:
  match b:
    case True{}:
      {==}
    case False{}:
      {==}

def raise_same(line: M.Line, +height: Nat, h: F.True_(Nat.is_eq(height, high(line)))) -> {line == M.raise(line, height) : M.Line}:
  match line:
    case M.Line{+x, +z, +i, +west}:
      %Equal.sym(Nat, height, i, F.eq_true(height, i, h)) : {M.Line{x, z, i, west} == M.Line{x, z, _, west} : M.Line}
      {==}

def both_here(+a: Bool, +b: Bool, +line: M.Line, +up: M.Line, e: {line == up : M.Line}) -> {Bool.pick(M.Line, a, line, up) == Bool.pick(M.Line, b, line, up) : M.Line}:
  %e : {Bool.pick(M.Line, a, line, _) == Bool.pick(M.Line, b, line, _) : M.Line}
  %pick_same(a, line) : {_ == Bool.pick(M.Line, b, line, line) : M.Line}
  pick_same(b, line)

def raised_is.if(level: Bool, +cells: List<&2, M.Cell>, +map: M.Version, +floors: List<&2, M.Thing>, +height: Nat, +finish: Nat, +line: M.Line, e: {Nat.is_eq(height, high(line)) == level : Bool},
    s: T.Same_floors(M.things(map), floors)) ->
    {Bool.pick(M.Line, M.beside(floors, line), line, M.raise(line, height)) == L.raised(done(M.things(M.add_floors(cells, map, height)), cells, height, finish), height, line) : M.Line}:
  match level:
    case True{}:
      both_here(M.beside(floors, line), L.beside(done(M.things(M.add_floors(cells, map, height)), cells, height, finish), line), line, M.raise(line, height), raise_same(line, height, e))
    case False{}:
      +new = M.things(M.add_floors(cells, map, height))
      +all = done(new, cells, height, finish)
      Equal.cong(Bool, M.Line, b => Bool.pick(M.Line, b, line, M.raise(line, height)), M.beside(floors, line), L.beside(all, line),
        Equal.trans(Bool, M.beside(floors, line), L.beside(floors, line), L.beside(all, line), T.beside_is(floors, line),
          Equal.sym(Bool, L.beside(all, line), L.beside(floors, line), Equal.trans(Bool, L.beside(all, line), L.beside(new, line), L.beside(floors, line),
            T.same_beside(all, new, line, done_floors(new, cells, height, finish)),
            Equal.trans(Bool, L.beside(new, line), L.beside(M.things(map), line), L.beside(floors, line), new_beside(cells, map, height, line, e), T.same_beside(M.things(map), floors, line, s))))))

# All the floors that came to the height, and their sides.
def lifted(+things: List<&2, M.Thing>, +cells: List<&2, M.Cell>, +height: Nat) -> List<&2, M.Thing>:
  M.lift_sides(M.lift_floors(things, things, cells, height), M.lift_floors(things, things, cells, height), height)

def came_there(+things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +cells: List<&2, M.Cell>, +height: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(L.there(M.things(M.add_floors(cells, M.Version{lifted(things, cells, height), f, s, p}, height)),
      U.lift_side(U.lift_floor(thing, things, cells, height), M.lift_floors(things, things, cells, height), height))):
  +up = M.lift_floors(things, things, cells, height)
  add_there(cells, M.Version{lifted(things, cells, height), f, s, p}, height, U.lift_side(U.lift_floor(thing, things, cells, height), up, height),
    U.sides_there(up, up, height, U.lift_floor(thing, things, cells, height), U.floors_there(things, things, cells, height, thing, h)))

def moved_safe(thing: M.Thing, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat, h: F.True_(L.there(things, thing))) ->
    F.True_(L.safe(M.Paint{cells, height, finish, True{}}, done(M.things(M.add_floors(cells, M.Version{lifted(things, cells, height), f, s, p}, height)), cells, height, finish), thing)):
  match thing:
    case M.Floor{+n, +at}:
      +new = M.things(M.add_floors(cells, M.Version{lifted(things, cells, height), f, s, p}, height))
      floor_safe(cells, height, at, n, things, done(new, cells, height, finish), done_there(new, cells, height, finish, M.Floor{n, M.lifted(at, things, cells, height)},
        came_there(things, f, s, p, cells, height, M.Floor{n, at}, h)))
    case M.Side{+n, +line, +sort}:
      +up = M.lift_floors(things, things, cells, height)
      +map = {M.Version{lifted(things, cells, height), f, s, p} : M.Version}
      +new = M.things(M.add_floors(cells, map, height))
      +all = done(new, cells, height, finish)
      F.right(L.there(all, M.Side{n, line, sort}), L.there(all, M.Side{n, L.raised(all, height, line), sort}),
        {%raised_is.if(Nat.is_eq(height, high(line)), cells, map, up, height, finish, line, {==}, U.lift_side_floors(up, up, height)) : F.True_(L.there(all, M.Side{n, _, sort}));
          done_there(new, cells, height, finish, M.Side{n, Bool.pick(M.Line, M.beside(up, line), line, M.raise(line, height)), sort},
            came_there(things, f, s, p, cells, height, M.Side{n, line, sort}, h)) : F.True_(L.there(all, M.Side{n, L.raised(all, height, line), sort}))})
    case M.Finish{+one, +other, +sort}:
      finish_safe(True{}, M.things(M.add_floors(cells, M.Version{lifted(things, cells, height), f, s, p}, height)), cells, height, finish, one, other, sort,
        came_there(things, f, s, p, cells, height, M.Finish{one, other, sort}, h))
    case M.Portal{+a, +b, +c}:
      +new = M.things(M.add_floors(cells, M.Version{lifted(things, cells, height), f, s, p}, height))
      F.left(L.there(done(new, cells, height, finish), M.Portal{a, b, c}), L.there(done(new, cells, height, finish), M.Portal{a, b, c}),
        done_there(new, cells, height, finish, M.Portal{a, b, c}, came_there(things, f, s, p, cells, height, M.Portal{a, b, c}, h)))
    case M.Start{+a, +b}:
      +new = M.things(M.add_floors(cells, M.Version{lifted(things, cells, height), f, s, p}, height))
      F.left(L.there(done(new, cells, height, finish), M.Start{a, b}), L.there(done(new, cells, height, finish), M.Start{a, b}),
        done_there(new, cells, height, finish, M.Start{a, b}, came_there(things, f, s, p, cells, height, M.Start{a, b}, h)))
    case M.Hung{+a, +b, +c, +d}:
      +new = M.things(M.add_floors(cells, M.Version{lifted(things, cells, height), f, s, p}, height))
      F.left(L.there(done(new, cells, height, finish), M.Hung{a, b, c, d}), L.there(done(new, cells, height, finish), M.Hung{a, b, c, d}),
        done_there(new, cells, height, finish, M.Hung{a, b, c, d}, came_there(things, f, s, p, cells, height, M.Hung{a, b, c, d}, h)))
    case M.Alone{+a, +b, +c}:
      +new = M.things(M.add_floors(cells, M.Version{lifted(things, cells, height), f, s, p}, height))
      F.left(L.there(done(new, cells, height, finish), M.Alone{a, b, c}), L.there(done(new, cells, height, finish), M.Alone{a, b, c}),
        done_there(new, cells, height, finish, M.Alone{a, b, c}, came_there(things, f, s, p, cells, height, M.Alone{a, b, c}, h)))

# WHAT IS THERE AFTER THE WHOLE REQUEST, also when it's refused

def painted_safe.if(no: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(L.safe(M.Paint{cells, height, finish, True{}},
      N.result(M.paint.if(M.unless(no, M.Version{lifted(things, cells, height), f, s, p}), cells, height, finish), M.Version{things, f, s, p}), thing)):
  match no:
    case True{}:
      F.left(L.there(things, thing), L.there(things, L.changed(M.Paint{cells, height, finish, True{}}, things, thing)), h)
    case False{}:
      +map = {M.Version{lifted(things, cells, height), f, s, p} : M.Version}
      %Equal.sym(List<&2, M.Thing>, M.things(M.finish_all(M.add_floors(cells, map, height), cells, height, finish)), done(M.things(M.add_floors(cells, map, height)), cells, height, finish),
        done_is(M.add_floors(cells, map, height), cells, height, finish)) : F.True_(L.safe(M.Paint{cells, height, finish, True{}}, _, thing))
      moved_safe(thing, things, f, s, p, cells, height, finish, h)

def paint_safe(moves: Bool, map: M.Version, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat, +thing: M.Thing, h: F.True_(L.there(M.things(map), thing))) ->
    F.True_(L.safe(M.Paint{cells, height, finish, moves}, N.result(M.made(M.Paint{cells, height, finish, moves}, map), map), thing)):
  match moves map:
    case True{} M.Version{+things, +f, +s, +p}:
      painted_safe.if(M.crowded(lifted(things, cells, height)), things, f, s, p, cells, height, finish, thing, h)
    case False{} M.Version{+things, +f, +s, +p}:
      +map = {M.Version{things, f, s, p} : M.Version}
      %Equal.sym(List<&2, M.Thing>, M.things(M.finish_all(M.add_floors(cells, map, height), cells, height, finish)), done(M.things(M.add_floors(cells, map, height)), cells, height, finish),
        done_is(M.add_floors(cells, map, height), cells, height, finish)) : F.True_(L.safe(M.Paint{cells, height, finish, False{}}, _, thing))
      still_safe(thing, M.things(M.add_floors(cells, map, height)), cells, height, finish, add_there(cells, map, height, thing, h))

# LAW 3

def done_order(+map: M.Version, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat, h: F.True_(L.in_order(M.things(map)))) ->
    F.True_(L.in_order(M.things(M.finish_all(M.add_floors(cells, map, height), cells, height, finish)))):
  +new = M.things(M.add_floors(cells, map, height))
  %Equal.sym(List<&2, M.Thing>, M.things(M.finish_all(M.add_floors(cells, map, height), cells, height, finish)), done(new, cells, height, finish),
    done_is(M.add_floors(cells, map, height), cells, height, finish)) : F.True_(L.in_order(_))
  W.connect_order(M.pairs_all(new, new, cells, height), new, finish, add_order(cells, map, height, h))

def painted_order.if(no: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat,
    e: {M.crowded(lifted(things, cells, height)) == no : Bool}, h: F.True_(L.in_order(things))) ->
    F.True_(L.in_order(N.result(M.paint.if(M.unless(no, M.Version{lifted(things, cells, height), f, s, p}), cells, height, finish), M.Version{things, f, s, p}))):
  match no:
    case True{}:
      h
    case False{}:
      done_order(M.Version{lifted(things, cells, height), f, s, p}, cells, height, finish, U.lift_order(things, cells, height, h, e))

def paint_order(moves: Bool, map: M.Version, +cells: List<&2, M.Cell>, +height: Nat, +finish: Nat, h: F.True_(L.in_order(M.things(map)))) ->
    F.True_(L.in_order(N.result(M.made(M.Paint{cells, height, finish, moves}, map), map))):
  match moves map:
    case True{} M.Version{+things, +f, +s, +p}:
      painted_order.if(M.crowded(lifted(things, cells, height)), things, f, s, p, cells, height, finish, {==}, h)
    case False{} M.Version{+things, +f, +s, +p}:
      done_order(M.Version{things, f, s, p}, cells, height, finish, h)
