import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T

# LAW 3, FOR EVERY HISTORY

def slide(it: Bool, +a: Nat, +t: Nat) -> F.True_(Nat.is_le(Nat.add(a, Nat.add(L.one_if(it), t)), Nat.add(Nat.add(L.one_if(it), a), t))):
  match it:
    case True{}:
      F.slide_one(a, t)
    case False{}:
      F.le_refl(Nat.add(a, t))

# How often a thing is there, after each kind of edit.

def set_times(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +state: Nat, +kind: Nat, +number: Nat, +which: Nat) ->
    {L.times(things, kind, number, which) == L.times(M.set(things, k, n, state), kind, number, which) : Nat}:
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+l, +m, +w, _}, +rest}:
      Equal.cong(Nat, Nat, t => Nat.add(L.one_if(Bool.and(M.is_it(l, m, kind, number), Nat.is_eq(w, which))), t),
        L.times(rest, kind, number, which), L.times(M.set(rest, k, n, state), kind, number, which), set_times(rest, k, n, state, kind, number, which))

def left_times.if(it: Bool, thing: M.Thing, +rest: List<&2, M.Thing>, +fewer: List<&2, M.Thing>, +kind: Nat, +number: Nat, +which: Nat,
    h: F.True_(Nat.is_le(L.times(fewer, kind, number, which), L.times(rest, kind, number, which)))) ->
    F.True_(Nat.is_le(L.times(M.without.if(it, thing, fewer), kind, number, which), L.times(thing <> rest, kind, number, which))):
  match it thing:
    case True{} M.Thing{+k, +n, +w, _}:
      +one = L.one_if(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which)))
      F.le_trans(L.times(fewer, kind, number, which), L.times(rest, kind, number, which), Nat.add(one, L.times(rest, kind, number, which)),
        h, F.more_le(one, L.times(rest, kind, number, which)))
    case False{} M.Thing{+k, +n, +w, _}:
      F.add_le(L.one_if(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which))), L.times(fewer, kind, number, which), L.times(rest, kind, number, which), h)

def left_times(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +kind: Nat, +number: Nat, +which: Nat) ->
    F.True_(Nat.is_le(L.times(M.without(things, k, n), kind, number, which), L.times(things, kind, number, which))):
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+l, +m, +w, +s}, +rest}:
      left_times.if(M.is_it(l, m, k, n), M.Thing{l, m, w, s}, rest, M.without(rest, k, n), kind, number, which, left_times(rest, k, n, kind, number, which))

def new_times.if(here: Bool, it: Bool, -more: Nat, -rest: Nat, h: F.True_(Nat.is_le(more, Nat.add(L.one_if(it), rest)))) ->
    F.True_(Nat.is_le(Nat.add(L.one_if(here), more), Nat.add(L.one_if(it), Nat.add(L.one_if(here), rest)))):
  match here it:
    case True{} True{}:
      h
    case True{} False{}:
      h
    case False{} True{}:
      h
    case False{} False{}:
      h

def new_times(things: List<&2, M.Thing>, +k: Nat, +n: Nat, +w: Nat, +s: Nat, +kind: Nat, +number: Nat, +which: Nat) ->
    F.True_(Nat.is_le(L.times(T.with(things, M.Thing{k, n, w, s}), kind, number, which),
      Nat.add(L.one_if(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which))), L.times(things, kind, number, which)))):
  match things:
    case Nil{}:
      F.le_refl(Nat.add(L.one_if(Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which))), 0n))
    case Con{M.Thing{+l, +m, +v, _}, +rest}:
      new_times.if(Bool.and(M.is_it(l, m, kind, number), Nat.is_eq(v, which)), Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which)),
        L.times(T.with(rest, M.Thing{k, n, w, s}), kind, number, which), L.times(rest, kind, number, which), new_times(rest, k, n, w, s, kind, number, which))

# Through a change: how often a thing is there, and how often the rest of the change still asks for
# it, is never more than `bound`.
def room(map: Maybe<&2, M.Version>, more: Nat, bound: Nat, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  match map:
    case None{}:
      True{}
    case Some{M.Version{things, _}}:
      Nat.is_le(Nat.add(more, L.times(things, kind, number, which)), bound)

def only_if_room(ok: Bool, map: M.Version, -more: Nat, -bound: Nat, -kind: Nat, -number: Nat, -which: Nat,
    h: F.True_(room(Some{map}, more, bound, kind, number, which))) -> F.True_(room(M.only_if(ok, map), more, bound, kind, number, which)):
  match ok:
    case True{}:
      h
    case False{}:
      {==}

def one_room(edit: M.Edit, map: M.Version, +claims: List<&2, M.Number>, +before: List<&2, M.Number>, +rest: List<&2, M.Edit>, +bound: Nat,
    +kind: Nat, +number: Nat, +which: Nat, h: F.True_(room(Some{map}, L.asked.in(edit <> rest, kind, number, which), bound, kind, number, which))) ->
    F.True_(room(M.one(edit, map, claims, before), L.asked.in(rest, kind, number, which), bound, kind, number, which)):
  match edit map:
    case M.Add{+k, +n, +w, +s} M.Version{+things, +used}:
      +more = L.asked.in(rest, kind, number, which)
      +it = Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which))
      +there = L.times(things, kind, number, which)
      only_if_room(Bool.and(Bool.not(M.has(things, k, n)), Bool.and(Bool.not(M.reached(before, k, n)), Bool.not(M.claimed(claims, k, n)))),
        M.Version{T.with(things, M.Thing{k, n, w, s}), M.Number{k, n} <> used}, more, bound, kind, number, which,
        F.le_trans(Nat.add(more, L.times(T.with(things, M.Thing{k, n, w, s}), kind, number, which)), Nat.add(Nat.add(L.one_if(it), more), there), bound,
          F.le_trans(Nat.add(more, L.times(T.with(things, M.Thing{k, n, w, s}), kind, number, which)), Nat.add(more, Nat.add(L.one_if(it), there)),
            Nat.add(Nat.add(L.one_if(it), more), there),
            F.add_le(more, L.times(T.with(things, M.Thing{k, n, w, s}), kind, number, which), Nat.add(L.one_if(it), there), new_times(things, k, n, w, s, kind, number, which)),
            slide(it, more, there)), h))
    case M.Set{+k, +n, +s} M.Version{+things, +used}:
      only_if_room(M.has(things, k, n), M.Version{M.set(things, k, n, s), used}, L.asked.in(rest, kind, number, which), bound, kind, number, which,
        %set_times(things, k, n, s, kind, number, which) : F.True_(Nat.is_le(Nat.add(L.asked.in(rest, kind, number, which), _), bound))
        h)
    case M.Remove{+k, +n} M.Version{+things, +used}:
      +more = L.asked.in(rest, kind, number, which)
      only_if_room(M.has(things, k, n), M.Version{M.without(things, k, n), used}, more, bound, kind, number, which,
        F.le_trans(Nat.add(more, L.times(M.without(things, k, n), kind, number, which)), Nat.add(more, L.times(things, kind, number, which)), bound,
          F.add_le(more, L.times(M.without(things, k, n), kind, number, which), L.times(things, kind, number, which), left_times(things, k, n, kind, number, which)), h))

def all_room(edits: List<&2, M.Edit>, map: Maybe<&2, M.Version>, +claims: List<&2, M.Number>, +before: List<&2, M.Number>, +bound: Nat,
    +kind: Nat, +number: Nat, +which: Nat, h: F.True_(room(map, L.asked.in(edits, kind, number, which), bound, kind, number, which))) ->
    F.True_(room(M.all_of(edits, map, claims, before), 0n, bound, kind, number, which)):
  match edits map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{_}:
      h
    case Con{+edit, +rest} Some{+map}:
      all_room(rest, M.one(edit, map, claims, before), M.claim(edit, claims), before, bound, kind, number, which,
        one_room(edit, map, claims, before, rest, bound, kind, number, which, h))

# The same for the map now, and for all that Undo and Redo keep.
def each(versions: List<&2, M.Version>, +bound: Nat, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  match versions:
    case Nil{}:
      True{}
    case Con{M.Version{things, _}, rest}:
      Bool.and(Nat.is_le(L.times(things, kind, number, which), bound), each(rest, bound, kind, number, which))

def all_each(map: M.Sheet, +bound: Nat, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  match map:
    case M.Sheet{now, past, future}:
      Bool.and(each([now], bound, kind, number, which), Bool.and(each(past, bound, kind, number, which), each(future, bound, kind, number, which)))

def each_more(versions: List<&2, M.Version>, +bound: Nat, +more: Nat, +kind: Nat, +number: Nat, +which: Nat, +le: F.True_(Nat.is_le(bound, more)),
    +h: F.True_(each(versions, bound, kind, number, which))) -> F.True_(each(versions, more, kind, number, which)):
  match versions:
    case Nil{}:
      {==}
    case Con{M.Version{+things, _}, +rest}:
      +t = L.times(things, kind, number, which)
      F.both(Nat.is_le(t, more), each(rest, more, kind, number, which),
        F.le_trans(t, bound, more, F.first(Nat.is_le(t, bound), each(rest, bound, kind, number, which), h), le),
        each_more(rest, bound, more, kind, number, which, le, F.second(Nat.is_le(t, bound), each(rest, bound, kind, number, which), h)))

def each_taken(versions: List<&2, M.Version>, n: Nat, +bound: Nat, +kind: Nat, +number: Nat, +which: Nat,
    +h: F.True_(each(versions, bound, kind, number, which))) -> F.True_(each(List.take(&2, M.Version, versions, n), bound, kind, number, which)):
  match versions n:
    case Nil{} 0n:
      {==}
    case Nil{} 1n+_:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{M.Version{+things, _}, +rest} 1n+n:
      +t = L.times(things, kind, number, which)
      F.both(Nat.is_le(t, bound), each(List.take(&2, M.Version, rest, n), bound, kind, number, which),
        F.first(Nat.is_le(t, bound), each(rest, bound, kind, number, which), h),
        each_taken(rest, n, bound, kind, number, which, F.second(Nat.is_le(t, bound), each(rest, bound, kind, number, which), h)))

def commit_each.if(nothing: Bool, new: M.Version, now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, +bound: Nat,
    +kind: Nat, +number: Nat, +which: Nat, +h: F.True_(all_each(M.Sheet{now, past, future}, bound, kind, number, which)),
    r: F.True_(room(Some{new}, 0n, bound, kind, number, which))) ->
    F.True_(all_each(M.commit.if(nothing, new, now, past, future), bound, kind, number, which)):
  match nothing new now:
    case True{} _ _:
      h
    case False{} M.Version{+things, +used} M.Version{+old, +numbers}:
      +ok = Nat.is_le(L.times(old, kind, number, which), bound)
      +pasts = each(past, bound, kind, number, which)
      +futures = each(future, bound, kind, number, which)
      F.three(each([M.Version{things, used}], bound, kind, number, which),
        each(List.take(&2, M.Version, M.Version{old, numbers} <> past, M.limit()), bound, kind, number, which), True{},
        F.and_true(Nat.is_le(L.times(things, kind, number, which), bound), r),
        each_taken(M.Version{old, numbers} <> past, M.limit(), bound, kind, number, which,
          F.both(ok, pasts, F.first(ok, True{}, F.first(Bool.and(ok, True{}), Bool.and(pasts, futures), h)),
            F.first(pasts, futures, F.second(Bool.and(ok, True{}), Bool.and(pasts, futures), h)))), {==})

def commit_each(new: Maybe<&2, M.Version>, +now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, +bound: Nat,
    +kind: Nat, +number: Nat, +which: Nat, +h: F.True_(all_each(M.Sheet{now, past, future}, bound, kind, number, which)),
    r: F.True_(room(new, 0n, bound, kind, number, which))) -> F.True_(all_each(M.commit(new, now, past, future), bound, kind, number, which)):
  match new:
    case None{}:
      h
    case Some{+new}:
      commit_each.if(M.same(new, now), new, now, past, future, bound, kind, number, which, h, r)

def all_each_more(+now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, +bound: Nat, +more: Nat, +kind: Nat, +number: Nat, +which: Nat,
    +le: F.True_(Nat.is_le(bound, more)), +h: F.True_(all_each(M.Sheet{now, past, future}, bound, kind, number, which))) ->
    F.True_(all_each(M.Sheet{now, past, future}, more, kind, number, which)):
  +a = each([now], bound, kind, number, which)
  +b = each(past, bound, kind, number, which)
  +c = each(future, bound, kind, number, which)
  F.three(each([now], more, kind, number, which), each(past, more, kind, number, which), each(future, more, kind, number, which),
    each_more([now], bound, more, kind, number, which, le, F.first(a, Bool.and(b, c), h)),
    each_more(past, bound, more, kind, number, which, le, F.first(b, c, F.second(a, Bool.and(b, c), h))),
    each_more(future, bound, more, kind, number, which, le, F.second(b, c, F.second(a, Bool.and(b, c), h))))

def step_each(map: M.Sheet, step: M.Step, +history: List<&2, M.Step>, +kind: Nat, +number: Nat, +which: Nat,
    +h: F.True_(all_each(map, L.asked(history, kind, number, which), kind, number, which))) ->
    F.True_(all_each(M.step(map, step), L.asked(step <> history, kind, number, which), kind, number, which)):
  match map step:
    case M.Sheet{M.Version{+things, +used}, +past, +future} M.Change{+edits}:
      +bound = L.asked(history, kind, number, which)
      +more = L.asked.in(edits, kind, number, which)
      +there = L.times(things, kind, number, which)
      +rest = Bool.and(each(past, bound, kind, number, which), each(future, bound, kind, number, which))
      commit_each(M.change(edits, M.Version{things, used}), M.Version{things, used}, past, future, Nat.add(more, bound), kind, number, which,
        all_each_more(M.Version{things, used}, past, future, bound, Nat.add(more, bound), kind, number, which, F.more_le(more, bound), h),
        all_room(edits, Some{M.Version{things, used}}, Nil{}, used, Nat.add(more, bound), kind, number, which,
          F.add_le(more, there, bound, F.first(Nat.is_le(there, bound), True{}, F.first(Bool.and(Nat.is_le(there, bound), True{}), rest, h)))))
    case M.Sheet{M.Version{_, _}, Nil{}, _} M.Undo{}:
      h
    case M.Sheet{M.Version{+things, +used}, Con{M.Version{+older, _}, +past}, +future} M.Undo{}:
      +bound = L.asked(history, kind, number, which)
      +a = Nat.is_le(L.times(things, kind, number, which), bound)
      +b = Nat.is_le(L.times(older, kind, number, which), bound)
      +c = each(past, bound, kind, number, which)
      +d = each(future, bound, kind, number, which)
      F.three(Bool.and(b, True{}), c, Bool.and(a, d), F.and_true(b, F.first(b, c, F.first(Bool.and(b, c), d, F.second(Bool.and(a, True{}), Bool.and(Bool.and(b, c), d), h)))),
        F.second(b, c, F.first(Bool.and(b, c), d, F.second(Bool.and(a, True{}), Bool.and(Bool.and(b, c), d), h))),
        F.both(a, d, F.first(a, True{}, F.first(Bool.and(a, True{}), Bool.and(Bool.and(b, c), d), h)),
          F.second(Bool.and(b, c), d, F.second(Bool.and(a, True{}), Bool.and(Bool.and(b, c), d), h))))
    case M.Sheet{M.Version{_, _}, _, Nil{}} M.Redo{}:
      h
    case M.Sheet{M.Version{+things, +used}, +past, Con{M.Version{+newer, _}, +future}} M.Redo{}:
      +bound = L.asked(history, kind, number, which)
      +a = Nat.is_le(L.times(things, kind, number, which), bound)
      +b = Nat.is_le(L.times(newer, kind, number, which), bound)
      +c = each(past, bound, kind, number, which)
      +d = each(future, bound, kind, number, which)
      F.three(Bool.and(b, True{}), Bool.and(a, c), d, F.and_true(b, F.first(b, d, F.second(c, Bool.and(b, d), F.second(Bool.and(a, True{}), Bool.and(c, Bool.and(b, d)), h)))),
        F.both(a, c, F.first(a, True{}, F.first(Bool.and(a, True{}), Bool.and(c, Bool.and(b, d)), h)),
          F.first(c, Bool.and(b, d), F.second(Bool.and(a, True{}), Bool.and(c, Bool.and(b, d)), h))),
        F.second(b, d, F.second(c, Bool.and(b, d), F.second(Bool.and(a, True{}), Bool.and(c, Bool.and(b, d)), h))))
    case M.Sheet{M.Version{+things, _}, +past, +future} M.Reopen{}:
      +bound = L.asked(history, kind, number, which)
      +ok = Nat.is_le(L.times(things, kind, number, which), bound)
      F.three(Bool.and(ok, True{}), True{}, True{},
        F.first(Bool.and(ok, True{}), Bool.and(each(past, bound, kind, number, which), each(future, bound, kind, number, which)), h), {==}, {==})

def history_each(history: List<&2, M.Step>, +kind: Nat, +number: Nat, +which: Nat) ->
    F.True_(all_each(M.run(history), L.asked(history, kind, number, which), kind, number, which)):
  match history:
    case Nil{}:
      {==}
    case Con{+latest, +before}:
      step_each(M.run(before), latest, before, kind, number, which, history_each(before, kind, number, which))

def now_each(map: M.Sheet, +bound: Nat, +kind: Nat, +number: Nat, +which: Nat, h: F.True_(all_each(map, bound, kind, number, which))) ->
    F.True_(Nat.is_le(L.times(M.on(map), kind, number, which), bound)):
  match map:
    case M.Sheet{M.Version{+things, _}, +past, +future}:
      +ok = Nat.is_le(L.times(things, kind, number, which), bound)
      F.first(ok, True{}, F.first(Bool.and(ok, True{}), Bool.and(each(past, bound, kind, number, which), each(future, bound, kind, number, which)), h))

# In the law's own words.
def keeps_its_number(+history: List<&2, M.Step>, +kind: Nat, +number: Nat, +which: Nat) ->
    {Nat.is_le(L.times(M.on(M.run(history)), kind, number, which), L.asked(history, kind, number, which)) == True{} : Bool}:
  now_each(M.run(history), L.asked(history, kind, number, which), kind, number, which, history_each(history, kind, number, which))
