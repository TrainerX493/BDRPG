import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T

# LAW 2, ONE CHANGE

# No number of this kind is above `top`.
def up_to(numbers: List<&2, M.Number>, +kind: Nat, +top: Nat) -> Bool:
  match numbers:
    case Nil{}:
      True{}
    case Con{M.Number{k, n}, rest}:
      Bool.and(Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, top)), up_to(rest, kind, top))

def up_to_more(numbers: List<&2, M.Number>, +kind: Nat, +top: Nat, +more: Nat, +le: F.True_(Nat.is_le(top, more)), +h: F.True_(up_to(numbers, kind, top))) ->
    F.True_(up_to(numbers, kind, more)):
  match numbers:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      +here = Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, top))
      F.both(Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, more)), up_to(rest, kind, more),
        F.suppose(Nat.is_eq(k, kind), Nat.is_le(n, more),
          e => F.le_trans(n, top, more, F.use(Nat.is_eq(k, kind), Nat.is_le(n, top), F.first(here, up_to(rest, kind, top), h), e), le)),
        up_to_more(rest, kind, top, more, le, F.second(here, up_to(rest, kind, top), h)))

def highest_is(used: List<&2, M.Number>, +kind: Nat) -> F.True_(up_to(used, kind, M.highest(used, kind))):
  match used:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      +here = Bool.pick(Nat, Nat.is_eq(k, kind), n, 0n)
      +top = Nat.max(here, M.highest(rest, kind))
      F.both(Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, top)), up_to(rest, kind, top),
        F.suppose(Nat.is_eq(k, kind), Nat.is_le(n, top),
          e => %Equal.sym(Nat, n, here, F.picked(Nat.is_eq(k, kind), n, e)) : F.True_(Nat.is_le(_, top));
            F.max_left(here, M.highest(rest, kind))),
        up_to_more(rest, kind, M.highest(rest, kind), top, F.max_right(here, M.highest(rest, kind)), highest_is(rest, kind)))

# A number that was reached isn't above the top.
def reached_low(used: List<&2, M.Number>, +kind: Nat, +number: Nat, +top: Nat, +h: F.True_(up_to(used, kind, top)), r: F.True_(M.reached(used, kind, number))) ->
    F.True_(Nat.is_le(number, top)):
  match used:
    case Nil{}:
      Empty.absurd(F.True_(Nat.is_le(number, top)), F.never(r))
    case Con{M.Number{+k, +n}, +rest}:
      +here = Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, top))
      F.or_one(Bool.and(Nat.is_eq(k, kind), Nat.is_le(number, n)), M.reached(rest, kind, number), Nat.is_le(number, top), r,
        +e => F.le_trans(number, n, top, F.second(Nat.is_eq(k, kind), Nat.is_le(number, n), e),
          F.use(Nat.is_eq(k, kind), Nat.is_le(n, top), F.first(here, up_to(rest, kind, top), h), F.first(Nat.is_eq(k, kind), Nat.is_le(number, n), e))),
        e => reached_low(rest, kind, number, top, F.second(here, up_to(rest, kind, top), h), e))

def above(+used: List<&2, M.Number>, +kind: Nat, +top: Nat, +h: F.True_(up_to(used, kind, top))) -> F.True_(Bool.not(M.reached(used, kind, 1n+top))):
  F.deny(M.reached(used, kind, 1n+top), e => F.clash(Nat.is_le(1n+top, top), F.next_is_new(top), reached_low(used, kind, 1n+top, top, h, e)))

# What this change gave out is reached too, so it can't have given out the number above the top.
def claimed_reached(claims: List<&2, M.Number>, +kind: Nat, +number: Nat, h: F.True_(M.claimed(claims, kind, number))) -> F.True_(M.reached(claims, kind, number)):
  match claims:
    case Nil{}:
      h
    case Con{M.Number{+k, +n}, +rest}:
      +here = Bool.and(Nat.is_eq(k, kind), Nat.is_le(number, n))
      F.or_one(M.is_it(k, n, kind, number), M.claimed(rest, kind, number), Bool.or(here, M.reached(rest, kind, number)), h,
        +it => F.left(here, M.reached(rest, kind, number), F.both(Nat.is_eq(k, kind), Nat.is_le(number, n), F.first(Nat.is_eq(k, kind), Nat.is_eq(n, number), it),
          %F.eq_true(n, number, F.second(Nat.is_eq(k, kind), Nat.is_eq(n, number), it)) : F.True_(Nat.is_le(_, n));
          F.le_refl(n))),
        e => F.right(here, M.reached(rest, kind, number), claimed_reached(rest, kind, number, e)))

def unclaimed(+claims: List<&2, M.Number>, +kind: Nat, +top: Nat, +h: F.True_(up_to(claims, kind, top))) -> F.True_(Bool.not(M.claimed(claims, kind, 1n+top))):
  F.fewer_not(M.claimed(claims, kind, 1n+top), M.reached(claims, kind, 1n+top), above(claims, kind, top, h), e => claimed_reached(claims, kind, 1n+top, e))

def one_more(+numbers: List<&2, M.Number>, +kind: Nat, +top: Nat, +h: F.True_(up_to(numbers, kind, top))) ->
    F.True_(up_to(M.Number{kind, 1n+top} <> numbers, kind, 1n+top)):
  F.both(Bool.or(Bool.not(Nat.is_eq(kind, kind)), Nat.is_le(1n+top, 1n+top)), up_to(numbers, kind, 1n+top),
    F.right(Bool.not(Nat.is_eq(kind, kind)), Nat.is_le(1n+top, 1n+top), F.le_refl(top)), up_to_more(numbers, kind, top, 1n+top, F.le_up(top), h))

def things_of(map: Maybe<&2, M.Version>) -> Maybe<&2, List<&2, M.Thing>>:
  match map:
    case None{}:
      None{}
    case Some{M.Version{things, _}}:
      Some{things}

# New things with the numbers after `top` all go in, one after the other.
def all_go(new: List<&2, L.New>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>, +claims: List<&2, M.Number>, +before: List<&2, M.Number>, +kind: Nat, +top: Nat,
    +all: F.True_(T.covered(things, used)), +a: F.True_(up_to(used, kind, top)), +b: F.True_(up_to(claims, kind, top)), +c: F.True_(up_to(before, kind, top))) ->
    {things_of(M.all_of(L.add(L.numbered(new, kind, 1n+top)), Some{M.Version{things, used}}, claims, before)) ==
      Some{List.append(&2, M.Thing, things, L.numbered(new, kind, 1n+top))} : Maybe<&2, List<&2, M.Thing>>}:
  match new:
    case Nil{}:
      %Equal.sym(List<&2, M.Thing>, List.append(&2, M.Thing, things, Nil{}), things, T.append_nil(things)) : {Some{things} == Some{_} : Maybe<&2, List<&2, M.Thing>>}
      {==}
    case Con{L.New{+w, +s}, +rest}:
      +thing = {M.Thing{kind, 1n+top, w, s} : M.Thing}
      +more = {M.Number{kind, 1n+top} <> used : List<&2, M.Number>}
      +free = Bool.not(M.has(things, kind, 1n+top))
      +high = Bool.not(M.reached(before, kind, 1n+top))
      +alone = Bool.not(M.claimed(claims, kind, 1n+top))
      %T.append_with(things, thing, L.numbered(rest, kind, 2n+top)) :
        {things_of(M.all_of(L.add(L.numbered(rest, kind, 2n+top)), M.only_if(Bool.and(free, Bool.and(high, alone)), M.Version{T.with(things, thing), more}),
          M.Number{kind, 1n+top} <> claims, before)) == Some{_} : Maybe<&2, List<&2, M.Thing>>}
      %Equal.sym(Bool, Bool.and(free, Bool.and(high, alone)), True{},
          F.both(free, Bool.and(high, alone),
            F.fewer_not(M.has(things, kind, 1n+top), M.reached(used, kind, 1n+top), above(used, kind, top, a), e => T.has_reached(things, used, kind, 1n+top, all, e)),
            F.both(high, alone, above(before, kind, top, c), unclaimed(claims, kind, top, b)))) :
        {things_of(M.all_of(L.add(L.numbered(rest, kind, 2n+top)), M.only_if(_, M.Version{T.with(things, thing), more}),
          M.Number{kind, 1n+top} <> claims, before)) == Some{List.append(&2, M.Thing, T.with(things, thing), L.numbered(rest, kind, 2n+top))} : Maybe<&2, List<&2, M.Thing>>}
      all_go(rest, T.with(things, thing), more, M.Number{kind, 1n+top} <> claims, before, kind, 1n+top,
        T.new_covered(things, kind, 1n+top, w, s, more, T.covered_more(things, [M.Number{kind, 1n+top}], used, all), T.reached_itself(used, kind, 1n+top)),
        one_more(used, kind, top, a), one_more(claims, kind, top, b), up_to_more(before, kind, top, 1n+top, F.le_up(top), c))

# WHAT IS THEN ON THE MAP

def is_no_list(things: Maybe<&2, List<&2, M.Thing>>) -> Type:
  match things:
    case None{}:
      Unit
    case Some{_}:
      Empty

def no_things(-things: List<&2, M.Thing>, h: {None{} == Some{things} : Maybe<&2, List<&2, M.Thing>>}) -> Empty:
  %h : is_no_list(_)
  Unit{}

def or_nothing(things: Maybe<&2, List<&2, M.Thing>>) -> List<&2, M.Thing>:
  match things:
    case None{}:
      Nil{}
    case Some{things}:
      things

def commit_on.if(it: Bool, +new: List<&2, M.Thing>, +numbers: List<&2, M.Number>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>,
    +past: List<&2, M.Version>, +future: List<&2, M.Version>, then: F.True_(it) -> {new == things : List<&2, M.Thing>}) ->
    {M.on(M.commit.if(it, M.Version{new, numbers}, M.Version{things, used}, past, future)) == new : List<&2, M.Thing>}:
  match it:
    case True{}:
      Equal.sym(List<&2, M.Thing>, new, things, then({==}))
    case False{}:
      {==}

def commit_on(new: Maybe<&2, M.Version>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>, +past: List<&2, M.Version>, +future: List<&2, M.Version>,
    +wanted: List<&2, M.Thing>, h: {things_of(new) == Some{wanted} : Maybe<&2, List<&2, M.Thing>>}) ->
    {M.on(M.commit(new, M.Version{things, used}, past, future)) == wanted : List<&2, M.Thing>}:
  match new:
    case None{}:
      Empty.absurd({things == wanted : List<&2, M.Thing>}, no_things(wanted, h))
    case Some{M.Version{+new, +numbers}}:
      Equal.trans(List<&2, M.Thing>, M.on(M.commit(Some{M.Version{new, numbers}}, M.Version{things, used}, past, future)), new, wanted,
        commit_on.if(M.same(M.Version{new, numbers}, M.Version{things, used}), new, numbers, things, used, past, future,
          e => T.same_true(new, things, F.first(M.same_things(new, things), M.same_numbers(numbers, used), e))),
        Equal.cong(Maybe<&2, List<&2, M.Thing>>, List<&2, M.Thing>, t => or_nothing(t), Some{new}, Some{wanted}, h))

# So law 2 holds for every map whose numbers were all given out.
def next_go(+things: List<&2, M.Thing>, +used: List<&2, M.Number>, +past: List<&2, M.Version>, +future: List<&2, M.Version>,
    +new: List<&2, L.New>, +kind: Nat, +all: F.True_(T.covered(things, used))) ->
    {M.on(M.step(M.Sheet{M.Version{things, used}, past, future},
      M.Change{L.add(L.numbered(new, kind, M.next(M.Sheet{M.Version{things, used}, past, future}, kind)))})) ==
      List.append(&2, M.Thing, things, L.numbered(new, kind, M.next(M.Sheet{M.Version{things, used}, past, future}, kind))) : List<&2, M.Thing>}:
  +top = M.highest(used, kind)
  commit_on(M.change(L.add(L.numbered(new, kind, 1n+top)), M.Version{things, used}), things, used, past, future,
    List.append(&2, M.Thing, things, L.numbered(new, kind, 1n+top)),
    all_go(new, things, used, Nil{}, used, kind, top, all, highest_is(used, kind), {==}, highest_is(used, kind)))
