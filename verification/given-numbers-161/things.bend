import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F

# What is on a map and the list of used numbers, and what a new, a changed and a removed thing do to them.

# Every number on the map was given out.
def covered(things: List<&2, M.Thing>, +used: List<&2, M.Number>) -> Bool:
  match things:
    case Nil{}:
      True{}
    case Con{M.Thing{k, n, _, _}, rest}:
      Bool.and(M.reached(used, k, n), covered(rest, used))

# At most one thing has this number.
def once.if(it: Bool, no_other: Bool, rest: Bool) -> Bool:
  match it:
    case True{}:
      no_other
    case False{}:
      rest

def once(things: List<&2, M.Thing>, +kind: Nat, +number: Nat) -> Bool:
  match things:
    case Nil{}:
      True{}
    case Con{M.Thing{k, n, _, _}, +rest}:
      once.if(M.is_it(k, n, kind, number), Bool.not(M.has(rest, kind, number)), once(rest, kind, number))

# A number that was given out stays so when more are.
def reached_more(since: List<&2, M.Number>, +used: List<&2, M.Number>, +kind: Nat, +number: Nat, h: F.True_(M.reached(used, kind, number))) ->
    F.True_(M.reached(List.append(&2, M.Number, since, used), kind, number)):
  match since:
    case Nil{}:
      h
    case Con{M.Number{+k, +n}, +rest}:
      F.right(Bool.and(Nat.is_eq(k, kind), Nat.is_le(number, n)), M.reached(List.append(&2, M.Number, rest, used), kind, number),
        reached_more(rest, used, kind, number, h))

# When an older state comes back, nothing that was given out is forgotten: not what was given out
# since then, and by reached_more not what was given out before.
def reached_since(since: List<&2, M.Number>, +used: List<&2, M.Number>, +kind: Nat, +number: Nat, h: F.True_(M.reached(since, kind, number))) ->
    F.True_(M.reached(List.append(&2, M.Number, since, used), kind, number)):
  match since:
    case Nil{}:
      Empty.absurd(F.True_(M.reached(used, kind, number)), F.never(h))
    case Con{M.Number{+k, +n}, +rest}:
      +more = M.reached(List.append(&2, M.Number, rest, used), kind, number)
      +here = Bool.and(Nat.is_eq(k, kind), Nat.is_le(number, n))
      F.or_one(here, M.reached(rest, kind, number), Bool.or(here, more), h, e => F.left(here, more, e),
        e => F.right(here, more, reached_since(rest, used, kind, number, e)))

def covered_more(things: List<&2, M.Thing>, +since: List<&2, M.Number>, +used: List<&2, M.Number>, +h: F.True_(covered(things, used))) ->
    F.True_(covered(things, List.append(&2, M.Number, since, used))):
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+k, +n, _, _}, +rest}:
      F.both(M.reached(List.append(&2, M.Number, since, used), k, n), covered(rest, List.append(&2, M.Number, since, used)),
        reached_more(since, used, k, n, F.first(M.reached(used, k, n), covered(rest, used), h)),
        covered_more(rest, since, used, F.second(M.reached(used, k, n), covered(rest, used), h)))

def reached_itself(+used: List<&2, M.Number>, +kind: Nat, +number: Nat) -> F.True_(M.reached(M.Number{kind, number} <> used, kind, number)):
  F.left(Bool.and(Nat.is_eq(kind, kind), Nat.is_le(number, number)), M.reached(used, kind, number),
    F.both(Nat.is_eq(kind, kind), Nat.is_le(number, number), F.eq_refl(kind), F.le_refl(number)))

# What is said of one number is said of the same number.
def carry(+k: Nat, +n: Nat, +kind: Nat, +number: Nat, +it: F.True_(M.is_it(k, n, kind, number)), -used: List<&2, M.Number>,
    h: F.True_(M.reached(used, k, n))) -> F.True_(M.reached(used, kind, number)):
  %F.eq_true(k, kind, F.first(Nat.is_eq(k, kind), Nat.is_eq(n, number), it)) : F.True_(M.reached(used, _, number))
  %F.eq_true(n, number, F.second(Nat.is_eq(k, kind), Nat.is_eq(n, number), it)) : F.True_(M.reached(used, k, _))
  h

def carry_back(+k: Nat, +n: Nat, +kind: Nat, +number: Nat, +it: F.True_(M.is_it(k, n, kind, number)), -used: List<&2, M.Number>,
    h: F.True_(M.reached(used, kind, number))) -> F.True_(M.reached(used, k, n)):
  %Equal.sym(Nat, k, kind, F.eq_true(k, kind, F.first(Nat.is_eq(k, kind), Nat.is_eq(n, number), it))) : F.True_(M.reached(used, _, n))
  %Equal.sym(Nat, n, number, F.eq_true(n, number, F.second(Nat.is_eq(k, kind), Nat.is_eq(n, number), it))) : F.True_(M.reached(used, kind, _))
  h

def carry_has(+k: Nat, +n: Nat, +kind: Nat, +number: Nat, +it: F.True_(M.is_it(k, n, kind, number)), -things: List<&2, M.Thing>,
    h: F.True_(M.has(things, kind, number))) -> F.True_(M.has(things, k, n)):
  %Equal.sym(Nat, k, kind, F.eq_true(k, kind, F.first(Nat.is_eq(k, kind), Nat.is_eq(n, number), it))) : F.True_(M.has(things, _, n))
  %Equal.sym(Nat, n, number, F.eq_true(n, number, F.second(Nat.is_eq(k, kind), Nat.is_eq(n, number), it))) : F.True_(M.has(things, kind, _))
  h

# What is on the map has a number that was given out.
def has_reached(things: List<&2, M.Thing>, +used: List<&2, M.Number>, +kind: Nat, +number: Nat, +all: F.True_(covered(things, used)),
    has: F.True_(M.has(things, kind, number))) -> F.True_(M.reached(used, kind, number)):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(M.reached(used, kind, number)), F.never(has))
    case Con{M.Thing{+k, +n, _, _}, +rest}:
      F.or_one(M.is_it(k, n, kind, number), M.has(rest, kind, number), M.reached(used, kind, number), has,
        it => carry(k, n, kind, number, it, used, F.first(M.reached(used, k, n), covered(rest, used), all)),
        later => has_reached(rest, used, kind, number, F.second(M.reached(used, k, n), covered(rest, used), all), later))

def there_has(things: List<&2, M.Thing>, +kind: Nat, +number: Nat, +which: Nat, there: F.True_(L.there(things, kind, number, which))) ->
    F.True_(M.has(things, kind, number)):
  match things:
    case Nil{}:
      there
    case Con{M.Thing{+k, +n, +w, _}, +rest}:
      F.or_one(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which)), L.there(rest, kind, number, which), M.has(M.Thing{k, n, w, 0n} <> rest, kind, number), there,
        h => F.left(M.is_it(k, n, kind, number), M.has(rest, kind, number), F.first(M.is_it(k, n, kind, number), Nat.is_eq(w, which), h)),
        h => F.right(M.is_it(k, n, kind, number), M.has(rest, kind, number), there_has(rest, kind, number, which, h)))

# If at most one thing has this number, two things that have it are the same.
def is_head(w: Nat, which: Nat, +rest: List<&2, M.Thing>, +kind: Nat, +number: Nat, alone: F.True_(Bool.not(M.has(rest, kind, number))),
    h: F.True_(Bool.or(Nat.is_eq(w, which), L.there(rest, kind, number, which)))) -> {w == which : Nat}:
  +which = which
  +w = w
  F.eq_true(w, which, F.or_one(Nat.is_eq(w, which), L.there(rest, kind, number, which), Nat.is_eq(w, which), h, e => e,
    e => Empty.absurd(F.True_(Nat.is_eq(w, which)),
      F.clash(M.has(rest, kind, number), F.isnt(M.has(rest, kind, number), alone), there_has(rest, kind, number, which, e)))))

def only_one.if(it: Bool, +w: Nat, +rest: List<&2, M.Thing>, +kind: Nat, +number: Nat, +one: Nat, +other: Nat,
    +single: F.True_(once.if(it, Bool.not(M.has(rest, kind, number)), once(rest, kind, number))),
    a: F.True_(Bool.or(Bool.and(it, Nat.is_eq(w, one)), L.there(rest, kind, number, one))),
    b: F.True_(Bool.or(Bool.and(it, Nat.is_eq(w, other)), L.there(rest, kind, number, other))),
    later: F.True_(once(rest, kind, number)) -> F.True_(L.there(rest, kind, number, one)) -> F.True_(L.there(rest, kind, number, other)) -> {one == other : Nat}) ->
    {one == other : Nat}:
  match it:
    case True{}:
      Equal.trans(Nat, one, w, other, Equal.sym(Nat, w, one, is_head(w, one, rest, kind, number, single, a)),
        is_head(w, other, rest, kind, number, single, b))
    case False{}:
      later(single)(a)(b)

def only_one(things: List<&2, M.Thing>, +kind: Nat, +number: Nat, +one: Nat, +other: Nat, single: F.True_(once(things, kind, number)),
    a: F.True_(L.there(things, kind, number, one)), b: F.True_(L.there(things, kind, number, other))) -> {one == other : Nat}:
  match things:
    case Nil{}:
      Empty.absurd({one == other : Nat}, F.never(a))
    case Con{M.Thing{+k, +n, +w, _}, +rest}:
      only_one.if(M.is_it(k, n, kind, number), w, rest, kind, number, one, other, single, a, b,
        s => x => y => only_one(rest, kind, number, one, other, s, x, y))

# Setting a thing changes no number, and no thing becomes another one.

def set_there(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +state: Nat, +kind: Nat, +number: Nat, +which: Nat) ->
    {L.there(things, kind, number, which) == L.there(M.set(things, k, n, state), kind, number, which) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+l, +m, +w, _}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(Bool.and(M.is_it(l, m, kind, number), Nat.is_eq(w, which)), b),
        L.there(rest, kind, number, which), L.there(M.set(rest, k, n, state), kind, number, which), set_there(rest, k, n, state, kind, number, which))

def set_has(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +state: Nat, +kind: Nat, +number: Nat) ->
    {M.has(things, kind, number) == M.has(M.set(things, k, n, state), kind, number) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+l, +m, _, _}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.or(M.is_it(l, m, kind, number), b),
        M.has(rest, kind, number), M.has(M.set(rest, k, n, state), kind, number), set_has(rest, k, n, state, kind, number))

def set_once(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +state: Nat, +kind: Nat, +number: Nat) ->
    {once(things, kind, number) == once(M.set(things, k, n, state), kind, number) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+l, +m, _, _}, +rest}:
      %set_once(rest, k, n, state, kind, number) : {once.if(M.is_it(l, m, kind, number), Bool.not(M.has(rest, kind, number)), once(rest, kind, number)) ==
        once.if(M.is_it(l, m, kind, number), Bool.not(M.has(M.set(rest, k, n, state), kind, number)), _) : Bool}
      %set_has(rest, k, n, state, kind, number) : {once.if(M.is_it(l, m, kind, number), Bool.not(M.has(rest, kind, number)), once(rest, kind, number)) ==
        once.if(M.is_it(l, m, kind, number), Bool.not(_), once(rest, kind, number)) : Bool}
      {==}

def set_covered(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +state: Nat, +used: List<&2, M.Number>) ->
    {covered(things, used) == covered(M.set(things, k, n, state), used) : Bool}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+l, +m, _, _}, +rest}:
      Equal.cong(Bool, Bool, b => Bool.and(M.reached(used, l, m), b), covered(rest, used), covered(M.set(rest, k, n, state), used),
        set_covered(rest, k, n, state, used))

# Removing one leaves the others as they are.

def left_there.if(it: Bool, +thing: M.Thing, -rest: List<&2, M.Thing>, +fewer: List<&2, M.Thing>, +kind: Nat, +number: Nat, +which: Nat,
    h: F.True_(L.there(M.without.if(it, thing, fewer), kind, number, which)),
    then: F.True_(L.there(fewer, kind, number, which)) -> F.True_(L.there(rest, kind, number, which))) -> F.True_(L.there(thing <> rest, kind, number, which)):
  match it thing:
    case True{} M.Thing{+k, +n, +w, _}:
      F.right(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which)), L.there(rest, kind, number, which), then(h))
    case False{} M.Thing{+k, +n, +w, +s}:
      +here = Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which))
      F.or_one(here, L.there(fewer, kind, number, which), Bool.or(here, L.there(rest, kind, number, which)), h,
        e => F.left(here, L.there(rest, kind, number, which), e), e => F.right(here, L.there(rest, kind, number, which), then(e)))

def left_there(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +kind: Nat, +number: Nat, +which: Nat,
    h: F.True_(L.there(M.without(things, k, n), kind, number, which))) -> F.True_(L.there(things, kind, number, which)):
  match things:
    case Nil{}:
      h
    case Con{M.Thing{+l, +m, +w, +s}, +rest}:
      left_there.if(M.is_it(l, m, k, n), M.Thing{l, m, w, s}, rest, M.without(rest, k, n), kind, number, which, h,
        e => left_there(rest, k, n, kind, number, which, e))

def left_has.if(it: Bool, +thing: M.Thing, -rest: List<&2, M.Thing>, +fewer: List<&2, M.Thing>, +kind: Nat, +number: Nat,
    h: F.True_(M.has(M.without.if(it, thing, fewer), kind, number)),
    then: F.True_(M.has(fewer, kind, number)) -> F.True_(M.has(rest, kind, number))) -> F.True_(M.has(thing <> rest, kind, number)):
  match it thing:
    case True{} M.Thing{+k, +n, _, _}:
      F.right(M.is_it(k, n, kind, number), M.has(rest, kind, number), then(h))
    case False{} M.Thing{+k, +n, _, _}:
      F.or_one(M.is_it(k, n, kind, number), M.has(fewer, kind, number), Bool.or(M.is_it(k, n, kind, number), M.has(rest, kind, number)), h,
        e => F.left(M.is_it(k, n, kind, number), M.has(rest, kind, number), e), e => F.right(M.is_it(k, n, kind, number), M.has(rest, kind, number), then(e)))

def left_has(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +kind: Nat, +number: Nat, h: F.True_(M.has(M.without(things, k, n), kind, number))) ->
    F.True_(M.has(things, kind, number)):
  match things:
    case Nil{}:
      h
    case Con{M.Thing{+l, +m, +w, +s}, +rest}:
      left_has.if(M.is_it(l, m, k, n), M.Thing{l, m, w, s}, rest, M.without(rest, k, n), kind, number, h, e => left_has(rest, k, n, kind, number, e))

def none_once.if(it: Bool, -has: Bool, -rest: Bool, none: F.True_(Bool.not(Bool.or(it, has))), then: F.True_(Bool.not(has)) -> F.True_(rest)) ->
    F.True_(once.if(it, Bool.not(has), rest)):
  match it:
    case True{}:
      Empty.absurd(F.True_(Bool.not(has)), F.never(none))
    case False{}:
      then(none)

def none_once(things: List<&2, M.Thing>, +kind: Nat, +number: Nat, none: F.True_(Bool.not(M.has(things, kind, number)))) -> F.True_(once(things, kind, number)):
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+k, +n, _, _}, +rest}:
      none_once.if(M.is_it(k, n, kind, number), M.has(rest, kind, number), once(rest, kind, number), none, e => none_once(rest, kind, number, e))

def once_tail(it: Bool, +rest: List<&2, M.Thing>, +kind: Nat, +number: Nat,
    single: F.True_(once.if(it, Bool.not(M.has(rest, kind, number)), once(rest, kind, number)))) -> F.True_(once(rest, kind, number)):
  match it:
    case True{}:
      none_once(rest, kind, number, single)
    case False{}:
      single

def left_once.here(here: Bool, +rest: List<&2, M.Thing>, +fewer: List<&2, M.Thing>, +kind: Nat, +number: Nat,
    single: F.True_(once.if(here, Bool.not(M.has(rest, kind, number)), once(rest, kind, number))), then: F.True_(once(fewer, kind, number)),
    has: F.True_(M.has(fewer, kind, number)) -> F.True_(M.has(rest, kind, number))) ->
    F.True_(once.if(here, Bool.not(M.has(fewer, kind, number)), once(fewer, kind, number))):
  match here:
    case True{}:
      F.fewer_not(M.has(fewer, kind, number), M.has(rest, kind, number), single, has)
    case False{}:
      then

def left_once.if(it: Bool, +thing: M.Thing, +rest: List<&2, M.Thing>, +fewer: List<&2, M.Thing>, +kind: Nat, +number: Nat,
    single: F.True_(once(thing <> rest, kind, number)), then: F.True_(once(fewer, kind, number)),
    has: F.True_(M.has(fewer, kind, number)) -> F.True_(M.has(rest, kind, number))) -> F.True_(once(M.without.if(it, thing, fewer), kind, number)):
  match it thing:
    case True{} _:
      then
    case False{} M.Thing{+k, +n, _, _}:
      left_once.here(M.is_it(k, n, kind, number), rest, fewer, kind, number, single, then, has)

def left_once(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +kind: Nat, +number: Nat, +single: F.True_(once(things, kind, number))) ->
    F.True_(once(M.without(things, k, n), kind, number)):
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+l, +m, +w, +s}, +rest}:
      left_once.if(M.is_it(l, m, k, n), M.Thing{l, m, w, s}, rest, M.without(rest, k, n), kind, number, single,
        left_once(rest, k, n, kind, number, once_tail(M.is_it(l, m, kind, number), rest, kind, number, single)),
        e => left_has(rest, k, n, kind, number, e))

def left_covered.if(it: Bool, thing: M.Thing, -rest: List<&2, M.Thing>, +fewer: List<&2, M.Thing>, +used: List<&2, M.Number>,
    +all: F.True_(covered(thing <> rest, used)), then: F.True_(covered(fewer, used))) -> F.True_(covered(M.without.if(it, thing, fewer), used)):
  match it thing:
    case True{} _:
      then
    case False{} M.Thing{+k, +n, _, _}:
      F.both(M.reached(used, k, n), covered(fewer, used), F.first(M.reached(used, k, n), covered(rest, used), all), then)

def left_covered(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +used: List<&2, M.Number>, +all: F.True_(covered(things, used))) ->
    F.True_(covered(M.without(things, k, n), used)):
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+l, +m, +w, +s}, +rest}:
      left_covered.if(M.is_it(l, m, k, n), M.Thing{l, m, w, s}, rest, M.without(rest, k, n), used, all,
        left_covered(rest, k, n, used, F.second(M.reached(used, l, m), covered(rest, used), all)))

# Something new comes after everything else.

def with(things: List<&2, M.Thing>, thing: M.Thing) -> List<&2, M.Thing>:
  List.append(&2, M.Thing, things, [thing])

def new_there(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +w: Nat, +s: Nat, +kind: Nat, +number: Nat, +which: Nat, -claim: Bool,
    h: F.True_(L.there(with(things, M.Thing{k, n, w, s}), kind, number, which)),
    old: F.True_(L.there(things, kind, number, which)) -> F.True_(claim), new: F.True_(M.is_it(k, n, kind, number)) -> F.True_(claim)) -> F.True_(claim):
  match things:
    case Nil{}:
      new(F.first(M.is_it(k, n, kind, number), Nat.is_eq(w, which),
        F.or_one(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which)), False{}, Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which)), h,
          e => e, e => Empty.absurd(F.True_(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which))), F.never(e)))))
    case Con{M.Thing{+l, +m, +v, _}, +rest}:
      +here = Bool.and(M.is_it(l, m, kind, number), Nat.is_eq(v, which))
      F.use(Bool.or(L.there(M.Thing{l, m, v, 0n} <> rest, kind, number, which), M.is_it(k, n, kind, number)), claim,
        F.suppose(Bool.or(L.there(M.Thing{l, m, v, 0n} <> rest, kind, number, which), M.is_it(k, n, kind, number)), claim,
          e => F.or_one(L.there(M.Thing{l, m, v, 0n} <> rest, kind, number, which), M.is_it(k, n, kind, number), claim, e, old, new)),
        F.or_one(here, L.there(with(rest, M.Thing{k, n, w, s}), kind, number, which), Bool.or(Bool.or(here, L.there(rest, kind, number, which)), M.is_it(k, n, kind, number)), h,
          e => F.left(Bool.or(here, L.there(rest, kind, number, which)), M.is_it(k, n, kind, number), F.left(here, L.there(rest, kind, number, which), e)),
          e => new_there(rest, k, n, w, s, kind, number, which, Bool.or(Bool.or(here, L.there(rest, kind, number, which)), M.is_it(k, n, kind, number)), e,
            x => F.left(Bool.or(here, L.there(rest, kind, number, which)), M.is_it(k, n, kind, number), F.right(here, L.there(rest, kind, number, which), x)),
            x => F.right(Bool.or(here, L.there(rest, kind, number, which)), M.is_it(k, n, kind, number), x))))

def new_has(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +w: Nat, +s: Nat, +kind: Nat, +number: Nat,
    h: F.True_(M.has(with(things, M.Thing{k, n, w, s}), kind, number))) -> F.True_(Bool.or(M.has(things, kind, number), M.is_it(k, n, kind, number))):
  match things:
    case Nil{}:
      F.or_one(M.is_it(k, n, kind, number), False{}, M.is_it(k, n, kind, number), h, e => e, e => Empty.absurd(F.True_(M.is_it(k, n, kind, number)), F.never(e)))
    case Con{M.Thing{+l, +m, _, _}, +rest}:
      +here = M.is_it(l, m, kind, number)
      +it = M.is_it(k, n, kind, number)
      F.or_one(here, M.has(with(rest, M.Thing{k, n, w, s}), kind, number), Bool.or(Bool.or(here, M.has(rest, kind, number)), it), h,
        e => F.left(Bool.or(here, M.has(rest, kind, number)), it, F.left(here, M.has(rest, kind, number), e)),
        e => F.or_one(M.has(rest, kind, number), it, Bool.or(Bool.or(here, M.has(rest, kind, number)), it), new_has(rest, k, n, w, s, kind, number, e),
          x => F.left(Bool.or(here, M.has(rest, kind, number)), it, F.right(here, M.has(rest, kind, number), x)),
          x => F.right(Bool.or(here, M.has(rest, kind, number)), it, x)))

def new_once.if(here: Bool, +rest: List<&2, M.Thing>, +more: List<&2, M.Thing>, +kind: Nat, +number: Nat, +it: Bool,
    single: F.True_(once.if(here, Bool.not(M.has(rest, kind, number)), once(rest, kind, number))),
    free: F.If(it, Bool.not(Bool.or(here, M.has(rest, kind, number)))),
    has: F.True_(M.has(more, kind, number)) -> F.True_(Bool.or(M.has(rest, kind, number), it)),
    then: F.True_(once(rest, kind, number)) -> F.If(it, Bool.not(M.has(rest, kind, number))) -> F.True_(once(more, kind, number))) ->
    F.True_(once.if(here, Bool.not(M.has(more, kind, number)), once(more, kind, number))):
  match here:
    case True{}:
      +alone = single
      +taken = free
      F.fewer_not(M.has(more, kind, number), Bool.or(M.has(rest, kind, number), it),
        F.no_or(M.has(rest, kind, number), it, alone, F.fewer_not(it, False{}, {==}, e => F.use(it, False{}, taken, e))), has)
    case False{}:
      then(single)(free)

def new_alone(it: Bool) -> F.True_(once.if(it, True{}, True{})):
  match it:
    case True{}:
      {==}
    case False{}:
      {==}

def new_once(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +w: Nat, +s: Nat, +kind: Nat, +number: Nat, single: F.True_(once(things, kind, number)),
    free: F.If(M.is_it(k, n, kind, number), Bool.not(M.has(things, kind, number)))) -> F.True_(once(with(things, M.Thing{k, n, w, s}), kind, number)):
  match things:
    case Nil{}:
      new_alone(M.is_it(k, n, kind, number))
    case Con{M.Thing{+l, +m, _, _}, +rest}:
      new_once.if(M.is_it(l, m, kind, number), rest, with(rest, M.Thing{k, n, w, s}), kind, number, M.is_it(k, n, kind, number), single, free,
        e => new_has(rest, k, n, w, s, kind, number, e), x => y => new_once(rest, k, n, w, s, kind, number, x, y))

def new_covered(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +w: Nat, +s: Nat, +used: List<&2, M.Number>, +all: F.True_(covered(things, used)),
    +new: F.True_(M.reached(used, k, n))) -> F.True_(covered(with(things, M.Thing{k, n, w, s}), used)):
  match things:
    case Nil{}:
      F.both(M.reached(used, k, n), True{}, new, {==})
    case Con{M.Thing{+l, +m, _, _}, +rest}:
      F.both(M.reached(used, l, m), covered(with(rest, M.Thing{k, n, w, s}), used), F.first(M.reached(used, l, m), covered(rest, used), all),
        new_covered(rest, k, n, w, s, used, F.second(M.reached(used, l, m), covered(rest, used), all), new))

def append_nil(xs: List<&2, M.Thing>) -> {List.append(&2, M.Thing, xs, Nil{}) == xs : List<&2, M.Thing>}:
  match xs:
    case Nil{}:
      {==}
    case Con{+x, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, r => x <> r, List.append(&2, M.Thing, rest, Nil{}), rest, append_nil(rest))

def append_with(xs: List<&2, M.Thing>, +y: M.Thing, +ys: List<&2, M.Thing>) ->
    {List.append(&2, M.Thing, with(xs, y), ys) == List.append(&2, M.Thing, xs, y <> ys) : List<&2, M.Thing>}:
  match xs:
    case Nil{}:
      {==}
    case Con{+x, +rest}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, r => x <> r, List.append(&2, M.Thing, with(rest, y), ys),
        List.append(&2, M.Thing, rest, y <> ys), append_with(rest, y, ys))

# If the game finds that a change changed nothing, what is on the map is the same.
def same_true(a: List<&2, M.Thing>, b: List<&2, M.Thing>, +h: F.True_(M.same_things(a, b))) -> {a == b : List<&2, M.Thing>}:
  match a b:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{y, ys}:
      Empty.absurd({Nil{} == y <> ys : List<&2, M.Thing>}, F.never(h))
    case Con{x, xs} Nil{}:
      Empty.absurd({x <> xs == Nil{} : List<&2, M.Thing>}, F.never(h))
    case Con{M.Thing{+k, +n, +w, +s}, +xs} Con{M.Thing{+l, +m, +x, +t}, +ys}:
      +it = M.is_it(k, n, l, m)
      +rest = Bool.and(Bool.and(Nat.is_eq(w, x), Nat.is_eq(s, t)), M.same_things(xs, ys))
      +both_ = Bool.and(Nat.is_eq(w, x), Nat.is_eq(s, t))
      %F.eq_true(k, l, F.first(Nat.is_eq(k, l), Nat.is_eq(n, m), F.first(it, rest, h))) :
        {M.Thing{k, n, w, s} <> xs == M.Thing{_, m, x, t} <> ys : List<&2, M.Thing>}
      %F.eq_true(n, m, F.second(Nat.is_eq(k, l), Nat.is_eq(n, m), F.first(it, rest, h))) :
        {M.Thing{k, n, w, s} <> xs == M.Thing{k, _, x, t} <> ys : List<&2, M.Thing>}
      %F.eq_true(w, x, F.first(Nat.is_eq(w, x), Nat.is_eq(s, t), F.first(both_, M.same_things(xs, ys), F.second(it, rest, h)))) :
        {M.Thing{k, n, w, s} <> xs == M.Thing{k, n, _, t} <> ys : List<&2, M.Thing>}
      %F.eq_true(s, t, F.second(Nat.is_eq(w, x), Nat.is_eq(s, t), F.first(both_, M.same_things(xs, ys), F.second(it, rest, h)))) :
        {M.Thing{k, n, w, s} <> xs == M.Thing{k, n, w, _} <> ys : List<&2, M.Thing>}
      %same_true(xs, ys, F.second(both_, M.same_things(xs, ys), F.second(it, rest, h))) :
        {M.Thing{k, n, w, s} <> xs == M.Thing{k, n, w, s} <> _ : List<&2, M.Thing>}
      {==}
