import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T
import ./order.bend as O
import ./erase.bend as E

# Wall, Door and Clear, Finish only and Smooth uphill, the Start, and the settings. For each: what was
# there is there as `changed` says (law 1), and the map stays in order (law 3).

# When every thing on a map becomes something else, one after the other. Before, the first was
# `first`, and now it's `then`.
def one_by_one(+first: M.Thing, +rest: List<&2, M.Thing>, +thing: M.Thing, +then: M.Thing, +more: List<&2, M.Thing>, +now: M.Thing, h: F.True_(L.there(first <> rest, thing)),
    s: F.True_(M.same(first, thing)) -> F.True_(M.same(then, now)), l: F.True_(L.there(rest, thing)) -> F.True_(L.there(more, now))) -> F.True_(L.there(then <> more, now)):
  F.or_one(M.same(first, thing), L.there(rest, thing), Bool.or(M.same(then, now), L.there(more, now)), h,
    e => F.left(M.same(then, now), L.there(more, now), s(e)), e => F.right(M.same(then, now), L.there(more, now), l(e)))

# WHERE THE START FACES

def faced(thing: M.Thing, +facing: Nat) -> M.Thing:
  match thing:
    case M.Start{floor, _}:
      M.Start{floor, facing}
    case thing:
      thing

def face_first(thing: M.Thing, +rest: List<&2, M.Thing>, +facing: Nat) -> {M.face(thing <> rest, facing) == faced(thing, facing) <> M.face(rest, facing) : List<&2, M.Thing>}:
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

def face_there(things: List<&2, M.Thing>, +facing: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) -> F.True_(L.there(M.face(things, facing), faced(thing, facing))):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(False{}), F.never(h))
    case Con{+first, +rest}:
      %Equal.sym(List<&2, M.Thing>, M.face(first <> rest, facing), faced(first, facing) <> M.face(rest, facing), face_first(first, rest, facing)) : F.True_(L.there(_, faced(thing, facing)))
      one_by_one(first, rest, thing, faced(first, facing), M.face(rest, facing), faced(thing, facing), h,
        s => {%F.thing_true(first, thing, s) : F.True_(M.same(faced(first, facing), faced(_, facing))); F.thing_refl(faced(first, facing)) : F.True_(M.same(faced(first, facing), faced(thing, facing)))},
        l => face_there(rest, facing, thing, l))

def face_shapes(things: List<&2, M.Thing>, +facing: Nat) -> O.Same_shapes(M.face(things, facing), things):
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+a, +b}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Floor{a, b}) <> m, O.shapes(M.face(rest, facing)), O.shapes(rest), face_shapes(rest, facing))
    case Con{M.Side{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Side{a, b, c}) <> m, O.shapes(M.face(rest, facing)), O.shapes(rest), face_shapes(rest, facing))
    case Con{M.Portal{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Portal{a, b, c}) <> m, O.shapes(M.face(rest, facing)), O.shapes(rest), face_shapes(rest, facing))
    case Con{M.Finish{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Finish{a, b, c}) <> m, O.shapes(M.face(rest, facing)), O.shapes(rest), face_shapes(rest, facing))
    case Con{M.Start{+a, +b}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Start{a, b}) <> m, O.shapes(M.face(rest, facing)), O.shapes(rest), face_shapes(rest, facing))
    case Con{M.Hung{+a, +b, +c, +d}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Hung{a, b, c, d}) <> m, O.shapes(M.face(rest, facing)), O.shapes(rest), face_shapes(rest, facing))
    case Con{M.Alone{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Alone{a, b, c}) <> m, O.shapes(M.face(rest, facing)), O.shapes(rest), face_shapes(rest, facing))

def faced_is(+facing: Nat, +after: List<&2, M.Thing>, thing: M.Thing) -> {faced(thing, facing) == L.changed(M.Face{facing}, after, thing) : M.Thing}:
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

def face_safe(+things: List<&2, M.Thing>, +facing: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) -> F.True_(L.safe(M.Face{facing}, M.face(things, facing), thing)):
  +new = M.face(things, facing)
  F.right(L.there(new, thing), L.there(new, L.changed(M.Face{facing}, new, thing)),
    {%faced_is(facing, new, thing) : F.True_(L.there(new, _)); face_there(things, facing, thing, h) : F.True_(L.there(new, L.changed(M.Face{facing}, new, thing)))})

def face_order(+things: List<&2, M.Thing>, +facing: Nat, h: F.True_(L.in_order(things))) -> F.True_(L.in_order(M.face(things, facing))):
  O.reshaped(M.face(things, facing), things, face_shapes(things, facing), h)

# ONE SETTING

def reset(thing: M.Thing, +kind: Nat, +number: Nat, +state: Nat) -> M.Thing:
  match thing:
    case M.Alone{+k, +n, old}:
      M.Alone{k, n, Bool.pick(Nat, Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number)), state, old)}
    case thing:
      thing

def reset_first(thing: M.Thing, +rest: List<&2, M.Thing>, +kind: Nat, +number: Nat, +state: Nat) ->
    {M.reset(thing <> rest, kind, number, state) == reset(thing, kind, number, state) <> M.reset(rest, kind, number, state) : List<&2, M.Thing>}:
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

def reset_there(things: List<&2, M.Thing>, +kind: Nat, +number: Nat, +state: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(L.there(M.reset(things, kind, number, state), reset(thing, kind, number, state))):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(False{}), F.never(h))
    case Con{+first, +rest}:
      %Equal.sym(List<&2, M.Thing>, M.reset(first <> rest, kind, number, state), reset(first, kind, number, state) <> M.reset(rest, kind, number, state),
        reset_first(first, rest, kind, number, state)) : F.True_(L.there(_, reset(thing, kind, number, state)))
      one_by_one(first, rest, thing, reset(first, kind, number, state), M.reset(rest, kind, number, state), reset(thing, kind, number, state), h,
        s => {%F.thing_true(first, thing, s) : F.True_(M.same(reset(first, kind, number, state), reset(_, kind, number, state))); F.thing_refl(reset(first, kind, number, state)) :
          F.True_(M.same(reset(first, kind, number, state), reset(thing, kind, number, state)))},
        l => reset_there(rest, kind, number, state, thing, l))

def reset_shapes(things: List<&2, M.Thing>, +kind: Nat, +number: Nat, +state: Nat) -> O.Same_shapes(M.reset(things, kind, number, state), things):
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+a, +b}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Floor{a, b}) <> m, O.shapes(M.reset(rest, kind, number, state)), O.shapes(rest), reset_shapes(rest, kind, number, state))
    case Con{M.Side{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Side{a, b, c}) <> m, O.shapes(M.reset(rest, kind, number, state)), O.shapes(rest), reset_shapes(rest, kind, number, state))
    case Con{M.Portal{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Portal{a, b, c}) <> m, O.shapes(M.reset(rest, kind, number, state)), O.shapes(rest), reset_shapes(rest, kind, number, state))
    case Con{M.Finish{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Finish{a, b, c}) <> m, O.shapes(M.reset(rest, kind, number, state)), O.shapes(rest), reset_shapes(rest, kind, number, state))
    case Con{M.Start{+a, +b}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Start{a, b}) <> m, O.shapes(M.reset(rest, kind, number, state)), O.shapes(rest), reset_shapes(rest, kind, number, state))
    case Con{M.Hung{+a, +b, +c, +d}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Hung{a, b, c, d}) <> m, O.shapes(M.reset(rest, kind, number, state)), O.shapes(rest), reset_shapes(rest, kind, number, state))
    case Con{M.Alone{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Alone{a, b, c}) <> m, O.shapes(M.reset(rest, kind, number, state)), O.shapes(rest), reset_shapes(rest, kind, number, state))

def reset_is(+kind: Nat, +number: Nat, +state: Nat, +after: List<&2, M.Thing>, thing: M.Thing) ->
    {reset(thing, kind, number, state) == L.changed(M.Set{kind, number, state}, after, thing) : M.Thing}:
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

def set_safe(there: Bool, +things: List<&2, M.Thing>, +kind: Nat, +number: Nat, +state: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(L.safe(M.Set{kind, number, state}, M.set(there, things, kind, number, state), thing)):
  match there:
    case True{}:
      F.right(L.there(M.reset(things, kind, number, state), thing), L.there(M.reset(things, kind, number, state), L.changed(M.Set{kind, number, state}, M.reset(things, kind, number, state), thing)),
        {%reset_is(kind, number, state, M.reset(things, kind, number, state), thing) : F.True_(L.there(M.reset(things, kind, number, state), _)); reset_there(things, kind, number, state, thing, h) :
          F.True_(L.there(M.reset(things, kind, number, state), L.changed(M.Set{kind, number, state}, M.reset(things, kind, number, state), thing)))})
    case False{}:
      +new = M.end(things, M.Alone{kind, number, state})
      F.left(L.there(new, thing), L.there(new, L.changed(M.Set{kind, number, state}, new, thing)), T.there_still(things, M.Alone{kind, number, state}, thing, h))

def set_order(there: Bool, +things: List<&2, M.Thing>, +kind: Nat, +number: Nat, +state: Nat, h: F.True_(L.in_order(things))) ->
    F.True_(L.in_order(M.set(there, things, kind, number, state))):
  match there:
    case True{}:
      O.reshaped(M.reset(things, kind, number, state), things, reset_shapes(things, kind, number, state), h)
    case False{}:
      T.one_more(things, M.Alone{kind, number, state}, h, {==}, {==})

# WHERE THE START IS

def not_start(thing: M.Thing) -> Bool:
  match thing:
    case M.Start{_, _}:
      False{}
    case _:
      True{}

def others(things: List<&2, M.Thing>) -> List<&2, Bool>:
  match things:
    case Nil{}:
      Nil{}
    case Con{thing, rest}:
      not_start(thing) <> others(rest)

def no_start_is(things: List<&2, M.Thing>) -> {M.no_start(things) == O.left_of(things, others(things)) : List<&2, M.Thing>}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+a, +b}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Floor{a, b} <> m, M.no_start(rest), O.left_of(rest, others(rest)), no_start_is(rest))
    case Con{M.Side{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Side{a, b, c} <> m, M.no_start(rest), O.left_of(rest, others(rest)), no_start_is(rest))
    case Con{M.Portal{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Portal{a, b, c} <> m, M.no_start(rest), O.left_of(rest, others(rest)), no_start_is(rest))
    case Con{M.Finish{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Finish{a, b, c} <> m, M.no_start(rest), O.left_of(rest, others(rest)), no_start_is(rest))
    case Con{M.Hung{+a, +b, +c, +d}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Hung{a, b, c, d} <> m, M.no_start(rest), O.left_of(rest, others(rest)), no_start_is(rest))
    case Con{M.Alone{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Alone{a, b, c} <> m, M.no_start(rest), O.left_of(rest, others(rest)), no_start_is(rest))
    case Con{M.Start{_, _}, +rest}:
      no_start_is(rest)

def no_start_floors(things: List<&2, M.Thing>) -> T.Same_floors(M.no_start(things), things):
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+n, +at}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Floor{n, at} <> m, T.floors_of(M.no_start(rest)), T.floors_of(rest), no_start_floors(rest))
    case Con{M.Side{_, _, _}, +rest}:
      no_start_floors(rest)
    case Con{M.Portal{_, _, _}, +rest}:
      no_start_floors(rest)
    case Con{M.Finish{_, _, _}, +rest}:
      no_start_floors(rest)
    case Con{M.Start{_, _}, +rest}:
      no_start_floors(rest)
    case Con{M.Hung{_, _, _, _}, +rest}:
      no_start_floors(rest)
    case Con{M.Alone{_, _, _}, +rest}:
      no_start_floors(rest)

def other_there(things: List<&2, M.Thing>, +thing: M.Thing, +o: F.True_(not_start(thing)), h: F.True_(L.there(things, thing))) -> F.True_(L.there(O.left_of(things, others(things)), thing)):
  match things:
    case Nil{}:
      h
    case Con{+first, +rest}:
      F.or_one(M.same(first, thing), L.there(rest, thing), L.there(M.put(not_start(first), first, O.left_of(rest, others(rest))), thing), h,
        +s => E.put_there(not_start(first), first, O.left_of(rest, others(rest)), thing,
          {%Equal.sym(M.Thing, first, thing, F.thing_true(first, thing, s)) : F.True_(not_start(_)); o : F.True_(not_start(first))}, s),
        l => E.put_later(not_start(first), first, O.left_of(rest, others(rest)), thing, other_there(rest, thing, o, l)))

def no_start_there(+things: List<&2, M.Thing>, +thing: M.Thing, o: F.True_(not_start(thing)), h: F.True_(L.there(things, thing))) -> F.True_(L.there(M.no_start(things), thing)):
  %Equal.sym(List<&2, M.Thing>, M.no_start(things), O.left_of(things, others(things)), no_start_is(things)) : F.True_(L.there(_, thing))
  other_there(things, thing, o, h)

def starts_first(thing: M.Thing, +old: Nat, +facing: Nat, +rest: List<&2, M.Thing>, +number: Nat, s: F.True_(M.same(thing, M.Start{old, facing})), e: F.True_(Nat.is_eq(old, number))) ->
    F.True_(M.starts(thing <> rest, number)):
  %Equal.sym(M.Thing, thing, M.Start{old, facing}, F.thing_true(thing, M.Start{old, facing}, s)) : F.True_(M.starts(_ <> rest, number))
  F.left(Nat.is_eq(old, number), M.starts(rest, number), e)

def starts_later(thing: M.Thing, +rest: List<&2, M.Thing>, +number: Nat, h: F.True_(M.starts(rest, number))) -> F.True_(M.starts(thing <> rest, number)):
  match thing:
    case M.Start{+f, +s}:
      F.right(Nat.is_eq(f, number), M.starts(rest, number), h)
    case M.Floor{_, _}:
      h
    case M.Side{_, _, _}:
      h
    case M.Portal{_, _, _}:
      h
    case M.Finish{_, _, _}:
      h
    case M.Hung{_, _, _, _}:
      h
    case M.Alone{_, _, _}:
      h

def starts_there(things: List<&2, M.Thing>, +old: Nat, +facing: Nat, +number: Nat, h: F.True_(L.there(things, M.Start{old, facing})), +e: F.True_(Nat.is_eq(old, number))) ->
    F.True_(M.starts(things, number)):
  match things:
    case Nil{}:
      h
    case Con{+first, +rest}:
      F.or_one(M.same(first, M.Start{old, facing}), L.there(rest, M.Start{old, facing}), M.starts(first <> rest, number), h, s => starts_first(first, old, facing, rest, number, s, e),
        l => starts_later(first, rest, number, starts_there(rest, old, facing, number, l, e)))

def begun_floor(+things: List<&2, M.Thing>, +number: Nat, f: F.True_(M.has(things, number))) -> F.True_(L.floor(M.end(M.no_start(things), M.Start{number, 0n}), number)):
  T.floor_still(M.no_start(things), M.Start{number, 0n}, number, F.from(L.floor(M.no_start(things), number), L.floor(things, number),
    T.same_floor(M.no_start(things), things, number, no_start_floors(things)), F.to(M.has(things, number), L.floor(things, number), T.has_is(things, number), f)))

def begun_start(+things: List<&2, M.Thing>, +number: Nat, +old: Nat, +facing: Nat, a: F.False_(M.starts(things, number)), f: F.True_(M.has(things, number)),
    h: F.True_(L.there(things, M.Start{old, facing}))) ->
    F.True_(L.there(M.end(M.no_start(things), M.Start{number, 0n}), L.changed(M.Begin{number}, M.end(M.no_start(things), M.Start{number, 0n}), M.Start{old, facing}))):
  +new = M.end(M.no_start(things), M.Start{number, 0n})
  %Equal.sym(Bool, Bool.and(L.floor(new, number), Bool.not(Nat.is_eq(old, number))), True{},
    F.both(L.floor(new, number), Bool.not(Nat.is_eq(old, number)), begun_floor(things, number, f),
      F.not_so(Nat.is_eq(old, number), F.deny(Nat.is_eq(old, number), e => F.clash(M.starts(things, number), a, starts_there(things, old, facing, number, h, e)))))) :
    F.True_(L.there(new, Bool.pick(M.Thing, _, M.Start{number, 0n}, M.Start{old, facing})))
  T.there_last(M.no_start(things), M.Start{number, 0n})

def begun_safe(+things: List<&2, M.Thing>, +number: Nat, thing: M.Thing, a: F.False_(M.starts(things, number)), f: F.True_(M.has(things, number)), h: F.True_(L.there(things, thing))) ->
    F.True_(L.safe(M.Begin{number}, M.end(M.no_start(things), M.Start{number, 0n}), thing)):
  match thing:
    case M.Start{+old, +facing}:
      +new = M.end(M.no_start(things), M.Start{number, 0n})
      F.right(L.there(new, M.Start{old, facing}), L.there(new, L.changed(M.Begin{number}, new, M.Start{old, facing})), begun_start(things, number, old, facing, a, f, h))
    case M.Floor{+a, +b}:
      F.left(L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Floor{a, b}), L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Floor{a, b}),
        T.there_still(M.no_start(things), M.Start{number, 0n}, M.Floor{a, b}, no_start_there(things, M.Floor{a, b}, {==}, h)))
    case M.Side{+a, +b, +c}:
      F.left(L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Side{a, b, c}), L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Side{a, b, c}),
        T.there_still(M.no_start(things), M.Start{number, 0n}, M.Side{a, b, c}, no_start_there(things, M.Side{a, b, c}, {==}, h)))
    case M.Portal{+a, +b, +c}:
      F.left(L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Portal{a, b, c}), L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Portal{a, b, c}),
        T.there_still(M.no_start(things), M.Start{number, 0n}, M.Portal{a, b, c}, no_start_there(things, M.Portal{a, b, c}, {==}, h)))
    case M.Finish{+a, +b, +c}:
      F.left(L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Finish{a, b, c}), L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Finish{a, b, c}),
        T.there_still(M.no_start(things), M.Start{number, 0n}, M.Finish{a, b, c}, no_start_there(things, M.Finish{a, b, c}, {==}, h)))
    case M.Hung{+a, +b, +c, +d}:
      F.left(L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Hung{a, b, c, d}), L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Hung{a, b, c, d}),
        T.there_still(M.no_start(things), M.Start{number, 0n}, M.Hung{a, b, c, d}, no_start_there(things, M.Hung{a, b, c, d}, {==}, h)))
    case M.Alone{+a, +b, +c}:
      F.left(L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Alone{a, b, c}), L.there(M.end(M.no_start(things), M.Start{number, 0n}), M.Alone{a, b, c}),
        T.there_still(M.no_start(things), M.Start{number, 0n}, M.Alone{a, b, c}, no_start_there(things, M.Alone{a, b, c}, {==}, h)))

def begin_safe(already: Bool, floor: Bool, +things: List<&2, M.Thing>, +number: Nat, +thing: M.Thing, a: {M.starts(things, number) == already : Bool}, f: {M.has(things, number) == floor : Bool},
    h: F.True_(L.there(things, thing))) -> F.True_(L.safe(M.Begin{number}, M.begin(already, floor, things, number), thing)):
  match already floor:
    case True{} True{}:
      F.left(L.there(things, thing), L.there(things, L.changed(M.Begin{number}, things, thing)), h)
    case True{} False{}:
      F.left(L.there(things, thing), L.there(things, L.changed(M.Begin{number}, things, thing)), h)
    case False{} False{}:
      F.left(L.there(things, thing), L.there(things, L.changed(M.Begin{number}, things, thing)), h)
    case False{} True{}:
      begun_safe(things, number, thing, a, f, h)

def no_start_order(+things: List<&2, M.Thing>, +h: F.True_(L.in_order(things))) -> F.True_(L.in_order(M.no_start(things))):
  +left = O.left_of(things, others(things))
  F.both(L.all_held(M.no_start(things), M.no_start(things)), L.apart(M.no_start(things)),
    F.from(L.all_held(M.no_start(things), M.no_start(things)), L.all_held(M.no_start(things), things), T.same_all_held(M.no_start(things), M.no_start(things), things, no_start_floors(things)),
      {%Equal.sym(List<&2, M.Thing>, M.no_start(things), left, no_start_is(things)) : F.True_(L.all_held(_, things));
        O.held_left(things, others(things), things, F.first(L.all_held(things, things), L.apart(things), h)) : F.True_(L.all_held(M.no_start(things), things))}),
    {%Equal.sym(List<&2, M.Thing>, M.no_start(things), left, no_start_is(things)) : F.True_(L.apart(_));
      O.apart_left(things, others(things), F.second(L.all_held(things, things), L.apart(things), h)) : F.True_(L.apart(M.no_start(things)))})

def begin_order(already: Bool, floor: Bool, +things: List<&2, M.Thing>, +number: Nat, f: {M.has(things, number) == floor : Bool}, h: F.True_(L.in_order(things))) ->
    F.True_(L.in_order(M.begin(already, floor, things, number))):
  match already floor:
    case True{} True{}:
      h
    case True{} False{}:
      h
    case False{} False{}:
      h
    case False{} True{}:
      T.one_more(M.no_start(things), M.Start{number, 0n}, no_start_order(things, h), begun_floor(things, number, f), {==})

# WALL, DOOR AND CLEAR

def resort(thing: M.Thing, +line: M.Line, +sort: Nat) -> M.Thing:
  match thing:
    case M.Side{n, +on, old}:
      M.Side{n, on, Bool.pick(Nat, M.same_line(on, line), sort, old)}
    case thing:
      thing

def resort_first(thing: M.Thing, +rest: List<&2, M.Thing>, +line: M.Line, +sort: Nat) -> {M.resort(thing <> rest, line, sort) == resort(thing, line, sort) <> M.resort(rest, line, sort) : List<&2, M.Thing>}:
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

def resort_there(things: List<&2, M.Thing>, +line: M.Line, +sort: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) -> F.True_(L.there(M.resort(things, line, sort), resort(thing, line, sort))):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(False{}), F.never(h))
    case Con{+first, +rest}:
      %Equal.sym(List<&2, M.Thing>, M.resort(first <> rest, line, sort), resort(first, line, sort) <> M.resort(rest, line, sort), resort_first(first, rest, line, sort)) :
        F.True_(L.there(_, resort(thing, line, sort)))
      one_by_one(first, rest, thing, resort(first, line, sort), M.resort(rest, line, sort), resort(thing, line, sort), h,
        s => {%F.thing_true(first, thing, s) : F.True_(M.same(resort(first, line, sort), resort(_, line, sort))); F.thing_refl(resort(first, line, sort)) :
          F.True_(M.same(resort(first, line, sort), resort(thing, line, sort)))},
        l => resort_there(rest, line, sort, thing, l))

def resort_shapes(things: List<&2, M.Thing>, +line: M.Line, +sort: Nat) -> O.Same_shapes(M.resort(things, line, sort), things):
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+a, +b}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Floor{a, b}) <> m, O.shapes(M.resort(rest, line, sort)), O.shapes(rest), resort_shapes(rest, line, sort))
    case Con{M.Side{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Side{a, b, c}) <> m, O.shapes(M.resort(rest, line, sort)), O.shapes(rest), resort_shapes(rest, line, sort))
    case Con{M.Portal{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Portal{a, b, c}) <> m, O.shapes(M.resort(rest, line, sort)), O.shapes(rest), resort_shapes(rest, line, sort))
    case Con{M.Finish{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Finish{a, b, c}) <> m, O.shapes(M.resort(rest, line, sort)), O.shapes(rest), resort_shapes(rest, line, sort))
    case Con{M.Start{+a, +b}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Start{a, b}) <> m, O.shapes(M.resort(rest, line, sort)), O.shapes(rest), resort_shapes(rest, line, sort))
    case Con{M.Hung{+a, +b, +c, +d}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Hung{a, b, c, d}) <> m, O.shapes(M.resort(rest, line, sort)), O.shapes(rest), resort_shapes(rest, line, sort))
    case Con{M.Alone{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Alone{a, b, c}) <> m, O.shapes(M.resort(rest, line, sort)), O.shapes(rest), resort_shapes(rest, line, sort))

# What a thing is after all these lines were drawn.
def drawn(thing: M.Thing, +lines: List<&2, M.Line>, +sort: Nat) -> M.Thing:
  match thing:
    case M.Side{n, +on, old}:
      M.Side{n, on, Bool.pick(Nat, L.line_in(lines, on), sort, old)}
    case thing:
      thing

def drawn_is(+lines: List<&2, M.Line>, +sort: Nat, +after: List<&2, M.Thing>, thing: M.Thing) -> {drawn(thing, lines, sort) == L.changed(M.Draw{lines, sort}, after, thing) : M.Thing}:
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

def drawn_none(thing: M.Thing, +sort: Nat) -> {thing == drawn(thing, Nil{}, sort) : M.Thing}:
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

def pick_two(p: Bool, q: Bool, +new: Nat, +old: Nat) -> {Bool.pick(Nat, q, new, Bool.pick(Nat, p, new, old)) == Bool.pick(Nat, Bool.or(p, q), new, old) : Nat}:
  match p q:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def drawn_more(thing: M.Thing, +line: M.Line, +rest: List<&2, M.Line>, +sort: Nat) -> {drawn(resort(thing, line, sort), rest, sort) == drawn(thing, line <> rest, sort) : M.Thing}:
  match thing:
    case M.Side{+n, +on, +old}:
      %F.line_sym(on, line) : {drawn(resort(M.Side{n, on, old}, line, sort), rest, sort) == M.Side{n, on, Bool.pick(Nat, Bool.or(_, L.line_in(rest, on)), sort, old)} : M.Thing}
      Equal.cong(Nat, M.Thing, s => M.Side{n, on, s}, Bool.pick(Nat, L.line_in(rest, on), sort, Bool.pick(Nat, M.same_line(on, line), sort, old)),
        Bool.pick(Nat, Bool.or(M.same_line(on, line), L.line_in(rest, on)), sort, old), pick_two(M.same_line(on, line), L.line_in(rest, on), sort, old))
    case M.Floor{_, _}:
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

def on_there(things: List<&2, M.Thing>, +n: Nat, +on: M.Line, +old: Nat, +line: M.Line, h: F.True_(L.there(things, M.Side{n, on, old})), +e: F.True_(M.same_line(on, line))) ->
    F.True_(L.side_on(things, line)):
  match things:
    case Nil{}:
      h
    case Con{+first, +rest}:
      F.from(L.side_on(first <> rest, line), Bool.or(T.is_on(first, line), L.side_on(rest, line)), T.on_first(first, rest, line),
        F.or_one(M.same(first, M.Side{n, on, old}), L.there(rest, M.Side{n, on, old}), Bool.or(T.is_on(first, line), L.side_on(rest, line)), h,
          s => F.left(T.is_on(first, line), L.side_on(rest, line),
            {%Equal.sym(M.Thing, first, M.Side{n, on, old}, F.thing_true(first, M.Side{n, on, old}, s)) : F.True_(T.is_on(_, line)); e : F.True_(T.is_on(first, line))}),
          l => F.right(T.is_on(first, line), L.side_on(rest, line), on_there(rest, n, on, old, line, l, e))))

# Where no side is, none gets another sort.
def resort_none(thing: M.Thing, +things: List<&2, M.Thing>, +line: M.Line, +sort: Nat, no: F.False_(M.on(things, line)), h: F.True_(L.there(things, thing))) -> {thing == resort(thing, line, sort) : M.Thing}:
  match thing:
    case M.Side{+n, +on, +old}:
      %Equal.sym(Bool, M.same_line(on, line), False{}, F.deny(M.same_line(on, line), e => F.clash(L.side_on(things, line),
        F.to_no(M.on(things, line), L.side_on(things, line), T.on_is(things, line), no), on_there(things, n, on, old, line, h, e)))) :
        {M.Side{n, on, old} == M.Side{n, on, Bool.pick(Nat, _, sort, old)} : M.Thing}
      {==}
    case M.Floor{_, _}:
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

def draw_one(there: Bool, floor: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +line: M.Line, +sort: Nat, +thing: M.Thing, a: {M.on(things, line) == there : Bool}, +h: F.True_(L.there(things, thing))) ->
    F.True_(L.there(M.things(M.draw.if(there, floor, M.Version{things, f, s, p}, line, sort)), resort(thing, line, sort))):
  match there floor:
    case True{} True{}:
      resort_there(things, line, sort, thing, h)
    case True{} False{}:
      resort_there(things, line, sort, thing, h)
    case False{} True{}:
      %resort_none(thing, things, line, sort, a, h) : F.True_(L.there(M.end(things, M.Side{1n+s, line, sort}), _))
      T.there_still(things, M.Side{1n+s, line, sort}, thing, h)
    case False{} False{}:
      %resort_none(thing, things, line, sort, a, h) : F.True_(L.there(things, _))
      h

def draw_there(lines: List<&2, M.Line>, map: M.Version, +sort: Nat, +thing: M.Thing, h: F.True_(L.there(M.things(map), thing))) ->
    F.True_(L.there(M.things(M.draw(lines, map, sort)), drawn(thing, lines, sort))):
  match lines map:
    case Nil{} +map:
      %drawn_none(thing, sort) : F.True_(L.there(M.things(map), _))
      h
    case Con{+line, +rest} M.Version{+things, +f, +s, +p}:
      +next = M.draw.if(M.on(things, line), M.beside(things, line), M.Version{things, f, s, p}, line, sort)
      %drawn_more(thing, line, rest, sort) : F.True_(L.there(M.things(M.draw(rest, next, sort)), _))
      draw_there(rest, next, sort, resort(thing, line, sort), draw_one(M.on(things, line), M.beside(things, line), things, f, s, p, line, sort, thing, {==}, h))

def draw_safe(+lines: List<&2, M.Line>, +map: M.Version, +sort: Nat, +thing: M.Thing, h: F.True_(L.there(M.things(map), thing))) ->
    F.True_(L.safe(M.Draw{lines, sort}, M.things(M.draw(lines, map, sort)), thing)):
  +new = M.things(M.draw(lines, map, sort))
  F.right(L.there(new, thing), L.there(new, L.changed(M.Draw{lines, sort}, new, thing)),
    {%drawn_is(lines, sort, new, thing) : F.True_(L.there(new, _)); draw_there(lines, map, sort, thing, h) : F.True_(L.there(new, L.changed(M.Draw{lines, sort}, new, thing)))})

def draw_order.if(there: Bool, floor: Bool, +things: List<&2, M.Thing>, +f: Nat, +s: Nat, +p: Nat, +line: M.Line, +sort: Nat, a: {M.on(things, line) == there : Bool}, b: {M.beside(things, line) == floor : Bool},
    h: F.True_(L.in_order(things))) -> F.True_(L.in_order(M.things(M.draw.if(there, floor, M.Version{things, f, s, p}, line, sort)))):
  match there floor:
    case True{} True{}:
      O.reshaped(M.resort(things, line, sort), things, resort_shapes(things, line, sort), h)
    case True{} False{}:
      O.reshaped(M.resort(things, line, sort), things, resort_shapes(things, line, sort), h)
    case False{} True{}:
      T.one_more(things, M.Side{1n+s, line, sort}, h, T.beside_still(things, M.Side{1n+s, line, sort}, line, F.to(M.beside(things, line), L.beside(things, line), T.beside_is(things, line), b)),
        F.not_so(L.side_on(things, line), F.to_no(M.on(things, line), L.side_on(things, line), T.on_is(things, line), a)))
    case False{} False{}:
      h

def draw_order(lines: List<&2, M.Line>, map: M.Version, +sort: Nat, h: F.True_(L.in_order(M.things(map)))) -> F.True_(L.in_order(M.things(M.draw(lines, map, sort)))):
  match lines map:
    case Nil{} +map:
      h
    case Con{+line, +rest} M.Version{+things, +f, +s, +p}:
      draw_order(rest, M.draw.if(M.on(things, line), M.beside(things, line), M.Version{things, f, s, p}, line, sort), sort,
        draw_order.if(M.on(things, line), M.beside(things, line), things, f, s, p, line, sort, {==}, {==}, h))

# FINISH ONLY AND SMOOTH UPHILL, and the Steps and Ramps that come with floors

def refinish(thing: M.Thing, +one: Nat, +other: Nat, +sort: Nat) -> M.Thing:
  match thing:
    case M.Finish{+a, +b, old}:
      M.Finish{a, b, Bool.pick(Nat, M.is_pair(a, b, one, other), sort, old)}
    case thing:
      thing

def refinish_first(thing: M.Thing, +rest: List<&2, M.Thing>, +one: Nat, +other: Nat, +sort: Nat) ->
    {M.refinish(thing <> rest, one, other, sort) == refinish(thing, one, other, sort) <> M.refinish(rest, one, other, sort) : List<&2, M.Thing>}:
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, _, _}:
      {==}
    case M.Portal{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}
    case M.Finish{_, _, _}:
      {==}

def refinish_there(things: List<&2, M.Thing>, +one: Nat, +other: Nat, +sort: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(L.there(M.refinish(things, one, other, sort), refinish(thing, one, other, sort))):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(False{}), F.never(h))
    case Con{+first, +rest}:
      %Equal.sym(List<&2, M.Thing>, M.refinish(first <> rest, one, other, sort), refinish(first, one, other, sort) <> M.refinish(rest, one, other, sort), refinish_first(first, rest, one, other, sort)) :
        F.True_(L.there(_, refinish(thing, one, other, sort)))
      one_by_one(first, rest, thing, refinish(first, one, other, sort), M.refinish(rest, one, other, sort), refinish(thing, one, other, sort), h,
        s => {%F.thing_true(first, thing, s) : F.True_(M.same(refinish(first, one, other, sort), refinish(_, one, other, sort))); F.thing_refl(refinish(first, one, other, sort)) :
          F.True_(M.same(refinish(first, one, other, sort), refinish(thing, one, other, sort)))},
        l => refinish_there(rest, one, other, sort, thing, l))

def refinish_shapes(things: List<&2, M.Thing>, +one: Nat, +other: Nat, +sort: Nat) -> O.Same_shapes(M.refinish(things, one, other, sort), things):
  match things:
    case Nil{}:
      {==}
    case Con{M.Floor{+a, +b}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Floor{a, b}) <> m, O.shapes(M.refinish(rest, one, other, sort)), O.shapes(rest), refinish_shapes(rest, one, other, sort))
    case Con{M.Side{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Side{a, b, c}) <> m, O.shapes(M.refinish(rest, one, other, sort)), O.shapes(rest), refinish_shapes(rest, one, other, sort))
    case Con{M.Portal{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Portal{a, b, c}) <> m, O.shapes(M.refinish(rest, one, other, sort)), O.shapes(rest), refinish_shapes(rest, one, other, sort))
    case Con{M.Start{+a, +b}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Start{a, b}) <> m, O.shapes(M.refinish(rest, one, other, sort)), O.shapes(rest), refinish_shapes(rest, one, other, sort))
    case Con{M.Hung{+a, +b, +c, +d}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Hung{a, b, c, d}) <> m, O.shapes(M.refinish(rest, one, other, sort)), O.shapes(rest), refinish_shapes(rest, one, other, sort))
    case Con{M.Alone{+a, +b, +c}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => O.shape(M.Alone{a, b, c}) <> m, O.shapes(M.refinish(rest, one, other, sort)), O.shapes(rest), refinish_shapes(rest, one, other, sort))
    case Con{M.Finish{+a, +b, +old}, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, m => M.Finish{a, b, 0n} <> m, O.shapes(M.refinish(rest, one, other, sort)), O.shapes(rest), refinish_shapes(rest, one, other, sort))

# What a thing is after the finish was painted on all these pairs.
def connected(thing: M.Thing, +pairs: List<&2, M.Tie>, +sort: Nat) -> M.Thing:
  match thing:
    case M.Finish{+a, +b, old}:
      M.Finish{a, b, Bool.pick(Nat, L.pair_in(pairs, a, b), sort, old)}
    case thing:
      thing

def connected_is(+pairs: List<&2, M.Tie>, +sort: Nat, +after: List<&2, M.Thing>, thing: M.Thing) -> {connected(thing, pairs, sort) == L.changed(M.Connect{pairs, sort}, after, thing) : M.Thing}:
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, _, _}:
      {==}
    case M.Portal{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}
    case M.Finish{_, _, _}:
      {==}

def connected_none(thing: M.Thing, +sort: Nat) -> {thing == connected(thing, Nil{}, sort) : M.Thing}:
  match thing:
    case M.Floor{_, _}:
      {==}
    case M.Side{_, _, _}:
      {==}
    case M.Portal{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}
    case M.Finish{_, _, _}:
      {==}

# The model and the law ask in another order whether a pair is this one.
def pair_is(+a: Nat, +b: Nat, +one: Nat, +other: Nat) ->
    {M.is_pair(a, b, one, other) == Bool.or(Bool.and(Nat.is_eq(one, a), Nat.is_eq(other, b)), Bool.and(Nat.is_eq(one, b), Nat.is_eq(other, a))) : Bool}:
  F.or_same(Bool.and(Nat.is_eq(a, one), Nat.is_eq(b, other)), Bool.and(Nat.is_eq(a, other), Nat.is_eq(b, one)),
    Bool.and(Nat.is_eq(one, a), Nat.is_eq(other, b)), Bool.and(Nat.is_eq(one, b), Nat.is_eq(other, a)),
    F.and_same(Nat.is_eq(a, one), Nat.is_eq(b, other), Nat.is_eq(one, a), Nat.is_eq(other, b), F.eq_sym(a, one), F.eq_sym(b, other)),
    Equal.trans(Bool, Bool.and(Nat.is_eq(a, other), Nat.is_eq(b, one)), Bool.and(Nat.is_eq(other, a), Nat.is_eq(one, b)), Bool.and(Nat.is_eq(one, b), Nat.is_eq(other, a)),
      F.and_same(Nat.is_eq(a, other), Nat.is_eq(b, one), Nat.is_eq(other, a), Nat.is_eq(one, b), F.eq_sym(a, other), F.eq_sym(b, one)), F.and_turn(Nat.is_eq(other, a), Nat.is_eq(one, b))))

def connected_more(thing: M.Thing, +one: Nat, +other: Nat, +rest: List<&2, M.Tie>, +sort: Nat) ->
    {connected(refinish(thing, one, other, sort), rest, sort) == connected(thing, M.Tie{one, other} <> rest, sort) : M.Thing}:
  match thing:
    case M.Finish{+a, +b, +old}:
      %pair_is(a, b, one, other) : {connected(refinish(M.Finish{a, b, old}, one, other, sort), rest, sort) == M.Finish{a, b, Bool.pick(Nat, Bool.or(_, L.pair_in(rest, a, b)), sort, old)} : M.Thing}
      Equal.cong(Nat, M.Thing, s => M.Finish{a, b, s}, Bool.pick(Nat, L.pair_in(rest, a, b), sort, Bool.pick(Nat, M.is_pair(a, b, one, other), sort, old)),
        Bool.pick(Nat, Bool.or(M.is_pair(a, b, one, other), L.pair_in(rest, a, b)), sort, old), pick_two(M.is_pair(a, b, one, other), L.pair_in(rest, a, b), sort, old))
    case M.Floor{_, _}:
      {==}
    case M.Side{_, _, _}:
      {==}
    case M.Portal{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}

def joined_later(thing: M.Thing, +rest: List<&2, M.Thing>, +one: Nat, +other: Nat, h: F.True_(M.joined(rest, one, other))) -> F.True_(M.joined(thing <> rest, one, other)):
  match thing:
    case M.Finish{+a, +b, +old}:
      F.right(M.is_pair(a, b, one, other), M.joined(rest, one, other), h)
    case M.Floor{_, _}:
      h
    case M.Side{_, _, _}:
      h
    case M.Portal{_, _, _}:
      h
    case M.Start{_, _}:
      h
    case M.Hung{_, _, _, _}:
      h
    case M.Alone{_, _, _}:
      h

def joined_first(thing: M.Thing, +a: Nat, +b: Nat, +old: Nat, +rest: List<&2, M.Thing>, +one: Nat, +other: Nat, s: F.True_(M.same(thing, M.Finish{a, b, old})), e: F.True_(M.is_pair(a, b, one, other))) ->
    F.True_(M.joined(thing <> rest, one, other)):
  %Equal.sym(M.Thing, thing, M.Finish{a, b, old}, F.thing_true(thing, M.Finish{a, b, old}, s)) : F.True_(M.joined(_ <> rest, one, other))
  F.left(M.is_pair(a, b, one, other), M.joined(rest, one, other), e)

def joined_there(things: List<&2, M.Thing>, +a: Nat, +b: Nat, +old: Nat, +one: Nat, +other: Nat, h: F.True_(L.there(things, M.Finish{a, b, old})), +e: F.True_(M.is_pair(a, b, one, other))) ->
    F.True_(M.joined(things, one, other)):
  match things:
    case Nil{}:
      h
    case Con{+first, +rest}:
      F.or_one(M.same(first, M.Finish{a, b, old}), L.there(rest, M.Finish{a, b, old}), M.joined(first <> rest, one, other), h, s => joined_first(first, a, b, old, rest, one, other, s, e),
        l => joined_later(first, rest, one, other, joined_there(rest, a, b, old, one, other, l, e)))

def refinish_none(thing: M.Thing, +things: List<&2, M.Thing>, +one: Nat, +other: Nat, +sort: Nat, no: F.False_(M.joined(things, one, other)), h: F.True_(L.there(things, thing))) ->
    {thing == refinish(thing, one, other, sort) : M.Thing}:
  match thing:
    case M.Finish{+a, +b, +old}:
      %Equal.sym(Bool, M.is_pair(a, b, one, other), False{}, F.deny(M.is_pair(a, b, one, other), e => F.clash(M.joined(things, one, other), no, joined_there(things, a, b, old, one, other, h, e)))) :
        {M.Finish{a, b, old} == M.Finish{a, b, Bool.pick(Nat, _, sort, old)} : M.Thing}
      {==}
    case M.Floor{_, _}:
      {==}
    case M.Side{_, _, _}:
      {==}
    case M.Portal{_, _, _}:
      {==}
    case M.Start{_, _}:
      {==}
    case M.Hung{_, _, _, _}:
      {==}
    case M.Alone{_, _, _}:
      {==}

def finish_one(there: Bool, both: Bool, +things: List<&2, M.Thing>, +one: Nat, +other: Nat, +sort: Nat, +thing: M.Thing, a: {M.joined(things, one, other) == there : Bool}, +h: F.True_(L.there(things, thing))) ->
    F.True_(L.there(M.finish.if(there, both, things, one, other, sort), refinish(thing, one, other, sort))):
  match there both:
    case True{} True{}:
      refinish_there(things, one, other, sort, thing, h)
    case True{} False{}:
      refinish_there(things, one, other, sort, thing, h)
    case False{} True{}:
      %refinish_none(thing, things, one, other, sort, a, h) : F.True_(L.there(M.end(things, M.Finish{one, other, sort}), _))
      T.there_still(things, M.Finish{one, other, sort}, thing, h)
    case False{} False{}:
      %refinish_none(thing, things, one, other, sort, a, h) : F.True_(L.there(things, _))
      h

def connect_there(pairs: List<&2, M.Tie>, +things: List<&2, M.Thing>, +sort: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(L.there(M.connect(pairs, things, sort), connected(thing, pairs, sort))):
  match pairs:
    case Nil{}:
      %connected_none(thing, sort) : F.True_(L.there(things, _))
      h
    case Con{M.Tie{+one, +other}, +rest}:
      +next = M.finish.if(M.joined(things, one, other), Bool.and(M.has(things, one), M.has(things, other)), things, one, other, sort)
      %connected_more(thing, one, other, rest, sort) : F.True_(L.there(M.connect(rest, next, sort), _))
      connect_there(rest, next, sort, refinish(thing, one, other, sort), finish_one(M.joined(things, one, other), Bool.and(M.has(things, one), M.has(things, other)), things, one, other, sort, thing, {==}, h))

def connect_safe(+pairs: List<&2, M.Tie>, +things: List<&2, M.Thing>, +sort: Nat, +thing: M.Thing, h: F.True_(L.there(things, thing))) ->
    F.True_(L.safe(M.Connect{pairs, sort}, M.connect(pairs, things, sort), thing)):
  +new = M.connect(pairs, things, sort)
  F.right(L.there(new, thing), L.there(new, L.changed(M.Connect{pairs, sort}, new, thing)),
    {%connected_is(pairs, sort, new, thing) : F.True_(L.there(new, _)); connect_there(pairs, things, sort, thing, h) : F.True_(L.there(new, L.changed(M.Connect{pairs, sort}, new, thing)))})

def finish_held(+things: List<&2, M.Thing>, +one: Nat, +other: Nat, +sort: Nat, h: F.True_(Bool.and(M.has(things, one), M.has(things, other)))) ->
    F.True_(L.held(M.end(things, M.Finish{one, other, sort}), M.Finish{one, other, sort})):
  T.held_still(things, M.Finish{one, other, sort}, M.Finish{one, other, sort}, F.to(M.held(things, M.Finish{one, other, sort}), L.held(things, M.Finish{one, other, sort}), T.held_is(things, M.Finish{one, other, sort}), h))

def finish_order(there: Bool, both: Bool, +things: List<&2, M.Thing>, +one: Nat, +other: Nat, +sort: Nat, b: {Bool.and(M.has(things, one), M.has(things, other)) == both : Bool},
    h: F.True_(L.in_order(things))) -> F.True_(L.in_order(M.finish.if(there, both, things, one, other, sort))):
  match there both:
    case True{} True{}:
      O.reshaped(M.refinish(things, one, other, sort), things, refinish_shapes(things, one, other, sort), h)
    case True{} False{}:
      O.reshaped(M.refinish(things, one, other, sort), things, refinish_shapes(things, one, other, sort), h)
    case False{} True{}:
      T.one_more(things, M.Finish{one, other, sort}, h, finish_held(things, one, other, sort, b), {==})
    case False{} False{}:
      h

def connect_order(pairs: List<&2, M.Tie>, +things: List<&2, M.Thing>, +sort: Nat, h: F.True_(L.in_order(things))) -> F.True_(L.in_order(M.connect(pairs, things, sort))):
  match pairs:
    case Nil{}:
      h
    case Con{M.Tie{+one, +other}, +rest}:
      connect_order(rest, M.finish.if(M.joined(things, one, other), Bool.and(M.has(things, one), M.has(things, other)), things, one, other, sort), sort,
        finish_order(M.joined(things, one, other), Bool.and(M.has(things, one), M.has(things, other)), things, one, other, sort, {==}, h))

# No floor comes or goes with that.

def finish_floors(there: Bool, both: Bool, +things: List<&2, M.Thing>, +one: Nat, +other: Nat, +sort: Nat) -> T.Same_floors(M.finish.if(there, both, things, one, other, sort), things):
  match there both:
    case True{} True{}:
      O.reshaped_floors(M.refinish(things, one, other, sort), things, refinish_shapes(things, one, other, sort))
    case True{} False{}:
      O.reshaped_floors(M.refinish(things, one, other, sort), things, refinish_shapes(things, one, other, sort))
    case False{} True{}:
      T.floors_end(things, M.Finish{one, other, sort}, {==})
    case False{} False{}:
      {==}

def connect_floors(pairs: List<&2, M.Tie>, +things: List<&2, M.Thing>, +sort: Nat) -> T.Same_floors(M.connect(pairs, things, sort), things):
  match pairs:
    case Nil{}:
      {==}
    case Con{M.Tie{+one, +other}, +rest}:
      +next = M.finish.if(M.joined(things, one, other), Bool.and(M.has(things, one), M.has(things, other)), things, one, other, sort)
      Equal.trans(List<&2, M.Thing>, T.floors_of(M.connect(rest, next, sort)), T.floors_of(next), T.floors_of(things), connect_floors(rest, next, sort),
        finish_floors(M.joined(things, one, other), Bool.and(M.has(things, one), M.has(things, other)), things, one, other, sort))
