import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T
import ./change.bend as C
import ./next.bend as N

# Laws 1 and 2. Four facts hold after every history, for every kind and number, and each step keeps
# them. The first two are about the map now and about all that Undo and Redo can bring back.
#
#   fine    every number there is in its list of used ones, and at most one thing has this number
#   seen    a thing with this number there was on the map with it, now or before
#   known   if anything ever had this number, it is in the list of used ones now
#   came    a thing that has this number after a step had it before, or nothing ever had it

# FINE

def fine(versions: List<&2, M.Version>, +kind: Nat, +number: Nat) -> Bool:
  match versions:
    case Nil{}:
      True{}
    case Con{M.Version{+things, used}, rest}:
      Bool.and(Bool.and(T.covered(things, used), T.once(things, kind, number)), fine(rest, kind, number))

def all_fine(map: M.Sheet, +kind: Nat, +number: Nat) -> Bool:
  match map:
    case M.Sheet{now, past, future}:
      Bool.and(fine([now], kind, number), Bool.and(fine(past, kind, number), fine(future, kind, number)))

# Dropping the oldest steps for Undo.
def fine_taken(versions: List<&2, M.Version>, n: Nat, +kind: Nat, +number: Nat, +h: F.True_(fine(versions, kind, number))) ->
    F.True_(fine(List.take(&2, M.Version, versions, n), kind, number)):
  match versions n:
    case Nil{} 0n:
      {==}
    case Nil{} 1n+_:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{M.Version{+things, +used}, +rest} 1n+n:
      +ok = Bool.and(T.covered(things, used), T.once(things, kind, number))
      F.both(ok, fine(List.take(&2, M.Version, rest, n), kind, number), F.first(ok, fine(rest, kind, number), h),
        fine_taken(rest, n, kind, number, F.second(ok, fine(rest, kind, number), h)))

# From the facts about one change.
def held_fine(+things: List<&2, M.Thing>, +used: List<&2, M.Number>, +old: List<&2, M.Thing>, +before: List<&2, M.Number>, +kind: Nat, +number: Nat, +which: Nat,
    +h: F.True_(C.holds(Some{M.Version{things, used}}, old, before, kind, number, which))) -> F.True_(fine([M.Version{things, used}], kind, number)):
  +a = T.covered(things, used)
  +b = T.once(things, kind, number)
  +c = C.came(things, old, before, kind, number, which)
  +d = C.stays(before, used, kind, number)
  F.and_true(Bool.and(a, b), F.both(a, b, F.first(a, Bool.and(b, Bool.and(c, d)), h), F.first(b, Bool.and(c, d), F.second(a, Bool.and(b, Bool.and(c, d)), h))))

def commit_fine.if(nothing: Bool, new: M.Version, +now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, +kind: Nat, +number: Nat,
    +h: F.True_(all_fine(M.Sheet{now, past, future}, kind, number)), ok: F.True_(fine([new], kind, number))) ->
    F.True_(all_fine(M.commit.if(nothing, new, now, past, future), kind, number)):
  match nothing new now:
    case True{} _ _:
      h
    case False{} M.Version{+things, +used} M.Version{+old, +numbers}:
      +ok_ = Bool.and(T.covered(old, numbers), T.once(old, kind, number))
      +pasts = fine(past, kind, number)
      +futures = fine(future, kind, number)
      F.three(fine([M.Version{things, used}], kind, number), fine(List.take(&2, M.Version, M.Version{old, numbers} <> past, M.limit()), kind, number), True{}, ok,
        fine_taken(M.Version{old, numbers} <> past, M.limit(), kind, number,
          F.both(ok_, pasts, F.first(ok_, True{}, F.first(Bool.and(ok_, True{}), Bool.and(pasts, futures), h)),
            F.first(pasts, futures, F.second(Bool.and(ok_, True{}), Bool.and(pasts, futures), h)))), {==})

def commit_fine(new: Maybe<&2, M.Version>, +now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, +old: List<&2, M.Thing>, +before: List<&2, M.Number>,
    +kind: Nat, +number: Nat, h: F.True_(all_fine(M.Sheet{now, past, future}, kind, number)), ok: F.True_(C.holds(new, old, before, kind, number, 0n))) ->
    F.True_(all_fine(M.commit(new, now, past, future), kind, number)):
  match new:
    case None{}:
      h
    case Some{M.Version{+things, +used}}:
      commit_fine.if(M.same(M.Version{things, used}, now), M.Version{things, used}, now, past, future, kind, number, h,
        held_fine(things, used, old, before, kind, number, 0n, ok))

# An older state with the numbers given out since.
def restored(+things: List<&2, M.Thing>, +used: List<&2, M.Number>, +since: List<&2, M.Number>, +kind: Nat, +number: Nat,
    +h: F.True_(Bool.and(T.covered(things, used), T.once(things, kind, number)))) ->
    F.True_(fine([M.Version{things, List.append(&2, M.Number, since, used)}], kind, number)):
  +a = T.covered(things, used)
  +b = T.once(things, kind, number)
  +more = T.covered(things, List.append(&2, M.Number, since, used))
  F.and_true(Bool.and(more, b), F.both(more, b, T.covered_more(things, since, used, F.first(a, b, h)), F.second(a, b, h)))

def change_fine(+edits: List<&2, M.Edit>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>, +kind: Nat, +number: Nat, +which: Nat,
    +h: F.True_(fine([M.Version{things, used}], kind, number))) ->
    F.True_(C.holds(M.change(edits, M.Version{things, used}), things, used, kind, number, which)):
  +a = T.covered(things, used)
  +b = T.once(things, kind, number)
  C.change_holds(edits, things, used, kind, number, which, F.first(a, b, F.first(Bool.and(a, b), True{}, h)), F.second(a, b, F.first(Bool.and(a, b), True{}, h)))

def step_fine(map: M.Sheet, step: M.Step, +kind: Nat, +number: Nat, +h: F.True_(all_fine(map, kind, number))) -> F.True_(all_fine(M.step(map, step), kind, number)):
  match map step:
    case M.Sheet{M.Version{+things, +used}, +past, +future} M.Change{+edits}:
      +here = fine([M.Version{things, used}], kind, number)
      commit_fine(M.change(edits, M.Version{things, used}), M.Version{things, used}, past, future, things, used, kind, number, h,
        change_fine(edits, things, used, kind, number, 0n, F.first(here, Bool.and(fine(past, kind, number), fine(future, kind, number)), h)))
    case M.Sheet{M.Version{_, _}, Nil{}, _} M.Undo{}:
      h
    case M.Sheet{M.Version{+things, +used}, Con{M.Version{+older, +numbers}, +past}, +future} M.Undo{}:
      +a = Bool.and(T.covered(things, used), T.once(things, kind, number))
      +b = Bool.and(T.covered(older, numbers), T.once(older, kind, number))
      +c = fine(past, kind, number)
      +d = fine(future, kind, number)
      +rest = F.second(Bool.and(a, True{}), Bool.and(Bool.and(b, c), d), h)
      F.three(fine([M.Version{older, List.append(&2, M.Number, used, numbers)}], kind, number), c, Bool.and(a, d),
        restored(older, numbers, used, kind, number, F.first(b, c, F.first(Bool.and(b, c), d, rest))), F.second(b, c, F.first(Bool.and(b, c), d, rest)),
        F.both(a, d, F.first(a, True{}, F.first(Bool.and(a, True{}), Bool.and(Bool.and(b, c), d), h)), F.second(Bool.and(b, c), d, rest)))
    case M.Sheet{M.Version{_, _}, _, Nil{}} M.Redo{}:
      h
    case M.Sheet{M.Version{+things, +used}, +past, Con{M.Version{+newer, +numbers}, +future}} M.Redo{}:
      +a = Bool.and(T.covered(things, used), T.once(things, kind, number))
      +b = Bool.and(T.covered(newer, numbers), T.once(newer, kind, number))
      +c = fine(past, kind, number)
      +d = fine(future, kind, number)
      +rest = F.second(Bool.and(a, True{}), Bool.and(c, Bool.and(b, d)), h)
      F.three(fine([M.Version{newer, List.append(&2, M.Number, used, numbers)}], kind, number), Bool.and(a, c), d,
        restored(newer, numbers, used, kind, number, F.first(b, d, F.second(c, Bool.and(b, d), rest))),
        F.both(a, c, F.first(a, True{}, F.first(Bool.and(a, True{}), Bool.and(c, Bool.and(b, d)), h)), F.first(c, Bool.and(b, d), rest)),
        F.second(b, d, F.second(c, Bool.and(b, d), rest)))
    case M.Sheet{+now, +past, +future} M.Reopen{}:
      F.three(fine([now], kind, number), True{}, True{}, F.first(fine([now], kind, number), Bool.and(fine(past, kind, number), fine(future, kind, number)), h), {==}, {==})

def always_fine(history: List<&2, M.Step>, +kind: Nat, +number: Nat) -> F.True_(all_fine(M.run(history), kind, number)):
  match history:
    case Nil{}:
      {==}
    case Con{+latest, +before}:
      step_fine(M.run(before), latest, kind, number, always_fine(before, kind, number))

# SEEN. `was_` is whether this thing ever had this number, up to the state `map`.

def seen(versions: List<&2, M.Version>, +was_: Bool, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  match versions:
    case Nil{}:
      True{}
    case Con{M.Version{things, _}, rest}:
      Bool.and(Bool.or(Bool.not(L.there(things, kind, number, which)), was_), seen(rest, was_, kind, number, which))

def all_seen(map: M.Sheet, +was_: Bool, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  match map:
    case M.Sheet{now, past, future}:
      Bool.and(seen([now], was_, kind, number, which), Bool.and(seen(past, was_, kind, number, which), seen(future, was_, kind, number, which)))

# Whether this thing has or ever had this number after a step to `map`.
def and_now(map: M.Sheet, was_: Bool, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  Bool.or(L.there(M.on(map), kind, number, which), was_)

def seen_more(versions: List<&2, M.Version>, +was_: Bool, +more: Bool, +kind: Nat, +number: Nat, +which: Nat, +so: F.If(was_, more),
    +h: F.True_(seen(versions, was_, kind, number, which))) -> F.True_(seen(versions, more, kind, number, which)):
  match versions:
    case Nil{}:
      {==}
    case Con{M.Version{+things, _}, +rest}:
      +there = L.there(things, kind, number, which)
      F.both(Bool.or(Bool.not(there), more), seen(rest, more, kind, number, which),
        F.suppose(there, more, e => F.use(was_, more, so, F.use(there, was_, F.first(Bool.or(Bool.not(there), was_), seen(rest, was_, kind, number, which), h), e))),
        seen_more(rest, was_, more, kind, number, which, so, F.second(Bool.or(Bool.not(there), was_), seen(rest, was_, kind, number, which), h)))

def seen_taken(versions: List<&2, M.Version>, n: Nat, +was_: Bool, +kind: Nat, +number: Nat, +which: Nat,
    +h: F.True_(seen(versions, was_, kind, number, which))) -> F.True_(seen(List.take(&2, M.Version, versions, n), was_, kind, number, which)):
  match versions n:
    case Nil{} 0n:
      {==}
    case Nil{} 1n+_:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{M.Version{+things, +used}, +rest} 1n+n:
      +ok = Bool.or(Bool.not(L.there(things, kind, number, which)), was_)
      F.both(ok, seen(List.take(&2, M.Version, rest, n), was_, kind, number, which), F.first(ok, seen(rest, was_, kind, number, which), h),
        seen_taken(rest, n, was_, kind, number, which, F.second(ok, seen(rest, was_, kind, number, which), h)))

def also(+b: Bool, +there: Bool) -> F.If(b, Bool.or(there, b)):
  F.suppose(b, Bool.or(there, b), e => F.right(there, b, e))

# The state now, when `was_` begins with whether the thing is there now.
def seen_now(+things: List<&2, M.Thing>, -used: List<&2, M.Number>, +was_: Bool, +kind: Nat, +number: Nat, +which: Nat) ->
    F.True_(seen([M.Version{things, used}], Bool.or(L.there(things, kind, number, which), was_), kind, number, which)):
  +there = L.there(things, kind, number, which)
  F.and_true(Bool.or(Bool.not(there), Bool.or(there, was_)), F.suppose(there, Bool.or(there, was_), e => F.left(there, was_, e)))

# When everything stays.
def stay_seen(+things: List<&2, M.Thing>, +used: List<&2, M.Number>, +past: List<&2, M.Version>, +future: List<&2, M.Version>, +was_: Bool,
    +kind: Nat, +number: Nat, +which: Nat, +h: F.True_(all_seen(M.Sheet{M.Version{things, used}, past, future}, was_, kind, number, which))) ->
    F.True_(all_seen(M.Sheet{M.Version{things, used}, past, future}, Bool.or(L.there(things, kind, number, which), was_), kind, number, which)):
  +there = L.there(things, kind, number, which)
  +more = Bool.or(there, was_)
  +so = also(was_, there)
  +a = seen([M.Version{things, used}], was_, kind, number, which)
  +b = seen(past, was_, kind, number, which)
  +c = seen(future, was_, kind, number, which)
  F.three(seen([M.Version{things, used}], more, kind, number, which), seen(past, more, kind, number, which), seen(future, more, kind, number, which),
    seen_now(things, used, was_, kind, number, which),
    seen_more(past, was_, more, kind, number, which, so, F.first(b, c, F.second(a, Bool.and(b, c), h))),
    seen_more(future, was_, more, kind, number, which, so, F.second(b, c, F.second(a, Bool.and(b, c), h))))

def commit_seen.if(nothing: Bool, new: M.Version, now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, +was_: Bool,
    +kind: Nat, +number: Nat, +which: Nat, +h: F.True_(all_seen(M.Sheet{now, past, future}, was_, kind, number, which))) ->
    F.True_(all_seen(M.commit.if(nothing, new, now, past, future), and_now(M.commit.if(nothing, new, now, past, future), was_, kind, number, which), kind, number, which)):
  match nothing new now:
    case True{} _ M.Version{+old, +numbers}:
      stay_seen(old, numbers, past, future, was_, kind, number, which, h)
    case False{} M.Version{+things, +used} M.Version{+old, +numbers}:
      +there = L.there(things, kind, number, which)
      +more = Bool.or(there, was_)
      +so = also(was_, there)
      +ok = Bool.or(Bool.not(L.there(old, kind, number, which)), was_)
      +pasts = seen(past, was_, kind, number, which)
      +futures = seen(future, was_, kind, number, which)
      F.three(seen([M.Version{things, used}], more, kind, number, which),
        seen(List.take(&2, M.Version, M.Version{old, numbers} <> past, M.limit()), more, kind, number, which), True{},
        seen_now(things, used, was_, kind, number, which),
        seen_taken(M.Version{old, numbers} <> past, M.limit(), more, kind, number, which,
          seen_more(M.Version{old, numbers} <> past, was_, more, kind, number, which, so,
            F.both(ok, pasts, F.first(ok, True{}, F.first(Bool.and(ok, True{}), Bool.and(pasts, futures), h)),
              F.first(pasts, futures, F.second(Bool.and(ok, True{}), Bool.and(pasts, futures), h))))), {==})

def commit_seen(new: Maybe<&2, M.Version>, +now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, +was_: Bool,
    +kind: Nat, +number: Nat, +which: Nat, h: F.True_(all_seen(M.Sheet{now, past, future}, was_, kind, number, which))) ->
    F.True_(all_seen(M.commit(new, now, past, future), and_now(M.commit(new, now, past, future), was_, kind, number, which), kind, number, which)):
  match new now:
    case None{} M.Version{+things, +used}:
      stay_seen(things, used, past, future, was_, kind, number, which, h)
    case Some{+new} now:
      +now = now
      commit_seen.if(M.same(new, now), new, now, past, future, was_, kind, number, which, h)

def step_seen(map: M.Sheet, step: M.Step, +was_: Bool, +kind: Nat, +number: Nat, +which: Nat, +h: F.True_(all_seen(map, was_, kind, number, which))) ->
    F.True_(all_seen(M.step(map, step), and_now(M.step(map, step), was_, kind, number, which), kind, number, which)):
  match map step:
    case M.Sheet{M.Version{+things, +used}, +past, +future} M.Change{+edits}:
      commit_seen(M.change(edits, M.Version{things, used}), M.Version{things, used}, past, future, was_, kind, number, which, h)
    case M.Sheet{M.Version{+things, +used}, Nil{}, +future} M.Undo{}:
      stay_seen(things, used, Nil{}, future, was_, kind, number, which, h)
    case M.Sheet{M.Version{+things, +used}, Con{M.Version{+older, +numbers}, +past}, +future} M.Undo{}:
      +more = Bool.or(L.there(older, kind, number, which), was_)
      +so = also(was_, L.there(older, kind, number, which))
      +a = Bool.or(Bool.not(L.there(things, kind, number, which)), was_)
      +b = Bool.or(Bool.not(L.there(older, kind, number, which)), was_)
      +c = seen(past, was_, kind, number, which)
      +d = seen(future, was_, kind, number, which)
      +rest = F.second(Bool.and(a, True{}), Bool.and(Bool.and(b, c), d), h)
      F.three(seen([M.Version{older, List.append(&2, M.Number, used, numbers)}], more, kind, number, which), seen(past, more, kind, number, which),
        seen(M.Version{things, used} <> future, more, kind, number, which),
        seen_now(older, List.append(&2, M.Number, used, numbers), was_, kind, number, which),
        seen_more(past, was_, more, kind, number, which, so, F.second(b, c, F.first(Bool.and(b, c), d, rest))),
        seen_more(M.Version{things, used} <> future, was_, more, kind, number, which, so,
          F.both(a, d, F.first(a, True{}, F.first(Bool.and(a, True{}), Bool.and(Bool.and(b, c), d), h)), F.second(Bool.and(b, c), d, rest))))
    case M.Sheet{M.Version{+things, +used}, +past, Nil{}} M.Redo{}:
      stay_seen(things, used, past, Nil{}, was_, kind, number, which, h)
    case M.Sheet{M.Version{+things, +used}, +past, Con{M.Version{+newer, +numbers}, +future}} M.Redo{}:
      +more = Bool.or(L.there(newer, kind, number, which), was_)
      +so = also(was_, L.there(newer, kind, number, which))
      +a = Bool.or(Bool.not(L.there(things, kind, number, which)), was_)
      +b = Bool.or(Bool.not(L.there(newer, kind, number, which)), was_)
      +c = seen(past, was_, kind, number, which)
      +d = seen(future, was_, kind, number, which)
      +rest = F.second(Bool.and(a, True{}), Bool.and(c, Bool.and(b, d)), h)
      F.three(seen([M.Version{newer, List.append(&2, M.Number, used, numbers)}], more, kind, number, which),
        seen(M.Version{things, used} <> past, more, kind, number, which), seen(future, more, kind, number, which),
        seen_now(newer, List.append(&2, M.Number, used, numbers), was_, kind, number, which),
        seen_more(M.Version{things, used} <> past, was_, more, kind, number, which, so,
          F.both(a, c, F.first(a, True{}, F.first(Bool.and(a, True{}), Bool.and(c, Bool.and(b, d)), h)), F.first(c, Bool.and(b, d), rest))),
        seen_more(future, was_, more, kind, number, which, so, F.second(b, d, F.second(c, Bool.and(b, d), rest))))
    case M.Sheet{M.Version{+things, +used}, _, _} M.Reopen{}:
      F.three(seen([M.Version{things, used}], Bool.or(L.there(things, kind, number, which), was_), kind, number, which), True{}, True{},
        seen_now(things, used, was_, kind, number, which), {==}, {==})

def always_seen(history: List<&2, M.Step>, +kind: Nat, +number: Nat, +which: Nat) ->
    F.True_(all_seen(M.run(history), L.was(history, kind, number, which), kind, number, which)):
  match history:
    case Nil{}:
      {==}
    case Con{+latest, +before}:
      step_seen(M.run(before), latest, L.was(before, kind, number, which), kind, number, which, always_seen(before, kind, number, which))

# KNOWN

def used_of(map: M.Sheet) -> List<&2, M.Number>:
  match map:
    case M.Sheet{M.Version{_, used}, _, _}:
      used

def fine_now(map: M.Sheet, +kind: Nat, +number: Nat, h: F.True_(all_fine(map, kind, number))) ->
    F.True_(Bool.and(T.covered(M.on(map), used_of(map)), T.once(M.on(map), kind, number))):
  match map:
    case M.Sheet{M.Version{+things, +used}, +past, +future}:
      +ok = Bool.and(T.covered(things, used), T.once(things, kind, number))
      F.first(ok, True{}, F.first(Bool.and(ok, True{}), Bool.and(fine(past, kind, number), fine(future, kind, number)), h))

def commit_used.if(nothing: Bool, new: M.Version, now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, +kind: Nat, +number: Nat,
    x: F.True_(M.reached(used_of(M.Sheet{now, past, future}), kind, number)), y: F.True_(M.reached(used_of(M.Sheet{new, past, future}), kind, number))) ->
    F.True_(M.reached(used_of(M.commit.if(nothing, new, now, past, future)), kind, number)):
  match nothing new now:
    case True{} _ M.Version{_, _}:
      x
    case False{} M.Version{_, _} _:
      y

def commit_used(new: Maybe<&2, M.Version>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>, +past: List<&2, M.Version>, +future: List<&2, M.Version>,
    +kind: Nat, +number: Nat, +h: F.True_(C.holds(new, things, used, kind, number, 0n)), +r: F.True_(M.reached(used, kind, number))) ->
    F.True_(M.reached(used_of(M.commit(new, M.Version{things, used}, past, future)), kind, number)):
  match new:
    case None{}:
      r
    case Some{M.Version{+more, +numbers}}:
      +a = T.covered(more, numbers)
      +b = T.once(more, kind, number)
      +c = C.came(more, things, used, kind, number, 0n)
      +d = C.stays(used, numbers, kind, number)
      commit_used.if(M.same(M.Version{more, numbers}, M.Version{things, used}), M.Version{more, numbers}, M.Version{things, used}, past, future, kind, number, r,
        F.use(M.reached(used, kind, number), M.reached(numbers, kind, number), F.second(c, d, F.second(b, Bool.and(c, d), F.second(a, Bool.and(b, Bool.and(c, d)), h))), r))

# No step forgets a number that was given out.
def step_used(map: M.Sheet, step: M.Step, +kind: Nat, +number: Nat, +h: F.True_(all_fine(map, kind, number)), +r: F.True_(M.reached(used_of(map), kind, number))) ->
    F.True_(M.reached(used_of(M.step(map, step)), kind, number)):
  match map step:
    case M.Sheet{M.Version{+things, +used}, +past, +future} M.Change{+edits}:
      +here = fine([M.Version{things, used}], kind, number)
      commit_used(M.change(edits, M.Version{things, used}), things, used, past, future, kind, number,
        change_fine(edits, things, used, kind, number, 0n, F.first(here, Bool.and(fine(past, kind, number), fine(future, kind, number)), h)), r)
    case M.Sheet{M.Version{_, _}, Nil{}, _} M.Undo{}:
      r
    case M.Sheet{M.Version{_, +used}, Con{M.Version{_, +numbers}, _}, _} M.Undo{}:
      T.reached_since(used, numbers, kind, number, r)
    case M.Sheet{M.Version{_, _}, _, Nil{}} M.Redo{}:
      r
    case M.Sheet{M.Version{_, +used}, _, Con{M.Version{_, +numbers}, _}} M.Redo{}:
      T.reached_since(used, numbers, kind, number, r)
    case M.Sheet{M.Version{_, _}, _, _} M.Reopen{}:
      r

def always_known(history: List<&2, M.Step>, +kind: Nat, +number: Nat, +which: Nat) ->
    F.If(L.was(history, kind, number, which), M.reached(used_of(M.run(history)), kind, number)):
  match history:
    case Nil{}:
      {==}
    case Con{+latest, +before}:
      +now = M.run(latest <> before)
      +there = L.there(M.on(now), kind, number, which)
      +goal = M.reached(used_of(now), kind, number)
      F.suppose(Bool.or(there, L.was(before, kind, number, which)), goal,
        e => F.or_one(there, L.was(before, kind, number, which), goal, e,
          x => T.has_reached(M.on(now), used_of(now), kind, number,
            F.first(T.covered(M.on(now), used_of(now)), T.once(M.on(now), kind, number), fine_now(now, kind, number, always_fine(latest <> before, kind, number))),
            T.there_has(M.on(now), kind, number, which, x)),
          y => step_used(M.run(before), latest, kind, number, always_fine(before, kind, number),
            F.use(L.was(before, kind, number, which), M.reached(used_of(M.run(before)), kind, number), always_known(before, kind, number, which), y))))

# CAME

def came(map: M.Sheet, +was_: Bool, +used: List<&2, M.Number>, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  Bool.or(Bool.not(L.there(M.on(map), kind, number, which)), Bool.or(was_, Bool.not(M.reached(used, kind, number))))

def was_then(+there: Bool, +was_: Bool, +free: Bool, +h: F.If(there, was_)) -> F.If(there, Bool.or(was_, free)):
  F.suppose(there, Bool.or(was_, free), e => F.left(was_, free, F.use(there, was_, h, e)))

def commit_came.if(nothing: Bool, new: M.Version, now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, -goal: Bool, +kind: Nat, +number: Nat, +which: Nat,
    x: F.If(L.there(M.on(M.Sheet{now, past, future}), kind, number, which), goal), y: F.If(L.there(M.on(M.Sheet{new, past, future}), kind, number, which), goal)) ->
    F.If(L.there(M.on(M.commit.if(nothing, new, now, past, future)), kind, number, which), goal):
  match nothing new now:
    case True{} _ M.Version{_, _}:
      x
    case False{} M.Version{_, _} _:
      y

def commit_came(new: Maybe<&2, M.Version>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>, +past: List<&2, M.Version>, +future: List<&2, M.Version>,
    +was_: Bool, +kind: Nat, +number: Nat, +which: Nat, +h: F.True_(C.holds(new, things, used, kind, number, which)), +old: F.If(L.there(things, kind, number, which), was_)) ->
    F.True_(came(M.commit(new, M.Version{things, used}, past, future), was_, used, kind, number, which)):
  match new:
    case None{}:
      was_then(L.there(things, kind, number, which), was_, Bool.not(M.reached(used, kind, number)), old)
    case Some{M.Version{+more, +numbers}}:
      +there = L.there(more, kind, number, which)
      +before = L.there(things, kind, number, which)
      +free = Bool.not(M.reached(used, kind, number))
      +a = T.covered(more, numbers)
      +b = T.once(more, kind, number)
      +c = C.came(more, things, used, kind, number, which)
      +d = C.stays(used, numbers, kind, number)
      commit_came.if(M.same(M.Version{more, numbers}, M.Version{things, used}), M.Version{more, numbers}, M.Version{things, used}, past, future, Bool.or(was_, free), kind, number, which,
        was_then(before, was_, free, old),
        F.suppose(there, Bool.or(was_, free), e => F.or_one(before, free, Bool.or(was_, free),
          F.use(there, Bool.or(before, free), F.first(c, d, F.second(b, Bool.and(c, d), F.second(a, Bool.and(b, Bool.and(c, d)), h))), e),
          x => F.left(was_, free, F.use(before, was_, old, x)), y => F.right(was_, free, y))))

def step_came(map: M.Sheet, step: M.Step, +was_: Bool, +kind: Nat, +number: Nat, +which: Nat, +h: F.True_(all_fine(map, kind, number)),
    +s: F.True_(all_seen(map, was_, kind, number, which))) -> F.True_(came(M.step(map, step), was_, used_of(map), kind, number, which)):
  match map step:
    case M.Sheet{M.Version{+things, +used}, +past, +future} M.Change{+edits}:
      +here = fine([M.Version{things, used}], kind, number)
      +ok = Bool.or(Bool.not(L.there(things, kind, number, which)), was_)
      commit_came(M.change(edits, M.Version{things, used}), things, used, past, future, was_, kind, number, which,
        change_fine(edits, things, used, kind, number, which, F.first(here, Bool.and(fine(past, kind, number), fine(future, kind, number)), h)),
        F.first(ok, True{}, F.first(Bool.and(ok, True{}), Bool.and(seen(past, was_, kind, number, which), seen(future, was_, kind, number, which)), s)))
    case M.Sheet{M.Version{+things, +used}, Nil{}, +future} M.Undo{}:
      +ok = Bool.or(Bool.not(L.there(things, kind, number, which)), was_)
      was_then(L.there(things, kind, number, which), was_, Bool.not(M.reached(used, kind, number)),
        F.first(ok, True{}, F.first(Bool.and(ok, True{}), seen(future, was_, kind, number, which), s)))
    case M.Sheet{M.Version{+things, +used}, Con{M.Version{+older, _}, +past}, +future} M.Undo{}:
      +a = Bool.or(Bool.not(L.there(things, kind, number, which)), was_)
      +b = Bool.or(Bool.not(L.there(older, kind, number, which)), was_)
      +c = seen(past, was_, kind, number, which)
      +d = seen(future, was_, kind, number, which)
      was_then(L.there(older, kind, number, which), was_, Bool.not(M.reached(used, kind, number)),
        F.first(b, c, F.first(Bool.and(b, c), d, F.second(Bool.and(a, True{}), Bool.and(Bool.and(b, c), d), s))))
    case M.Sheet{M.Version{+things, +used}, +past, Nil{}} M.Redo{}:
      +ok = Bool.or(Bool.not(L.there(things, kind, number, which)), was_)
      was_then(L.there(things, kind, number, which), was_, Bool.not(M.reached(used, kind, number)),
        F.first(ok, True{}, F.first(Bool.and(ok, True{}), Bool.and(seen(past, was_, kind, number, which), True{}), s)))
    case M.Sheet{M.Version{+things, +used}, +past, Con{M.Version{+newer, _}, +future}} M.Redo{}:
      +a = Bool.or(Bool.not(L.there(things, kind, number, which)), was_)
      +b = Bool.or(Bool.not(L.there(newer, kind, number, which)), was_)
      +c = seen(past, was_, kind, number, which)
      +d = seen(future, was_, kind, number, which)
      was_then(L.there(newer, kind, number, which), was_, Bool.not(M.reached(used, kind, number)),
        F.first(b, d, F.second(c, Bool.and(b, d), F.second(Bool.and(a, True{}), Bool.and(c, Bool.and(b, d)), s))))
    case M.Sheet{M.Version{+things, +used}, +past, +future} M.Reopen{}:
      +ok = Bool.or(Bool.not(L.there(things, kind, number, which)), was_)
      was_then(L.there(things, kind, number, which), was_, Bool.not(M.reached(used, kind, number)),
        F.first(ok, True{}, F.first(Bool.and(ok, True{}), Bool.and(seen(past, was_, kind, number, which), seen(future, was_, kind, number, which)), s)))

# LAW 1

def eq_is(-a: Nat, +b: Nat, e: {a == b : Nat}) -> F.True_(Nat.is_eq(a, b)):
  %Equal.sym(Nat, a, b, e) : F.True_(Nat.is_eq(_, b))
  F.eq_refl(b)

# After one more step: `one` has the number now, and `other` had it before.
def met(+before: List<&2, M.Step>, +latest: M.Step, +kind: Nat, +number: Nat, +one: Nat, +other: Nat,
    now: F.True_(L.there(M.on(M.run(latest <> before)), kind, number, one)), +old: F.True_(L.was(before, kind, number, other)),
    so_far: F.True_(L.was(before, kind, number, one)) -> F.True_(Nat.is_eq(one, other))) -> F.True_(Nat.is_eq(one, other)):
  +was_ = L.was(before, kind, number, one)
  +reached = M.reached(used_of(M.run(before)), kind, number)
  F.or_one(was_, Bool.not(reached), Nat.is_eq(one, other),
    F.use(L.there(M.on(M.run(latest <> before)), kind, number, one), Bool.or(was_, Bool.not(reached)),
      step_came(M.run(before), latest, was_, kind, number, one, always_fine(before, kind, number), always_seen(before, kind, number, one)), now),
    x => so_far(x),
    y => Empty.absurd(F.True_(Nat.is_eq(one, other)), F.clash(reached, F.isnt(reached, y),
      F.use(L.was(before, kind, number, other), reached, always_known(before, kind, number, other), old))))

def turned(+one: Nat, +other: Nat, e: F.True_(Nat.is_eq(other, one))) -> F.True_(Nat.is_eq(one, other)):
  eq_is(one, other, Equal.sym(Nat, other, one, F.eq_true(other, one, e)))

def same_thing(history: List<&2, M.Step>, +kind: Nat, +number: Nat, +one: Nat, +other: Nat,
    +a: F.True_(L.was(history, kind, number, one)), +b: F.True_(L.was(history, kind, number, other))) -> F.True_(Nat.is_eq(one, other)):
  match history:
    case Nil{}:
      Empty.absurd(F.True_(Nat.is_eq(one, other)), F.never(a))
    case Con{+latest, +before}:
      +now = M.run(latest <> before)
      +goal = Nat.is_eq(one, other)
      +there = L.there(M.on(now), kind, number, one)
      +here = L.there(M.on(now), kind, number, other)
      F.or_one(there, L.was(before, kind, number, one), goal, a,
        +x => F.or_one(here, L.was(before, kind, number, other), goal, b,
          y => eq_is(one, other, T.only_one(M.on(now), kind, number, one, other,
            F.second(T.covered(M.on(now), used_of(now)), T.once(M.on(now), kind, number), fine_now(now, kind, number, always_fine(latest <> before, kind, number))), x, y)),
          +y => met(before, latest, kind, number, one, other, x, y, z => same_thing(before, kind, number, one, other, z, y))),
        +x => F.or_one(here, L.was(before, kind, number, other), goal, b,
          y => turned(one, other, met(before, latest, kind, number, other, one, y, x, z => same_thing(before, kind, number, other, one, z, x))),
          y => same_thing(before, kind, number, one, other, x, y)))

# LAW 2

def next_goes(map: M.Sheet, +new: List<&2, L.New>, +kind: Nat, +all: F.True_(T.covered(M.on(map), used_of(map)))) ->
    {M.on(M.step(map, M.Change{L.add(L.numbered(new, kind, M.next(map, kind)))})) ==
      List.append(&2, M.Thing, M.on(map), L.numbered(new, kind, M.next(map, kind))) : List<&2, M.Thing>}:
  match map:
    case M.Sheet{M.Version{+things, +used}, +past, +future}:
      N.next_go(things, used, past, future, new, kind, all)

def next_works(+history: List<&2, M.Step>, +new: List<&2, L.New>, +kind: Nat) ->
    {M.on(M.run(M.Change{L.add(L.offered(history, new, kind))} <> history)) ==
      List.append(&2, M.Thing, M.on(M.run(history)), L.offered(history, new, kind)) : List<&2, M.Thing>}:
  +now = M.run(history)
  next_goes(now, new, kind, F.first(T.covered(M.on(now), used_of(now)), T.once(M.on(now), kind, 0n), fine_now(now, kind, 0n, always_fine(history, kind, 0n))))
