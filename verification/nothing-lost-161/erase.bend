import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T
import ./order.bend as O

# Erase: what was picked goes, then what isn't held by what is left, and nothing else.

# The model and the laws look for a place and for a line in the same way.

def one_of_is(places: List<&2, M.Place>, +place: M.Place) -> {M.one_of(places, place) == L.place_in(places, place) : Bool}:
  match places:
    case Nil{}:
      {==}
    case Con{+p, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(M.same_place(p, place), b), M.one_of(rest, place), L.place_in(rest, place), one_of_is(rest, place))

def among_is(lines: List<&2, M.Line>, +line: M.Line) -> {M.among(lines, line) == L.line_in(lines, line) : Bool}:
  match lines:
    case Nil{}:
      {==}
    case Con{+l, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(M.same_line(l, line), b), M.among(rest, line), L.line_in(rest, line), among_is(rest, line))

# FIRST, WHAT WAS PICKED

def unpicked(things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>) -> List<&2, Bool>:
  match things:
    case Nil{}:
      Nil{}
    case Con{thing, rest}:
      Bool.not(L.picked(floors, sides, thing)) <> unpicked(rest, floors, sides)

def put_same(+a: Bool, +b: Bool, +thing: M.Thing, +rest: List<&2, M.Thing>, +more: List<&2, M.Thing>, e: {a == b : Bool}, r: {rest == more : List<&2, M.Thing>}) ->
    {M.put(a, thing, rest) == M.put(b, thing, more) : List<&2, M.Thing>}:
  %e : {M.put(a, thing, rest) == M.put(_, thing, more) : List<&2, M.Thing>}
  %r : {M.put(a, thing, rest) == M.put(a, thing, _) : List<&2, M.Thing>}
  {==}

def without_is(things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>) ->
    {M.without(things, floors, sides) == O.left_of(things, unpicked(things, floors, sides)) : List<&2, M.Thing>}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      put_same(Bool.not(M.one_of(floors, at)), Bool.not(L.place_in(floors, at)), M.Floor{n, at}, M.without(rest, floors, sides),
        O.left_of(rest, unpicked(rest, floors, sides)), F.not_same(M.one_of(floors, at), L.place_in(floors, at), one_of_is(floors, at)), without_is(rest, floors, sides))
    case Con{M.Side{+n, +line, +sort}, +rest}:
      put_same(Bool.not(M.among(sides, line)), Bool.not(L.line_in(sides, line)), M.Side{n, line, sort}, M.without(rest, floors, sides),
        O.left_of(rest, unpicked(rest, floors, sides)), F.not_same(M.among(sides, line), L.line_in(sides, line), among_is(sides, line)), without_is(rest, floors, sides))
    case Con{M.Portal{+a, +b, +c}, +rest}:
      put_same(True{}, True{}, M.Portal{a, b, c}, M.without(rest, floors, sides), O.left_of(rest, unpicked(rest, floors, sides)), {==}, without_is(rest, floors, sides))
    case Con{M.Finish{+a, +b, +c}, +rest}:
      put_same(True{}, True{}, M.Finish{a, b, c}, M.without(rest, floors, sides), O.left_of(rest, unpicked(rest, floors, sides)), {==}, without_is(rest, floors, sides))
    case Con{M.Start{+a, +b}, +rest}:
      put_same(True{}, True{}, M.Start{a, b}, M.without(rest, floors, sides), O.left_of(rest, unpicked(rest, floors, sides)), {==}, without_is(rest, floors, sides))
    case Con{M.Hung{+a, +b, +c, +d}, +rest}:
      put_same(True{}, True{}, M.Hung{a, b, c, d}, M.without(rest, floors, sides), O.left_of(rest, unpicked(rest, floors, sides)), {==}, without_is(rest, floors, sides))
    case Con{M.Alone{+a, +b, +c}, +rest}:
      put_same(True{}, True{}, M.Alone{a, b, c}, M.without(rest, floors, sides), O.left_of(rest, unpicked(rest, floors, sides)), {==}, without_is(rest, floors, sides))

# THEN, WHAT ISN'T HELD

def holding(things: List<&2, M.Thing>, +left: List<&2, M.Thing>) -> List<&2, Bool>:
  match things:
    case Nil{}:
      Nil{}
    case Con{thing, rest}:
      M.held(left, thing) <> holding(rest, left)

def hold_is(things: List<&2, M.Thing>, +left: List<&2, M.Thing>) -> {M.hold(things, left) == O.left_of(things, holding(things, left)) : List<&2, M.Thing>}:
  match things:
    case Nil{}:
      {==}
    case Con{+thing, +rest}:
      put_same(M.held(left, thing), M.held(left, thing), thing, M.hold(rest, left), O.left_of(rest, holding(rest, left)), {==}, hold_is(rest, left))

# No floor goes in that second step, so what is held is the same after it.

def pass(keep: Bool, +thing: M.Thing, +rest: List<&2, M.Thing>, e: T.Same_floors(thing <> rest, rest)) -> T.Same_floors(M.put(keep, thing, rest), rest):
  match keep:
    case True{}:
      e
    case False{}:
      {==}

def hold_floors(things: List<&2, M.Thing>, +left: List<&2, M.Thing>) -> T.Same_floors(M.hold(things, left), things):
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Floor{n, at} <> m, T.floors_of(M.hold(rest, left)), T.floors_of(rest), hold_floors(rest, left))
    case Con{M.Side{+a, +b, +c}, +rest}:
      Equal.trans(List<&2, M.Thing>, T.floors_of(M.put(M.held(left, M.Side{a, b, c}), M.Side{a, b, c}, M.hold(rest, left))), T.floors_of(M.hold(rest, left)), T.floors_of(rest),
        pass(M.held(left, M.Side{a, b, c}), M.Side{a, b, c}, M.hold(rest, left), {==}), hold_floors(rest, left))
    case Con{M.Portal{+a, +b, +c}, +rest}:
      Equal.trans(List<&2, M.Thing>, T.floors_of(M.put(M.held(left, M.Portal{a, b, c}), M.Portal{a, b, c}, M.hold(rest, left))), T.floors_of(M.hold(rest, left)), T.floors_of(rest),
        pass(M.held(left, M.Portal{a, b, c}), M.Portal{a, b, c}, M.hold(rest, left), {==}), hold_floors(rest, left))
    case Con{M.Finish{+a, +b, +c}, +rest}:
      Equal.trans(List<&2, M.Thing>, T.floors_of(M.put(M.held(left, M.Finish{a, b, c}), M.Finish{a, b, c}, M.hold(rest, left))), T.floors_of(M.hold(rest, left)), T.floors_of(rest),
        pass(M.held(left, M.Finish{a, b, c}), M.Finish{a, b, c}, M.hold(rest, left), {==}), hold_floors(rest, left))
    case Con{M.Start{+a, +b}, +rest}:
      Equal.trans(List<&2, M.Thing>, T.floors_of(M.put(M.held(left, M.Start{a, b}), M.Start{a, b}, M.hold(rest, left))), T.floors_of(M.hold(rest, left)), T.floors_of(rest),
        pass(M.held(left, M.Start{a, b}), M.Start{a, b}, M.hold(rest, left), {==}), hold_floors(rest, left))
    case Con{M.Hung{+a, +b, +c, +d}, +rest}:
      Equal.trans(List<&2, M.Thing>, T.floors_of(M.put(M.held(left, M.Hung{a, b, c, d}), M.Hung{a, b, c, d}, M.hold(rest, left))), T.floors_of(M.hold(rest, left)), T.floors_of(rest),
        pass(M.held(left, M.Hung{a, b, c, d}), M.Hung{a, b, c, d}, M.hold(rest, left), {==}), hold_floors(rest, left))
    case Con{M.Alone{+a, +b, +c}, +rest}:
      Equal.trans(List<&2, M.Thing>, T.floors_of(M.put(M.held(left, M.Alone{a, b, c}), M.Alone{a, b, c}, M.hold(rest, left))), T.floors_of(M.hold(rest, left)), T.floors_of(rest),
        pass(M.held(left, M.Alone{a, b, c}), M.Alone{a, b, c}, M.hold(rest, left), {==}), hold_floors(rest, left))

def hold_held(+left: List<&2, M.Thing>, +thing: M.Thing) -> {L.held(M.hold(left, left), thing) == M.held(left, thing) : Bool}:
  Equal.trans(Bool, L.held(M.hold(left, left), thing), L.held(left, thing), M.held(left, thing), T.same_held(M.hold(left, left), left, thing, hold_floors(left, left)),
    Equal.sym(Bool, M.held(left, thing), L.held(left, thing), T.held_is(left, thing)))

# WHAT STAYS

def put_there(keep: Bool, +thing: M.Thing, +rest: List<&2, M.Thing>, +one: M.Thing, k: F.True_(keep), here: F.True_(M.same(thing, one))) ->
    F.True_(L.there(M.put(keep, thing, rest), one)):
  match keep:
    case True{}:
      F.left(M.same(thing, one), L.there(rest, one), here)
    case False{}:
      Empty.absurd(F.True_(L.there(rest, one)), F.never(k))

def put_later(keep: Bool, +thing: M.Thing, +rest: List<&2, M.Thing>, +one: M.Thing, later: F.True_(L.there(rest, one))) ->
    F.True_(L.there(M.put(keep, thing, rest), one)):
  match keep:
    case True{}:
      F.right(M.same(thing, one), L.there(rest, one), later)
    case False{}:
      later

def held_too(+thing: M.Thing, +one: M.Thing, +left: List<&2, M.Thing>, s: F.True_(M.same(thing, one)), h: F.True_(M.held(left, one))) -> F.True_(M.held(left, thing)):
  %Equal.sym(M.Thing, thing, one, F.thing_true(thing, one, s)) : F.True_(M.held(left, _))
  h

def free_too(+thing: M.Thing, +one: M.Thing, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, s: F.True_(M.same(thing, one)),
    free: F.False_(L.picked(floors, sides, one))) -> F.False_(L.picked(floors, sides, thing)):
  %Equal.sym(M.Thing, thing, one, F.thing_true(thing, one, s)) : F.False_(L.picked(floors, sides, _))
  free

# What is still held stays.
def hold_there(things: List<&2, M.Thing>, +left: List<&2, M.Thing>, +one: M.Thing, here: F.True_(L.there(things, one)), +h: F.True_(M.held(left, one))) ->
    F.True_(L.there(M.hold(things, left), one)):
  match things:
    case Nil{}:
      here
    case Con{+thing, +rest}:
      F.or_one(M.same(thing, one), L.there(rest, one), L.there(M.put(M.held(left, thing), thing, M.hold(rest, left)), one), here,
        +s => put_there(M.held(left, thing), thing, M.hold(rest, left), one, held_too(thing, one, left, s, h), s),
        later => put_later(M.held(left, thing), thing, M.hold(rest, left), one, hold_there(rest, left, one, later, h)))

# What wasn't picked is among what is left.
def left_there(things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, +one: M.Thing, +free: F.False_(L.picked(floors, sides, one)),
    here: F.True_(L.there(things, one))) -> F.True_(L.there(O.left_of(things, unpicked(things, floors, sides)), one)):
  match things:
    case Nil{}:
      here
    case Con{+thing, +rest}:
      F.or_one(M.same(thing, one), L.there(rest, one), L.there(M.put(Bool.not(L.picked(floors, sides, thing)), thing, O.left_of(rest, unpicked(rest, floors, sides))), one), here,
        +s => put_there(Bool.not(L.picked(floors, sides, thing)), thing, O.left_of(rest, unpicked(rest, floors, sides)), one,
          F.not_so(L.picked(floors, sides, thing), free_too(thing, one, floors, sides, s, free)), s),
        later => put_later(Bool.not(L.picked(floors, sides, thing)), thing, O.left_of(rest, unpicked(rest, floors, sides)), one, left_there(rest, floors, sides, one, free, later)))

def without_there(+things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, +one: M.Thing, +free: F.False_(L.picked(floors, sides, one)),
    here: F.True_(L.there(things, one))) -> F.True_(L.there(M.without(things, floors, sides), one)):
  %Equal.sym(List<&2, M.Thing>, M.without(things, floors, sides), O.left_of(things, unpicked(things, floors, sides)), without_is(things, floors, sides)) : F.True_(L.there(_, one))
  left_there(things, floors, sides, one, free, here)

# LAW 1 for Erase: a thing is still there, or it was picked, or it isn't held any more.

def safe_held(held: Bool, +left: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, +one: M.Thing,
    here: F.True_(L.there(left, one)), h: {M.held(left, one) == held : Bool}) -> F.True_(L.safe(M.Erase{floors, sides}, M.hold(left, left), one)):
  match held:
    case True{}:
      F.left(L.there(M.hold(left, left), one), Bool.or(L.picked(floors, sides, one), Bool.not(L.held(M.hold(left, left), one))), hold_there(left, left, one, here, h))
    case False{}:
      F.right(L.there(M.hold(left, left), one), Bool.or(L.picked(floors, sides, one), Bool.not(L.held(M.hold(left, left), one))),
        F.right(L.picked(floors, sides, one), Bool.not(L.held(M.hold(left, left), one)),
          F.not_so(L.held(M.hold(left, left), one), F.from_no(L.held(M.hold(left, left), one), M.held(left, one), hold_held(left, one), h))))

def safe.if(picked: Bool, +things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, +one: M.Thing,
    here: F.True_(L.there(things, one)), p: {L.picked(floors, sides, one) == picked : Bool}) -> F.True_(L.safe(M.Erase{floors, sides}, M.erase(things, floors, sides), one)):
  match picked:
    case True{}:
      F.right(L.there(M.erase(things, floors, sides), one), Bool.or(L.picked(floors, sides, one), Bool.not(L.held(M.erase(things, floors, sides), one))),
        F.left(L.picked(floors, sides, one), Bool.not(L.held(M.erase(things, floors, sides), one)), p))
    case False{}:
      safe_held(M.held(M.without(things, floors, sides), one), M.without(things, floors, sides), floors, sides, one, without_there(things, floors, sides, one, p, here), {==})

def safe(+things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, +one: M.Thing, here: F.True_(L.there(things, one))) ->
    F.True_(L.safe(M.Erase{floors, sides}, M.erase(things, floors, sides), one)):
  safe.if(L.picked(floors, sides, one), things, floors, sides, one, here, {==})

# LAW 2: what is there after an Erase was there before, and wasn't picked.

def erase_was(+things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, +one: M.Thing, h: F.True_(L.there(M.erase(things, floors, sides), one))) ->
    F.True_(L.there(M.without(things, floors, sides), one)):
  O.left_was(M.without(things, floors, sides), holding(M.without(things, floors, sides), M.without(things, floors, sides)), one,
    {%hold_is(M.without(things, floors, sides), M.without(things, floors, sides)) : F.True_(L.there(_, one)); h :
      F.True_(L.there(O.left_of(M.without(things, floors, sides), holding(M.without(things, floors, sides), M.without(things, floors, sides))), one))})

def in_left(+things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, +one: M.Thing, h: F.True_(L.there(M.without(things, floors, sides), one))) ->
    F.True_(L.there(O.left_of(things, unpicked(things, floors, sides)), one)):
  %without_is(things, floors, sides) : F.True_(L.there(_, one))
  h

def put_free(picked: Bool, +thing: M.Thing, +rest: List<&2, M.Thing>, +one: M.Thing, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, p: {L.picked(floors, sides, thing) == picked : Bool},
    h: F.True_(L.there(M.put(Bool.not(picked), thing, rest), one)), later: F.True_(L.there(rest, one)) -> F.True_(Bool.not(L.picked(floors, sides, one)))) ->
    F.True_(Bool.not(L.picked(floors, sides, one))):
  match picked:
    case True{}:
      later(h)
    case False{}:
      F.or_one(M.same(thing, one), L.there(rest, one), Bool.not(L.picked(floors, sides, one)), h,
        s => {%F.thing_true(thing, one, s) : F.True_(Bool.not(L.picked(floors, sides, _))); F.not_so(L.picked(floors, sides, thing), p) : F.True_(Bool.not(L.picked(floors, sides, one)))},
        l => later(l))

def left_free(things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, +one: M.Thing,
    h: F.True_(L.there(O.left_of(things, unpicked(things, floors, sides)), one))) -> F.True_(Bool.not(L.picked(floors, sides, one))):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(Bool.not(L.picked(floors, sides, one))), F.never(h))
    case Con{+thing, +rest}:
      put_free(L.picked(floors, sides, thing), thing, O.left_of(rest, unpicked(rest, floors, sides)), one, floors, sides, {==}, h, l => left_free(rest, floors, sides, one, l))

def really_gone(+things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, +one: M.Thing, +h: F.True_(L.there(M.erase(things, floors, sides), one))) ->
    F.True_(Bool.and(L.there(things, one), Bool.not(L.picked(floors, sides, one)))):
  +l = {in_left(things, floors, sides, one, erase_was(things, floors, sides, one, h)) : F.True_(L.there(O.left_of(things, unpicked(things, floors, sides)), one))}
  F.both(L.there(things, one), Bool.not(L.picked(floors, sides, one)), O.left_was(things, unpicked(things, floors, sides), one, l), left_free(things, floors, sides, one, l))

# LAW 3 for Erase: whatever was hanging before, nothing is after it, and what is left is as far apart
# as it was.

def kept_held(keep: Bool, +thing: M.Thing, +rest: List<&2, M.Thing>, +left: List<&2, M.Thing>, e: {M.held(left, thing) == keep : Bool},
    h: F.True_(L.all_held(rest, M.hold(left, left)))) -> F.True_(L.all_held(M.put(keep, thing, rest), M.hold(left, left))):
  match keep:
    case True{}:
      F.both(L.held(M.hold(left, left), thing), L.all_held(rest, M.hold(left, left)), F.from(L.held(M.hold(left, left), thing), M.held(left, thing), hold_held(left, thing), e), h)
    case False{}:
      h

def all_kept(things: List<&2, M.Thing>, +left: List<&2, M.Thing>) -> F.True_(L.all_held(M.hold(things, left), M.hold(left, left))):
  match things:
    case Nil{}:
      {==}
    case Con{+thing, +rest}:
      kept_held(M.held(left, thing), thing, M.hold(rest, left), left, {==}, all_kept(rest, left))

def without_apart(+things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, h: F.True_(L.apart(things))) -> F.True_(L.apart(M.without(things, floors, sides))):
  %Equal.sym(List<&2, M.Thing>, M.without(things, floors, sides), O.left_of(things, unpicked(things, floors, sides)), without_is(things, floors, sides)) : F.True_(L.apart(_))
  O.apart_left(things, unpicked(things, floors, sides), h)

def hold_apart(+things: List<&2, M.Thing>, +left: List<&2, M.Thing>, h: F.True_(L.apart(things))) -> F.True_(L.apart(M.hold(things, left))):
  %Equal.sym(List<&2, M.Thing>, M.hold(things, left), O.left_of(things, holding(things, left)), hold_is(things, left)) : F.True_(L.apart(_))
  O.apart_left(things, holding(things, left), h)

def in_order(+things: List<&2, M.Thing>, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>, h: F.True_(L.in_order(things))) -> F.True_(L.in_order(M.erase(things, floors, sides))):
  F.both(L.all_held(M.erase(things, floors, sides), M.erase(things, floors, sides)), L.apart(M.erase(things, floors, sides)),
    all_kept(M.without(things, floors, sides), M.without(things, floors, sides)),
    hold_apart(M.without(things, floors, sides), M.without(things, floors, sides), without_apart(things, floors, sides, F.second(L.all_held(things, things), L.apart(things), h))))
