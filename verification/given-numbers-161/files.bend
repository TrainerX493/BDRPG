import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T
import ./next.bend as N

# Files that something else made. A project file says what is on a map, and the highest number that
# was ever used for each kind. The game opens it only when no two things of a kind have the same
# number, and none has a higher one than the file says. `opened` below shows that some history of a
# new map gives such a map exactly, with the next free numbers that the file asks for. So the laws,
# which begin with a new map, are about such a file too.

# No two of these things have the same number, and none has one of `seen`.
def distinct(things: List<&2, M.Thing>, +seen: List<&2, M.Number>) -> Bool:
  match things:
    case Nil{}:
      True{}
    case Con{M.Thing{+k, +n, _, _}, rest}:
      Bool.and(Bool.not(M.claimed(seen, k, n)), distinct(rest, M.Number{k, n} <> seen))

# Every one of these things has one of these numbers.
def listed(things: List<&2, M.Thing>, +seen: List<&2, M.Number>) -> Bool:
  match things:
    case Nil{}:
      True{}
    case Con{M.Thing{k, n, _, _}, rest}:
      Bool.and(M.claimed(seen, k, n), listed(rest, seen))

# THE HISTORY. One change adds all things of the file, and then uses up the highest numbers that
# nothing on the map has: something new gets the number and is removed again. Then the project is
# saved and opened.

def given(things: List<&2, M.Thing>, used: List<&2, M.Number>) -> List<&2, M.Number>:
  match things:
    case Nil{}:
      used
    case Con{M.Thing{k, n, _, _}, rest}:
      given(rest, M.Number{k, n} <> used)

def note(it: Bool, k: Nat, n: Nat, used: List<&2, M.Number>) -> List<&2, M.Number>:
  match it:
    case True{}:
      used
    case False{}:
      M.Number{k, n} <> used

def noted(highest: List<&2, M.Number>, +used: List<&2, M.Number>) -> List<&2, M.Number>:
  match highest:
    case Nil{}:
      used
    case Con{M.Number{+k, +n}, rest}:
      noted(rest, note(M.claimed(used, k, n), k, n, used))

def spent.if(it: Bool, +k: Nat, +n: Nat, rest: List<&2, M.Edit>) -> List<&2, M.Edit>:
  match it:
    case True{}:
      rest
    case False{}:
      M.Add{k, n, 0n, 0n} <> M.Remove{k, n} <> rest

def spent(highest: List<&2, M.Number>, +used: List<&2, M.Number>) -> List<&2, M.Edit>:
  match highest:
    case Nil{}:
      Nil{}
    case Con{M.Number{+k, +n}, rest}:
      spent.if(M.claimed(used, k, n), k, n, spent(rest, note(M.claimed(used, k, n), k, n, used)))

def file(+things: List<&2, M.Thing>, highest: List<&2, M.Number>) -> List<&2, M.Step>:
  [M.Reopen{}, M.Change{List.append(&2, M.Edit, L.add(things), spent(highest, given(things, Nil{})))}]

# WHAT IT GIVES

def carry_claimed(+k: Nat, +n: Nat, +kind: Nat, +number: Nat, +it: F.True_(M.is_it(k, n, kind, number)), -seen: List<&2, M.Number>,
    h: F.True_(M.claimed(seen, k, n))) -> F.True_(M.claimed(seen, kind, number)):
  %F.eq_true(k, kind, F.first(Nat.is_eq(k, kind), Nat.is_eq(n, number), it)) : F.True_(M.claimed(seen, _, number))
  %F.eq_true(n, number, F.second(Nat.is_eq(k, kind), Nat.is_eq(n, number), it)) : F.True_(M.claimed(seen, k, _))
  h

def has_listed(things: List<&2, M.Thing>, +seen: List<&2, M.Number>, +kind: Nat, +number: Nat, +all: F.True_(listed(things, seen)),
    has: F.True_(M.has(things, kind, number))) -> F.True_(M.claimed(seen, kind, number)):
  match things:
    case Nil{}:
      Empty.absurd(F.True_(M.claimed(seen, kind, number)), F.never(has))
    case Con{M.Thing{+k, +n, _, _}, +rest}:
      F.or_one(M.is_it(k, n, kind, number), M.has(rest, kind, number), M.claimed(seen, kind, number), has,
        it => carry_claimed(k, n, kind, number, it, seen, F.first(M.claimed(seen, k, n), listed(rest, seen), all)),
        later => has_listed(rest, seen, kind, number, F.second(M.claimed(seen, k, n), listed(rest, seen), all), later))

def is_itself(+k: Nat, +n: Nat) -> F.True_(M.is_it(k, n, k, n)):
  F.both(Nat.is_eq(k, k), Nat.is_eq(n, n), F.eq_refl(k), F.eq_refl(n))

def listed_more(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +seen: List<&2, M.Number>, +all: F.True_(listed(things, seen))) ->
    F.True_(listed(things, M.Number{k, n} <> seen)):
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+l, +m, _, _}, +rest}:
      F.both(M.claimed(M.Number{k, n} <> seen, l, m), listed(rest, M.Number{k, n} <> seen),
        F.right(M.is_it(k, n, l, m), M.claimed(seen, l, m), F.first(M.claimed(seen, l, m), listed(rest, seen), all)),
        listed_more(rest, k, n, seen, F.second(M.claimed(seen, l, m), listed(rest, seen), all)))

def listed_new(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +w: Nat, +s: Nat, +seen: List<&2, M.Number>, +all: F.True_(listed(things, seen))) ->
    F.True_(listed(T.with(things, M.Thing{k, n, w, s}), M.Number{k, n} <> seen)):
  match things:
    case Nil{}:
      F.both(M.claimed(M.Number{k, n} <> seen, k, n), True{}, F.left(M.is_it(k, n, k, n), M.claimed(seen, k, n), is_itself(k, n)), {==})
    case Con{M.Thing{+l, +m, _, _}, +rest}:
      F.both(M.claimed(M.Number{k, n} <> seen, l, m), listed(T.with(rest, M.Thing{k, n, w, s}), M.Number{k, n} <> seen),
        F.right(M.is_it(k, n, l, m), M.claimed(seen, l, m), F.first(M.claimed(seen, l, m), listed(rest, seen), all)),
        listed_new(rest, k, n, w, s, seen, F.second(M.claimed(seen, l, m), listed(rest, seen), all)))

# All things go in, whatever comes after them in the change.
def things_go(things: List<&2, M.Thing>, +more: List<&2, M.Edit>, +done: List<&2, M.Thing>, +used: List<&2, M.Number>,
    +ok: F.True_(distinct(things, used)), +all: F.True_(listed(done, used))) ->
    {M.all_of(List.append(&2, M.Edit, L.add(things), more), Some{M.Version{done, used}}, used, Nil{}) ==
      M.all_of(more, Some{M.Version{List.append(&2, M.Thing, done, things), given(things, used)}}, given(things, used), Nil{}) : Maybe<&2, M.Version>}:
  match things:
    case Nil{}:
      %Equal.sym(List<&2, M.Thing>, List.append(&2, M.Thing, done, Nil{}), done, T.append_nil(done)) :
        {M.all_of(more, Some{M.Version{done, used}}, used, Nil{}) == M.all_of(more, Some{M.Version{_, used}}, used, Nil{}) : Maybe<&2, M.Version>}
      {==}
    case Con{M.Thing{+k, +n, +w, +s}, +rest}:
      +thing = {M.Thing{k, n, w, s} : M.Thing}
      +now = {M.Number{k, n} <> used : List<&2, M.Number>}
      +free = Bool.not(M.has(done, k, n))
      +alone = Bool.not(M.claimed(used, k, n))
      +after = distinct(rest, now)
      %T.append_with(done, thing, rest) :
        {M.all_of(List.append(&2, M.Edit, L.add(rest), more), M.only_if(Bool.and(free, alone), M.Version{T.with(done, thing), now}), now, Nil{}) ==
          M.all_of(more, Some{M.Version{_, given(rest, now)}}, given(rest, now), Nil{}) : Maybe<&2, M.Version>}
      %Equal.sym(Bool, Bool.and(free, alone), True{},
          F.both(free, alone, F.fewer_not(M.has(done, k, n), M.claimed(used, k, n), F.first(alone, after, ok), e => has_listed(done, used, k, n, all, e)), F.first(alone, after, ok))) :
        {M.all_of(List.append(&2, M.Edit, L.add(rest), more), M.only_if(_, M.Version{T.with(done, thing), now}), now, Nil{}) ==
          M.all_of(more, Some{M.Version{List.append(&2, M.Thing, T.with(done, thing), rest), given(rest, now)}}, given(rest, now), Nil{}) : Maybe<&2, M.Version>}
      things_go(rest, more, T.with(done, thing), now, F.second(alone, after, ok), listed_new(done, k, n, w, s, used, all))

# What was just added goes away again, and only that.
def has_new(things: List<&2, M.Thing>, +k: Nat, +n: Nat) -> F.True_(M.has(T.with(things, M.Thing{k, n, 0n, 0n}), k, n)):
  match things:
    case Nil{}:
      F.left(M.is_it(k, n, k, n), False{}, is_itself(k, n))
    case Con{M.Thing{+l, +m, _, _}, +rest}:
      F.right(M.is_it(l, m, k, n), M.has(T.with(rest, M.Thing{k, n, 0n, 0n}), k, n), has_new(rest, k, n))

def gone.if(it: Bool, +thing: M.Thing, +rest: List<&2, M.Thing>, -has: Bool, none: F.True_(Bool.not(Bool.or(it, has))), +fewer: List<&2, M.Thing>,
    then: F.True_(Bool.not(has)) -> {fewer == rest : List<&2, M.Thing>}) -> {M.without.if(it, thing, fewer) == thing <> rest : List<&2, M.Thing>}:
  match it:
    case True{}:
      Empty.absurd({fewer == thing <> rest : List<&2, M.Thing>}, F.never(none))
    case False{}:
      Equal.cong(List<&2, M.Thing>, List<&2, M.Thing>, r => thing <> r, fewer, rest, then(none))

def gone.last(it: Bool, +thing: M.Thing, yes: F.True_(it)) -> {M.without.if(it, thing, Nil{}) == Nil{} : List<&2, M.Thing>}:
  match it:
    case True{}:
      {==}
    case False{}:
      Empty.absurd({thing <> Nil{} == Nil{} : List<&2, M.Thing>}, F.never(yes))

def gone(things: List<&2, M.Thing>, +k: Nat, +n: Nat, none: F.True_(Bool.not(M.has(things, k, n)))) ->
    {M.without(T.with(things, M.Thing{k, n, 0n, 0n}), k, n) == things : List<&2, M.Thing>}:
  match things:
    case Nil{}:
      gone.last(M.is_it(k, n, k, n), M.Thing{k, n, 0n, 0n}, is_itself(k, n))
    case Con{M.Thing{+l, +m, +w, +s}, +rest}:
      gone.if(M.is_it(l, m, k, n), M.Thing{l, m, w, s}, rest, M.has(rest, k, n), none, M.without(T.with(rest, M.Thing{k, n, 0n, 0n}), k, n),
        e => gone(rest, k, n, e))

def one_spent(+k: Nat, +n: Nat, +more: List<&2, M.Edit>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>,
    +alone: F.True_(Bool.not(M.claimed(used, k, n))), +all: F.True_(listed(things, used))) ->
    {M.all_of(M.Add{k, n, 0n, 0n} <> M.Remove{k, n} <> more, Some{M.Version{things, used}}, used, Nil{}) ==
      M.all_of(more, Some{M.Version{things, M.Number{k, n} <> used}}, M.Number{k, n} <> used, Nil{}) : Maybe<&2, M.Version>}:
  +now = {M.Number{k, n} <> used : List<&2, M.Number>}
  +new = T.with(things, M.Thing{k, n, 0n, 0n})
  +free = {F.fewer_not(M.has(things, k, n), M.claimed(used, k, n), alone, e => has_listed(things, used, k, n, all, e)) : F.True_(Bool.not(M.has(things, k, n)))}
  %Equal.sym(Bool, Bool.and(Bool.not(M.has(things, k, n)), Bool.not(M.claimed(used, k, n))), True{},
      F.both(Bool.not(M.has(things, k, n)), Bool.not(M.claimed(used, k, n)), free, alone)) :
    {M.all_of(M.Remove{k, n} <> more, M.only_if(_, M.Version{new, now}), now, Nil{}) ==
      M.all_of(more, Some{M.Version{things, now}}, now, Nil{}) : Maybe<&2, M.Version>}
  %Equal.sym(Bool, M.has(new, k, n), True{}, has_new(things, k, n)) :
    {M.all_of(more, M.only_if(_, M.Version{M.without(new, k, n), now}), now, Nil{}) ==
      M.all_of(more, Some{M.Version{things, now}}, now, Nil{}) : Maybe<&2, M.Version>}
  %Equal.sym(List<&2, M.Thing>, M.without(new, k, n), things, gone(things, k, n, free)) :
    {M.all_of(more, Some{M.Version{_, now}}, now, Nil{}) == M.all_of(more, Some{M.Version{things, now}}, now, Nil{}) : Maybe<&2, M.Version>}
  {==}

def all_spent.if(it: Bool, +k: Nat, +n: Nat, +rest: List<&2, M.Number>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>,
    said: {M.claimed(used, k, n) == it : Bool}, +all: F.True_(listed(things, used)),
    then: @now: List<&2, M.Number> -> F.True_(listed(things, now)) ->
      {M.all_of(spent(rest, now), Some{M.Version{things, now}}, now, Nil{}) == Some{M.Version{things, noted(rest, now)}} : Maybe<&2, M.Version>}) ->
    {M.all_of(spent.if(it, k, n, spent(rest, note(it, k, n, used))), Some{M.Version{things, used}}, used, Nil{}) ==
      Some{M.Version{things, noted(rest, note(it, k, n, used))}} : Maybe<&2, M.Version>}:
  match it:
    case True{}:
      then(used)(all)
    case False{}:
      Equal.trans(Maybe<&2, M.Version>, M.all_of(M.Add{k, n, 0n, 0n} <> M.Remove{k, n} <> spent(rest, M.Number{k, n} <> used), Some{M.Version{things, used}}, used, Nil{}),
        M.all_of(spent(rest, M.Number{k, n} <> used), Some{M.Version{things, M.Number{k, n} <> used}}, M.Number{k, n} <> used, Nil{}),
        Some{M.Version{things, noted(rest, M.Number{k, n} <> used)}},
        one_spent(k, n, spent(rest, M.Number{k, n} <> used), things, used, F.not_so(M.claimed(used, k, n), said), all),
        then(M.Number{k, n} <> used)(listed_more(things, k, n, used, all)))

def all_spent(highest: List<&2, M.Number>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>, +all: F.True_(listed(things, used))) ->
    {M.all_of(spent(highest, used), Some{M.Version{things, used}}, used, Nil{}) == Some{M.Version{things, noted(highest, used)}} : Maybe<&2, M.Version>}:
  match highest:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      all_spent.if(M.claimed(used, k, n), k, n, rest, things, used, {==}, all, now => h => all_spent(rest, things, now, h))

def given_claimed(things: List<&2, M.Thing>, +used: List<&2, M.Number>, +kind: Nat, +number: Nat, h: F.True_(M.claimed(used, kind, number))) ->
    F.True_(M.claimed(given(things, used), kind, number)):
  match things:
    case Nil{}:
      h
    case Con{M.Thing{+k, +n, _, _}, +rest}:
      given_claimed(rest, M.Number{k, n} <> used, kind, number, F.right(M.is_it(k, n, kind, number), M.claimed(used, kind, number), h))

def given_listed(things: List<&2, M.Thing>, +used: List<&2, M.Number>) -> F.True_(listed(things, given(things, used))):
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+k, +n, _, _}, +rest}:
      +now = {M.Number{k, n} <> used : List<&2, M.Number>}
      F.both(M.claimed(given(rest, now), k, n), listed(rest, given(rest, now)),
        given_claimed(rest, now, k, n, F.left(M.is_it(k, n, k, n), M.claimed(used, k, n), is_itself(k, n))), given_listed(rest, now))

def is_now(new: Maybe<&2, M.Version>) -> M.Sheet:
  match new:
    case None{}:
      M.Sheet{M.Version{Nil{}, Nil{}}, Nil{}, Nil{}}
    case Some{map}:
      M.Sheet{map, Nil{}, Nil{}}

# A change of a new map, then saved and opened.
def after_one(new: Maybe<&2, M.Version>) ->
    {M.step(M.commit(new, M.Version{Nil{}, Nil{}}, Nil{}, Nil{}), M.Reopen{}) == is_now(new) : M.Sheet}:
  match new:
    case None{}:
      {==}
    case Some{M.Version{Nil{}, Nil{}}}:
      {==}
    case Some{M.Version{Con{M.Thing{_, _, _, _}, _}, _}}:
      {==}
    case Some{M.Version{Nil{}, Con{M.Number{_, _}, _}}}:
      {==}

# Exactly this map comes out, with nothing to undo or redo.
def opened(+things: List<&2, M.Thing>, +highest: List<&2, M.Number>, +ok: F.True_(distinct(things, Nil{}))) ->
    {M.run(file(things, highest)) == M.Sheet{M.Version{things, noted(highest, given(things, Nil{}))}, Nil{}, Nil{}} : M.Sheet}:
  +used = given(things, Nil{})
  +edits = List.append(&2, M.Edit, L.add(things), spent(highest, used))
  +got = M.change(edits, M.Version{Nil{}, Nil{}})
  +wanted = {Some{M.Version{things, noted(highest, used)}} : Maybe<&2, M.Version>}
  Equal.trans(M.Sheet, M.run(file(things, highest)), is_now(got), is_now(wanted), after_one(got),
    Equal.cong(Maybe<&2, M.Version>, M.Sheet, m => is_now(m), got, wanted,
      Equal.trans(Maybe<&2, M.Version>, got, M.all_of(spent(highest, used), Some{M.Version{things, used}}, used, Nil{}), wanted,
        things_go(things, spent(highest, used), Nil{}, Nil{}, ok, {==}), all_spent(highest, things, used, given_listed(things, Nil{})))))

# THE NEXT NUMBERS

def highest_low(used: List<&2, M.Number>, +kind: Nat, +top: Nat, +h: F.True_(N.up_to(used, kind, top))) -> F.True_(Nat.is_le(M.highest(used, kind), top)):
  match used:
    case Nil{}:
      F.none_le(top)
    case Con{M.Number{+k, +n}, +rest}:
      +here = Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, top))
      F.max_low(Bool.pick(Nat, Nat.is_eq(k, kind), n, 0n), M.highest(rest, kind), top,
        F.pick_low(Nat.is_eq(k, kind), n, top, F.first(here, N.up_to(rest, kind, top), h)), highest_low(rest, kind, top, F.second(here, N.up_to(rest, kind, top), h)))

# Everything that the history gives out is on the map or in the file, so the file's highest is above it.
def given_low(things: List<&2, M.Thing>, +highest: List<&2, M.Number>, +used: List<&2, M.Number>, +kind: Nat, +top: Nat,
    +high: F.True_(T.covered(things, highest)), +h: F.True_(N.up_to(highest, kind, top)), +so_far: F.True_(N.up_to(used, kind, top))) ->
    F.True_(N.up_to(given(things, used), kind, top)):
  match things:
    case Nil{}:
      so_far
    case Con{M.Thing{+k, +n, _, _}, +rest}:
      +in_file = M.reached(highest, k, n)
      given_low(rest, highest, M.Number{k, n} <> used, kind, top, F.second(in_file, T.covered(rest, highest), high), h,
        F.both(Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, top)), N.up_to(used, kind, top),
          F.suppose(Nat.is_eq(k, kind), Nat.is_le(n, top), +e => N.reached_low(highest, kind, n, top, h,
            {%F.eq_true(k, kind, e) : F.True_(M.reached(highest, _, n)); F.first(in_file, T.covered(rest, highest), high) : F.True_(M.reached(highest, kind, n))})), so_far))

def note_low(it: Bool, +k: Nat, +n: Nat, +used: List<&2, M.Number>, +kind: Nat, +top: Nat,
    here: F.True_(Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, top))), h: F.True_(N.up_to(used, kind, top))) -> F.True_(N.up_to(note(it, k, n, used), kind, top)):
  match it:
    case True{}:
      h
    case False{}:
      F.both(Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, top)), N.up_to(used, kind, top), here, h)

def noted_low(highest: List<&2, M.Number>, +used: List<&2, M.Number>, +kind: Nat, +top: Nat,
    +h: F.True_(N.up_to(highest, kind, top)), +so_far: F.True_(N.up_to(used, kind, top))) -> F.True_(N.up_to(noted(highest, used), kind, top)):
  match highest:
    case Nil{}:
      so_far
    case Con{M.Number{+k, +n}, +rest}:
      +here = Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, top))
      noted_low(rest, note(M.claimed(used, k, n), k, n, used), kind, top, F.second(here, N.up_to(rest, kind, top), h),
        note_low(M.claimed(used, k, n), k, n, used, kind, top, F.first(here, N.up_to(rest, kind, top), h), so_far))

# And each number of the file is given out.
def note_claimed(it: Bool, +k: Nat, +n: Nat, +used: List<&2, M.Number>, +kind: Nat, +number: Nat, h: F.True_(M.claimed(used, kind, number))) ->
    F.True_(M.claimed(note(it, k, n, used), kind, number)):
  match it:
    case True{}:
      h
    case False{}:
      F.right(M.is_it(k, n, kind, number), M.claimed(used, kind, number), h)

def noted_claimed(highest: List<&2, M.Number>, +used: List<&2, M.Number>, +kind: Nat, +number: Nat, h: F.True_(M.claimed(used, kind, number))) ->
    F.True_(M.claimed(noted(highest, used), kind, number)):
  match highest:
    case Nil{}:
      h
    case Con{M.Number{+k, +n}, +rest}:
      noted_claimed(rest, note(M.claimed(used, k, n), k, n, used), kind, number, note_claimed(M.claimed(used, k, n), k, n, used, kind, number, h))

def note_itself(it: Bool, +k: Nat, +n: Nat, +used: List<&2, M.Number>, said: {M.claimed(used, k, n) == it : Bool}) ->
    F.True_(M.claimed(note(it, k, n, used), k, n)):
  match it:
    case True{}:
      said
    case False{}:
      F.left(M.is_it(k, n, k, n), M.claimed(used, k, n), is_itself(k, n))

def all_low(highest: List<&2, M.Number>, +used: List<&2, M.Number>, +kind: Nat, +top: Nat, +h: F.True_(N.up_to(noted(highest, used), kind, top))) ->
    F.True_(N.up_to(highest, kind, top)):
  match highest:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      +now = note(M.claimed(used, k, n), k, n, used)
      F.both(Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, top)), N.up_to(rest, kind, top),
        F.suppose(Nat.is_eq(k, kind), Nat.is_le(n, top), +e => N.reached_low(noted(rest, now), kind, n, top, h,
          N.claimed_reached(noted(rest, now), kind, n,
            {%F.eq_true(k, kind, e) : F.True_(M.claimed(noted(rest, now), _, n)); noted_claimed(rest, now, k, n, note_itself(M.claimed(used, k, n), k, n, used, {==})) : F.True_(M.claimed(noted(rest, now), kind, n))}))),
        all_low(rest, now, kind, top, h))

def offers(+things: List<&2, M.Thing>, +highest: List<&2, M.Number>, +kind: Nat, +high: F.True_(T.covered(things, highest))) ->
    {M.highest(noted(highest, given(things, Nil{})), kind) == M.highest(highest, kind) : Nat}:
  +used = noted(highest, given(things, Nil{}))
  +top = M.highest(highest, kind)
  F.le_both(M.highest(used, kind), top,
    highest_low(used, kind, top, noted_low(highest, given(things, Nil{}), kind, top, N.highest_is(highest, kind),
      given_low(things, highest, Nil{}, kind, top, high, N.highest_is(highest, kind), {==}))),
    highest_low(highest, kind, M.highest(used, kind), all_low(highest, given(things, Nil{}), kind, M.highest(used, kind), N.highest_is(used, kind))))

# ANY FILE THAT THE GAME OPENS: its things, and after them the next free numbers that it asks for.
def any_file(+things: List<&2, M.Thing>, +highest: List<&2, M.Number>, +kind: Nat, +ok: F.True_(distinct(things, Nil{})), +high: F.True_(T.covered(things, highest))) ->
    {M.on(M.run(file(things, highest))) == things : List<&2, M.Thing>} & {M.next(M.run(file(things, highest)), kind) == 1n+M.highest(highest, kind) : Nat}:
  +map = {M.Sheet{M.Version{things, noted(highest, given(things, Nil{}))}, Nil{}, Nil{}} : M.Sheet}
  (Equal.cong(M.Sheet, List<&2, M.Thing>, m => M.on(m), M.run(file(things, highest)), map, opened(things, highest, ok)),
    Equal.trans(Nat, M.next(M.run(file(things, highest)), kind), M.next(map, kind), 1n+M.highest(highest, kind),
      Equal.cong(M.Sheet, Nat, m => M.next(m, kind), M.run(file(things, highest)), map, opened(things, highest, ok)),
      Equal.cong(Nat, Nat, n => 1n+n, M.highest(noted(highest, given(things, Nil{})), kind), M.highest(highest, kind), offers(things, highest, kind, high))))
