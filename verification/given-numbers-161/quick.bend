import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T
import ./next.bend as N
import ./files.bend as W

# A quicker way to run the model, for answers.bend, with a proof that it gives the same answers. In
# the model each Undo and Redo puts two lists of used numbers together, so that they get twice as
# long, and then Bend can't run a long history. Here the numbers that a higher one stands for are
# left out after each step.

def tidy.if(known: Bool, k: Nat, n: Nat, kept: List<&2, M.Number>) -> List<&2, M.Number>:
  match known:
    case True{}:
      kept
    case False{}:
      M.Number{k, n} <> kept

def tidy(used: List<&2, M.Number>, +kept: List<&2, M.Number>) -> List<&2, M.Number>:
  match used:
    case Nil{}:
      kept
    case Con{M.Number{+k, +n}, rest}:
      tidy(rest, tidy.if(M.reached(kept, k, n), k, n, kept))

def tidied(map: M.Sheet) -> M.Sheet:
  match map:
    case M.Sheet{M.Version{things, used}, past, future}:
      M.Sheet{M.Version{things, tidy(used, Nil{})}, past, future}

def step(map: M.Sheet, step: M.Step) -> M.Sheet:
  tidied(M.step(map, step))

def run(history: List<&2, M.Step>) -> M.Sheet:
  match history:
    case Nil{}:
      M.run(Nil{})
    case Con{latest, before}:
      step(run(before), latest)

# TWO LISTS OF USED NUMBERS that stand for the same

def within(numbers: List<&2, M.Number>, +used: List<&2, M.Number>) -> Bool:
  match numbers:
    case Nil{}:
      True{}
    case Con{M.Number{k, n}, rest}:
      Bool.and(M.reached(used, k, n), within(rest, used))

def lower(used: List<&2, M.Number>, +kind: Nat, +n: Nat, +number: Nat, +le: F.True_(Nat.is_le(number, n)), r: F.True_(M.reached(used, kind, n))) ->
    F.True_(M.reached(used, kind, number)):
  match used:
    case Nil{}:
      r
    case Con{M.Number{+k, +m}, +rest}:
      +same = Nat.is_eq(k, kind)
      +now = Bool.and(same, Nat.is_le(number, m))
      F.or_one(Bool.and(same, Nat.is_le(n, m)), M.reached(rest, kind, n), Bool.or(now, M.reached(rest, kind, number)), r,
        +e => F.left(now, M.reached(rest, kind, number), F.both(same, Nat.is_le(number, m), F.first(same, Nat.is_le(n, m), e),
          F.le_trans(number, n, m, le, F.second(same, Nat.is_le(n, m), e)))),
        e => F.right(now, M.reached(rest, kind, number), lower(rest, kind, n, number, le, e)))

def within_reached(numbers: List<&2, M.Number>, +used: List<&2, M.Number>, +kind: Nat, +number: Nat, +h: F.True_(within(numbers, used)),
    r: F.True_(M.reached(numbers, kind, number))) -> F.True_(M.reached(used, kind, number)):
  match numbers:
    case Nil{}:
      Empty.absurd(F.True_(M.reached(used, kind, number)), F.never(r))
    case Con{M.Number{+k, +n}, +rest}:
      F.or_one(Bool.and(Nat.is_eq(k, kind), Nat.is_le(number, n)), M.reached(rest, kind, number), M.reached(used, kind, number), r,
        +e => lower(used, kind, n, number, F.second(Nat.is_eq(k, kind), Nat.is_le(number, n), e),
          {%F.eq_true(k, kind, F.first(Nat.is_eq(k, kind), Nat.is_le(number, n), e)) : F.True_(M.reached(used, _, n)); F.first(M.reached(used, k, n), within(rest, used), h) :
            F.True_(M.reached(used, kind, n))}),
        e => within_reached(rest, used, kind, number, F.second(M.reached(used, k, n), within(rest, used), h), e))

# What is within one list is within any list that has that one within it.
def through(numbers: List<&2, M.Number>, +used: List<&2, M.Number>, +more: List<&2, M.Number>, +a: F.True_(within(numbers, used)), +b: F.True_(within(used, more))) ->
    F.True_(within(numbers, more)):
  match numbers:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      F.both(M.reached(more, k, n), within(rest, more), within_reached(used, more, k, n, b, F.first(M.reached(used, k, n), within(rest, used), a)),
        through(rest, used, more, F.second(M.reached(used, k, n), within(rest, used), a), b))

def within_more(numbers: List<&2, M.Number>, +since: List<&2, M.Number>, +used: List<&2, M.Number>, +h: F.True_(within(numbers, used))) ->
    F.True_(within(numbers, List.append(&2, M.Number, since, used))):
  match numbers:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      F.both(M.reached(List.append(&2, M.Number, since, used), k, n), within(rest, List.append(&2, M.Number, since, used)),
        T.reached_more(since, used, k, n, F.first(M.reached(used, k, n), within(rest, used), h)),
        within_more(rest, since, used, F.second(M.reached(used, k, n), within(rest, used), h)))

def within_since(numbers: List<&2, M.Number>, +since: List<&2, M.Number>, +used: List<&2, M.Number>, +h: F.True_(within(numbers, since))) ->
    F.True_(within(numbers, List.append(&2, M.Number, since, used))):
  match numbers:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      F.both(M.reached(List.append(&2, M.Number, since, used), k, n), within(rest, List.append(&2, M.Number, since, used)),
        T.reached_since(since, used, k, n, F.first(M.reached(since, k, n), within(rest, since), h)),
        within_since(rest, since, used, F.second(M.reached(since, k, n), within(rest, since), h)))

def within_both(numbers: List<&2, M.Number>, +others: List<&2, M.Number>, +used: List<&2, M.Number>, +a: F.True_(within(numbers, used)), +b: F.True_(within(others, used))) ->
    F.True_(within(List.append(&2, M.Number, numbers, others), used)):
  match numbers:
    case Nil{}:
      b
    case Con{M.Number{+k, +n}, +rest}:
      F.both(M.reached(used, k, n), within(List.append(&2, M.Number, rest, others), used), F.first(M.reached(used, k, n), within(rest, used), a),
        within_both(rest, others, used, F.second(M.reached(used, k, n), within(rest, used), a), b))

# Two parts put together stay within the same two parts.
def within_parts(+s: List<&2, M.Number>, +u: List<&2, M.Number>, +t: List<&2, M.Number>, +v: List<&2, M.Number>, +a: F.True_(within(s, t)), +b: F.True_(within(u, v))) ->
    F.True_(within(List.append(&2, M.Number, s, u), List.append(&2, M.Number, t, v))):
  within_both(s, u, List.append(&2, M.Number, t, v), within_since(s, t, v, a), within_more(u, t, v, b))

def itself(used: List<&2, M.Number>) -> F.True_(within(used, used)):
  match used:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      F.both(M.reached(M.Number{k, n} <> rest, k, n), within(rest, M.Number{k, n} <> rest), T.reached_itself(rest, k, n), within_more(rest, [M.Number{k, n}], rest, itself(rest)))

# Tidying leaves out nothing that counts, and adds nothing.

def tidy_low.if(known: Bool, +k: Nat, +n: Nat, +kept: List<&2, M.Number>, +goal: List<&2, M.Number>, +a: F.True_(within(kept, goal)), +here: F.True_(M.reached(goal, k, n))) ->
    F.True_(within(tidy.if(known, k, n, kept), goal)):
  match known:
    case True{}:
      a
    case False{}:
      F.both(M.reached(goal, k, n), within(kept, goal), here, a)

def tidy_low(used: List<&2, M.Number>, +kept: List<&2, M.Number>, +goal: List<&2, M.Number>, +a: F.True_(within(kept, goal)), +b: F.True_(within(used, goal))) ->
    F.True_(within(tidy(used, kept), goal)):
  match used:
    case Nil{}:
      a
    case Con{M.Number{+k, +n}, +rest}:
      tidy_low(rest, tidy.if(M.reached(kept, k, n), k, n, kept), goal,
        tidy_low.if(M.reached(kept, k, n), k, n, kept, goal, a, F.first(M.reached(goal, k, n), within(rest, goal), b)), F.second(M.reached(goal, k, n), within(rest, goal), b))

def tidy_keeps.if(known: Bool, +k: Nat, +n: Nat, +kept: List<&2, M.Number>, +kind: Nat, +number: Nat, r: F.True_(M.reached(kept, kind, number))) ->
    F.True_(M.reached(tidy.if(known, k, n, kept), kind, number)):
  match known:
    case True{}:
      r
    case False{}:
      F.right(Bool.and(Nat.is_eq(k, kind), Nat.is_le(number, n)), M.reached(kept, kind, number), r)

def tidy_keeps(used: List<&2, M.Number>, +kept: List<&2, M.Number>, +kind: Nat, +number: Nat, r: F.True_(M.reached(kept, kind, number))) ->
    F.True_(M.reached(tidy(used, kept), kind, number)):
  match used:
    case Nil{}:
      r
    case Con{M.Number{+k, +n}, +rest}:
      tidy_keeps(rest, tidy.if(M.reached(kept, k, n), k, n, kept), kind, number, tidy_keeps.if(M.reached(kept, k, n), k, n, kept, kind, number, r))

def tidy_has(known: Bool, +k: Nat, +n: Nat, +kept: List<&2, M.Number>, said: {M.reached(kept, k, n) == known : Bool}) ->
    F.True_(M.reached(tidy.if(known, k, n, kept), k, n)):
  match known:
    case True{}:
      said
    case False{}:
      T.reached_itself(kept, k, n)

def tidy_high(used: List<&2, M.Number>, +kept: List<&2, M.Number>) -> F.True_(within(used, tidy(used, kept))):
  match used:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      +now = tidy.if(M.reached(kept, k, n), k, n, kept)
      F.both(M.reached(tidy(rest, now), k, n), within(rest, tidy(rest, now)), tidy_keeps(rest, now, k, n, tidy_has(M.reached(kept, k, n), k, n, kept, {==})), tidy_high(rest, now))

# TWO MAPS that are the same but for that

def alike(a: M.Version, b: M.Version) -> Bool:
  match a b:
    case M.Version{things, +used} M.Version{others, +numbers}:
      Bool.and(M.same_things(things, others), Bool.and(within(used, numbers), within(numbers, used)))

def all_alike(a: List<&2, M.Version>, b: List<&2, M.Version>) -> Bool:
  match a b:
    case Nil{} Nil{}:
      True{}
    case Con{x, a} Con{y, b}:
      Bool.and(alike(x, y), all_alike(a, b))
    case _ _:
      False{}

def like(a: M.Sheet, b: M.Sheet) -> Bool:
  match a b:
    case M.Sheet{now, past, future} M.Sheet{other, before, after}:
      Bool.and(alike(now, other), Bool.and(all_alike(past, before), all_alike(future, after)))

def same_itself(things: List<&2, M.Thing>) -> F.True_(M.same_things(things, things)):
  match things:
    case Nil{}:
      {==}
    case Con{M.Thing{+k, +n, +w, +s}, +rest}:
      +rest_ = M.same_things(rest, rest)
      F.both(M.is_it(k, n, k, n), Bool.and(Bool.and(Nat.is_eq(w, w), Nat.is_eq(s, s)), rest_), W.is_itself(k, n),
        F.both(Bool.and(Nat.is_eq(w, w), Nat.is_eq(s, s)), rest_, F.both(Nat.is_eq(w, w), Nat.is_eq(s, s), F.eq_refl(w), F.eq_refl(s)), same_itself(rest)))

# A map and the tidied one, when it was like another one already.
def tidied_like(a: M.Sheet, b: M.Sheet, +h: F.True_(like(a, b))) -> F.True_(like(tidied(a), b)):
  match a b:
    case M.Sheet{M.Version{+things, +used}, +past, +future} M.Sheet{M.Version{+others, +numbers}, +before, +after}:
      +t = M.same_things(things, others)
      +x = within(used, numbers)
      +y = within(numbers, used)
      +rest = Bool.and(all_alike(past, before), all_alike(future, after))
      +more = tidy(used, Nil{})
      +here = {F.first(Bool.and(t, Bool.and(x, y)), rest, h) : F.True_(Bool.and(t, Bool.and(x, y)))}
      F.both(Bool.and(t, Bool.and(within(more, numbers), within(numbers, more))), rest,
        F.three(t, within(more, numbers), within(numbers, more), F.first(t, Bool.and(x, y), here),
          tidy_low(used, Nil{}, numbers, {==}, F.first(x, y, F.second(t, Bool.and(x, y), here))),
          through(numbers, used, more, F.second(x, y, F.second(t, Bool.and(x, y), here)), tidy_high(used, Nil{}))),
        F.second(Bool.and(t, Bool.and(x, y)), rest, h))

# THROUGH A CHANGE, both go the same way.

def maybe_alike(a: Maybe<&2, M.Version>, b: Maybe<&2, M.Version>) -> Bool:
  match a b:
    case None{} None{}:
      True{}
    case Some{x} Some{y}:
      alike(x, y)
    case _ _:
      False{}

def one_or_none(ok: Bool, +a: M.Version, +b: M.Version, h: F.True_(alike(a, b))) -> F.True_(maybe_alike(M.only_if(ok, a), M.only_if(ok, b))):
  match ok:
    case True{}:
      h
    case False{}:
      {==}

def both_ways(a: Bool, b: Bool, x: F.True_(a) -> F.True_(b), y: F.True_(b) -> F.True_(a)) -> {a == b : Bool}:
  match a b:
    case True{} True{}:
      {==}
    case False{} False{}:
      {==}
    case True{} False{}:
      Empty.absurd({True{} == False{} : Bool}, F.never(x({==})))
    case False{} True{}:
      Empty.absurd({False{} == True{} : Bool}, F.never(y({==})))

def same_reached(+a: List<&2, M.Number>, +b: List<&2, M.Number>, +kind: Nat, +number: Nat, +x: F.True_(within(a, b)), +y: F.True_(within(b, a))) ->
    {M.reached(a, kind, number) == M.reached(b, kind, number) : Bool}:
  both_ways(M.reached(a, kind, number), M.reached(b, kind, number), r => within_reached(a, b, kind, number, x, r), r => within_reached(b, a, kind, number, y, r))

# The same things, and one more number in both lists.
def with_number(+things: List<&2, M.Thing>, +k: Nat, +n: Nat, +used: List<&2, M.Number>, +numbers: List<&2, M.Number>, +x: F.True_(within(used, numbers)), +y: F.True_(within(numbers, used))) ->
    F.True_(alike(M.Version{things, M.Number{k, n} <> used}, M.Version{things, M.Number{k, n} <> numbers})):
  +a = {M.Number{k, n} <> used : List<&2, M.Number>}
  +b = {M.Number{k, n} <> numbers : List<&2, M.Number>}
  F.three(M.same_things(things, things), within(a, b), within(b, a), same_itself(things),
    within_parts([M.Number{k, n}], used, [M.Number{k, n}], numbers, itself([M.Number{k, n}]), x),
    within_parts([M.Number{k, n}], numbers, [M.Number{k, n}], used, itself([M.Number{k, n}]), y))

def one_alike(edit: M.Edit, +things: List<&2, M.Thing>, +used: List<&2, M.Number>, +numbers: List<&2, M.Number>, +claims: List<&2, M.Number>,
    +before: List<&2, M.Number>, +other: List<&2, M.Number>, +x: F.True_(within(used, numbers)), +y: F.True_(within(numbers, used)),
    +p: F.True_(within(before, other)), +q: F.True_(within(other, before))) ->
    F.True_(maybe_alike(M.one(edit, M.Version{things, used}, claims, before), M.one(edit, M.Version{things, numbers}, claims, other))):
  match edit:
    case M.Add{+k, +n, +w, +s}:
      +new = T.with(things, M.Thing{k, n, w, s})
      %same_reached(before, other, k, n, p, q) :
        F.True_(maybe_alike(M.one(M.Add{k, n, w, s}, M.Version{things, used}, claims, before),
          M.only_if(Bool.and(Bool.not(M.has(things, k, n)), Bool.and(Bool.not(_), Bool.not(M.claimed(claims, k, n)))), M.Version{new, M.Number{k, n} <> numbers})))
      one_or_none(Bool.and(Bool.not(M.has(things, k, n)), Bool.and(Bool.not(M.reached(before, k, n)), Bool.not(M.claimed(claims, k, n)))),
        M.Version{new, M.Number{k, n} <> used}, M.Version{new, M.Number{k, n} <> numbers}, with_number(new, k, n, used, numbers, x, y))
    case M.Set{+k, +n, +s}:
      +new = M.set(things, k, n, s)
      one_or_none(M.has(things, k, n), M.Version{new, used}, M.Version{new, numbers}, F.three(M.same_things(new, new), within(used, numbers), within(numbers, used), same_itself(new), x, y))
    case M.Remove{+k, +n}:
      +new = M.without(things, k, n)
      one_or_none(M.has(things, k, n), M.Version{new, used}, M.Version{new, numbers}, F.three(M.same_things(new, new), within(used, numbers), within(numbers, used), same_itself(new), x, y))

def all_of_alike(edits: List<&2, M.Edit>, a: Maybe<&2, M.Version>, b: Maybe<&2, M.Version>, +claims: List<&2, M.Number>,
    +before: List<&2, M.Number>, +other: List<&2, M.Number>, +p: F.True_(within(before, other)), +q: F.True_(within(other, before)), +h: F.True_(maybe_alike(a, b))) ->
    F.True_(maybe_alike(M.all_of(edits, a, claims, before), M.all_of(edits, b, claims, other))):
  match edits a b:
    case Nil{} None{} None{}:
      {==}
    case Con{_, _} None{} None{}:
      {==}
    case +edits None{} Some{+v}:
      Empty.absurd(F.True_(maybe_alike(M.all_of(edits, None{}, claims, before), M.all_of(edits, Some{v}, claims, other))), F.never(h))
    case +edits Some{+v} None{}:
      Empty.absurd(F.True_(maybe_alike(M.all_of(edits, Some{v}, claims, before), M.all_of(edits, None{}, claims, other))), F.never(h))
    case Nil{} Some{_} Some{_}:
      h
    case Con{+edit, +rest} Some{M.Version{+things, +used}} Some{M.Version{+others, +numbers}}:
      +t = M.same_things(things, others)
      +x = within(used, numbers)
      +y = within(numbers, used)
      %T.same_true(things, others, F.first(t, Bool.and(x, y), h)) :
        F.True_(maybe_alike(M.all_of(rest, M.one(edit, M.Version{things, used}, claims, before), M.claim(edit, claims), before),
          M.all_of(rest, M.one(edit, M.Version{_, numbers}, claims, other), M.claim(edit, claims), other)))
      all_of_alike(rest, M.one(edit, M.Version{things, used}, claims, before), M.one(edit, M.Version{things, numbers}, claims, other), M.claim(edit, claims), before, other, p, q,
        one_alike(edit, things, used, numbers, claims, before, other, F.first(x, y, F.second(t, Bool.and(x, y), h)), F.second(x, y, F.second(t, Bool.and(x, y), h)), p, q))

# WHETHER THE CHANGE IS NONE. The model compares the two lists of used numbers for that. They differ
# exactly when the change gave out a number, however long they are.

def count(numbers: List<&2, M.Number>) -> Nat:
  match numbers:
    case Nil{}:
      0n
    case Con{_, rest}:
      1n+count(rest)

def same_count(a: List<&2, M.Number>, b: List<&2, M.Number>, +h: F.True_(M.same_numbers(a, b))) -> {count(a) == count(b) : Nat}:
  match a b:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{+y, +ys}:
      Empty.absurd({0n == 1n+count(ys) : Nat}, F.never(h))
    case Con{M.Number{+k, +n}, +xs} Nil{}:
      Empty.absurd({1n+count(xs) == 0n : Nat}, F.never(h))
    case Con{M.Number{+k, +n}, +xs} Con{M.Number{+l, +m}, +ys}:
      Equal.cong(Nat, Nat, c => 1n+c, count(xs), count(ys), same_count(xs, ys, F.second(M.is_it(k, n, l, m), M.same_numbers(xs, ys), h)))

# With `more`, the list is longer than it was. Without, it is the same.
def grew(more: Bool, +now: List<&2, M.Number>, +was: List<&2, M.Number>) -> Bool:
  match more:
    case True{}:
      Nat.is_le(1n+count(was), count(now))
    case False{}:
      M.same_numbers(now, was)

def grew_one(more: Bool, +k: Nat, +n: Nat, +now: List<&2, M.Number>, +was: List<&2, M.Number>, +h: F.True_(grew(more, now, was))) ->
    F.True_(grew(True{}, M.Number{k, n} <> now, was)):
  match more:
    case True{}:
      F.le_trans(1n+count(was), count(now), 1n+count(now), h, F.le_up(count(now)))
    case False{}:
      %same_count(now, was, h) : F.True_(Nat.is_le(_, count(now)))
      F.le_refl(count(now))

def is_none(more: Bool, +now: List<&2, M.Number>, +was: List<&2, M.Number>, +h: F.True_(grew(more, now, was))) -> {M.same_numbers(now, was) == Bool.not(more) : Bool}:
  match more:
    case True{}:
      F.isnt(M.same_numbers(now, was), F.deny(M.same_numbers(now, was),
        +e => F.clash(Nat.is_le(1n+count(was), count(was)), F.next_is_new(count(was)),
          {%same_count(now, was, e) : F.True_(Nat.is_le(1n+count(was), _)); h : F.True_(Nat.is_le(1n+count(was), count(was)))})))
    case False{}:
      h

def maybe_grew(map: Maybe<&2, M.Version>, more: Bool, was: List<&2, M.Number>) -> Bool:
  match map:
    case None{}:
      True{}
    case Some{M.Version{_, used}}:
      grew(more, used, was)

def gives_out(edits: List<&2, M.Edit>, more: Bool) -> Bool:
  match edits:
    case Nil{}:
      more
    case Con{M.Add{_, _, _, _}, rest}:
      gives_out(rest, True{})
    case Con{_, rest}:
      gives_out(rest, more)

def one_grew(ok: Bool, +things: List<&2, M.Thing>, +used: List<&2, M.Number>, +more: Bool, +was: List<&2, M.Number>, h: F.True_(grew(more, used, was))) ->
    F.True_(maybe_grew(M.only_if(ok, M.Version{things, used}), more, was)):
  match ok:
    case True{}:
      h
    case False{}:
      {==}

def all_grew(edits: List<&2, M.Edit>, map: Maybe<&2, M.Version>, +claims: List<&2, M.Number>, +before: List<&2, M.Number>, +more: Bool, +was: List<&2, M.Number>,
    +h: F.True_(maybe_grew(map, more, was))) -> F.True_(maybe_grew(M.all_of(edits, map, claims, before), gives_out(edits, more), was)):
  match edits map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{M.Version{_, _}}:
      h
    case Con{M.Add{+k, +n, +w, +s}, +rest} Some{M.Version{+things, +used}}:
      all_grew(rest, M.one(M.Add{k, n, w, s}, M.Version{things, used}, claims, before), M.Number{k, n} <> claims, before, True{}, was,
        one_grew(Bool.and(Bool.not(M.has(things, k, n)), Bool.and(Bool.not(M.reached(before, k, n)), Bool.not(M.claimed(claims, k, n)))),
          T.with(things, M.Thing{k, n, w, s}), M.Number{k, n} <> used, True{}, was, grew_one(more, k, n, used, was, h)))
    case Con{M.Set{+k, +n, +s}, +rest} Some{M.Version{+things, +used}}:
      all_grew(rest, M.one(M.Set{k, n, s}, M.Version{things, used}, claims, before), claims, before, more, was,
        one_grew(M.has(things, k, n), M.set(things, k, n, s), used, more, was, h))
    case Con{M.Remove{+k, +n}, +rest} Some{M.Version{+things, +used}}:
      all_grew(rest, M.one(M.Remove{k, n}, M.Version{things, used}, claims, before), claims, before, more, was,
        one_grew(M.has(things, k, n), M.without(things, k, n), used, more, was, h))

def same_as_itself(numbers: List<&2, M.Number>) -> F.True_(M.same_numbers(numbers, numbers)):
  match numbers:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      F.both(M.is_it(k, n, k, n), M.same_numbers(rest, rest), W.is_itself(k, n), same_as_itself(rest))

# THROUGH A STEP

def taken_alike(a: List<&2, M.Version>, b: List<&2, M.Version>, n: Nat, +h: F.True_(all_alike(a, b))) ->
    F.True_(all_alike(List.take(&2, M.Version, a, n), List.take(&2, M.Version, b, n))):
  match a b n:
    case Nil{} Nil{} 0n:
      {==}
    case Nil{} Nil{} 1n+_:
      {==}
    case Nil{} Con{+y, +ys} +n:
      Empty.absurd(F.True_(all_alike(List.take(&2, M.Version, Nil{}, n), List.take(&2, M.Version, y <> ys, n))), F.never(h))
    case Con{+x, +xs} Nil{} +n:
      Empty.absurd(F.True_(all_alike(List.take(&2, M.Version, x <> xs, n), List.take(&2, M.Version, Nil{}, n))), F.never(h))
    case Con{_, _} Con{_, _} 0n:
      {==}
    case Con{+x, +xs} Con{+y, +ys} 1n+n:
      F.both(alike(x, y), all_alike(List.take(&2, M.Version, xs, n), List.take(&2, M.Version, ys, n)), F.first(alike(x, y), all_alike(xs, ys), h),
        taken_alike(xs, ys, n, F.second(alike(x, y), all_alike(xs, ys), h)))

def commit_like.if(nothing: Bool, +new: M.Version, +other: M.Version, +now: M.Version, +then: M.Version, +past: List<&2, M.Version>, +before: List<&2, M.Version>,
    +future: List<&2, M.Version>, +after: List<&2, M.Version>, n: F.True_(alike(new, other)), +h: F.True_(like(M.Sheet{now, past, future}, M.Sheet{then, before, after}))) ->
    F.True_(like(M.commit.if(nothing, new, now, past, future), M.commit.if(nothing, other, then, before, after))):
  match nothing:
    case True{}:
      h
    case False{}:
      +a = alike(now, then)
      +b = all_alike(past, before)
      +c = all_alike(future, after)
      F.three(alike(new, other), all_alike(List.take(&2, M.Version, now <> past, M.limit()), List.take(&2, M.Version, then <> before, M.limit())), True{}, n,
        taken_alike(now <> past, then <> before, M.limit(), F.both(a, b, F.first(a, Bool.and(b, c), h), F.first(b, c, F.second(a, Bool.and(b, c), h)))), {==})

def commit_like(new: Maybe<&2, M.Version>, other: Maybe<&2, M.Version>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>, +numbers: List<&2, M.Number>,
    +past: List<&2, M.Version>, +before: List<&2, M.Version>, +future: List<&2, M.Version>, +after: List<&2, M.Version>, +more: Bool,
    +n: F.True_(maybe_alike(new, other)), +x: F.True_(maybe_grew(new, more, used)), +y: F.True_(maybe_grew(other, more, numbers)),
    +h: F.True_(like(M.Sheet{M.Version{things, used}, past, future}, M.Sheet{M.Version{things, numbers}, before, after}))) ->
    F.True_(like(M.commit(new, M.Version{things, used}, past, future), M.commit(other, M.Version{things, numbers}, before, after))):
  match new other:
    case None{} None{}:
      h
    case None{} Some{+v}:
      Empty.absurd(F.True_(like(M.Sheet{M.Version{things, used}, past, future}, M.commit(Some{v}, M.Version{things, numbers}, before, after))), F.never(n))
    case Some{+v} None{}:
      Empty.absurd(F.True_(like(M.commit(Some{v}, M.Version{things, used}, past, future), M.Sheet{M.Version{things, numbers}, before, after})), F.never(n))
    case Some{M.Version{+t, +u}} Some{M.Version{+s, +v}}:
      +a = {M.Version{t, u} : M.Version}
      +b = {M.Version{t, v} : M.Version}
      +p = {M.Version{things, used} : M.Version}
      +q = {M.Version{things, numbers} : M.Version}
      +st = M.same_things(t, things)
      +parts = Bool.and(within(u, v), within(v, u))
      %T.same_true(t, s, F.first(M.same_things(t, s), parts, n)) :
        F.True_(like(M.commit.if(Bool.and(st, M.same_numbers(u, used)), a, p, past, future), M.commit(Some{M.Version{_, v}}, q, before, after)))
      %Equal.sym(Bool, M.same_numbers(u, used), Bool.not(more), is_none(more, u, used, x)) :
        F.True_(like(M.commit.if(Bool.and(st, _), a, p, past, future), M.commit.if(Bool.and(st, M.same_numbers(v, numbers)), b, q, before, after)))
      %Equal.sym(Bool, M.same_numbers(v, numbers), Bool.not(more), is_none(more, v, numbers, y)) :
        F.True_(like(M.commit.if(Bool.and(st, Bool.not(more)), a, p, past, future), M.commit.if(Bool.and(st, _), b, q, before, after)))
      commit_like.if(Bool.and(st, Bool.not(more)), a, b, p, q, past, before, future, after,
        F.both(M.same_things(t, t), parts, same_itself(t), F.second(M.same_things(t, s), parts, n)), h)

# An older state with the numbers given out since then.
def back_alike(+things: List<&2, M.Thing>, +used: List<&2, M.Number>, +others: List<&2, M.Thing>, +numbers: List<&2, M.Number>, +a: F.True_(alike(M.Version{things, used}, M.Version{others, numbers})),
    +since: List<&2, M.Number>, +then: List<&2, M.Number>, +x: F.True_(within(since, then)), +y: F.True_(within(then, since))) ->
    F.True_(alike(M.Version{things, List.append(&2, M.Number, since, used)}, M.Version{others, List.append(&2, M.Number, then, numbers)})):
  +t = M.same_things(things, others)
  +p = within(used, numbers)
  +q = within(numbers, used)
  F.three(t, within(List.append(&2, M.Number, since, used), List.append(&2, M.Number, then, numbers)), within(List.append(&2, M.Number, then, numbers), List.append(&2, M.Number, since, used)),
    F.first(t, Bool.and(p, q), a), within_parts(since, used, then, numbers, x, F.first(p, q, F.second(t, Bool.and(p, q), a))),
    within_parts(then, numbers, since, used, y, F.second(p, q, F.second(t, Bool.and(p, q), a))))

def step_like(a: M.Sheet, b: M.Sheet, step: M.Step, +h: F.True_(like(a, b))) -> F.True_(like(M.step(a, step), M.step(b, step))):
  match a b step:
    case M.Sheet{M.Version{+things, +used}, +past, +future} M.Sheet{M.Version{+others, +numbers}, +before, +after} M.Change{+edits}:
      +t = M.same_things(things, others)
      +x = within(used, numbers)
      +y = within(numbers, used)
      +rest = Bool.and(all_alike(past, before), all_alike(future, after))
      +now = {F.first(Bool.and(t, Bool.and(x, y)), rest, h) : F.True_(Bool.and(t, Bool.and(x, y)))}
      +xs = {F.first(x, y, F.second(t, Bool.and(x, y), now)) : F.True_(x)}
      +ys = {F.second(x, y, F.second(t, Bool.and(x, y), now)) : F.True_(y)}
      +both_ = {F.three(M.same_things(things, things), x, y, same_itself(things), xs, ys) : F.True_(alike(M.Version{things, used}, M.Version{things, numbers}))}
      %T.same_true(things, others, F.first(t, Bool.and(x, y), now)) :
        F.True_(like(M.commit(M.change(edits, M.Version{things, used}), M.Version{things, used}, past, future),
          M.commit(M.change(edits, M.Version{_, numbers}), M.Version{_, numbers}, before, after)))
      commit_like(M.change(edits, M.Version{things, used}), M.change(edits, M.Version{things, numbers}), things, used, numbers, past, before, future, after, gives_out(edits, False{}),
        all_of_alike(edits, Some{M.Version{things, used}}, Some{M.Version{things, numbers}}, Nil{}, used, numbers, xs, ys, both_),
        all_grew(edits, Some{M.Version{things, used}}, Nil{}, used, False{}, used, same_as_itself(used)),
        all_grew(edits, Some{M.Version{things, numbers}}, Nil{}, numbers, False{}, numbers, same_as_itself(numbers)),
        F.both(alike(M.Version{things, used}, M.Version{things, numbers}), rest, both_, F.second(Bool.and(t, Bool.and(x, y)), rest, h)))
    case M.Sheet{M.Version{+things, +used}, Nil{}, _} M.Sheet{M.Version{+others, +numbers}, Nil{}, _} M.Undo{}:
      h
    case M.Sheet{M.Version{+things, +used}, Nil{}, +future} M.Sheet{M.Version{+others, +numbers}, Con{+w, +before}, +after} M.Undo{}:
      Empty.absurd(F.True_(like(M.step(M.Sheet{M.Version{things, used}, Nil{}, future}, M.Undo{}), M.step(M.Sheet{M.Version{others, numbers}, w <> before, after}, M.Undo{}))), F.never(F.first(all_alike(Nil{}, w <> before), all_alike(future, after), F.second(alike(M.Version{things, used}, M.Version{others, numbers}), Bool.and(all_alike(Nil{}, w <> before), all_alike(future, after)), h))))
    case M.Sheet{M.Version{+things, +used}, Con{+v, +past}, +future} M.Sheet{M.Version{+others, +numbers}, Nil{}, +after} M.Undo{}:
      Empty.absurd(F.True_(like(M.step(M.Sheet{M.Version{things, used}, v <> past, future}, M.Undo{}), M.step(M.Sheet{M.Version{others, numbers}, Nil{}, after}, M.Undo{}))), F.never(F.first(all_alike(v <> past, Nil{}), all_alike(future, after), F.second(alike(M.Version{things, used}, M.Version{others, numbers}), Bool.and(all_alike(v <> past, Nil{}), all_alike(future, after)), h))))
    case M.Sheet{M.Version{+things, +used}, Con{M.Version{+old, +u}, +past}, +future} M.Sheet{M.Version{+others, +numbers}, Con{M.Version{+older, +v}, +before}, +after} M.Undo{}:
      +now = alike(M.Version{things, used}, M.Version{others, numbers})
      +one = alike(M.Version{old, u}, M.Version{older, v})
      +pasts = all_alike(past, before)
      +futures = all_alike(future, after)
      +rest = F.second(now, Bool.and(Bool.and(one, pasts), futures), h)
      +here = {F.first(now, Bool.and(Bool.and(one, pasts), futures), h) : F.True_(now)}
      +t = M.same_things(things, others)
      +x = within(used, numbers)
      +y = within(numbers, used)
      F.three(alike(M.Version{old, List.append(&2, M.Number, used, u)}, M.Version{older, List.append(&2, M.Number, numbers, v)}), pasts, Bool.and(now, futures),
        back_alike(old, u, older, v, F.first(one, pasts, F.first(Bool.and(one, pasts), futures, rest)), used, numbers,
          F.first(x, y, F.second(t, Bool.and(x, y), here)), F.second(x, y, F.second(t, Bool.and(x, y), here))),
        F.second(one, pasts, F.first(Bool.and(one, pasts), futures, rest)), F.both(now, futures, here, F.second(Bool.and(one, pasts), futures, rest)))
    case M.Sheet{M.Version{+things, +used}, _, Nil{}} M.Sheet{M.Version{+others, +numbers}, _, Nil{}} M.Redo{}:
      h
    case M.Sheet{M.Version{+things, +used}, +past, Nil{}} M.Sheet{M.Version{+others, +numbers}, +before, Con{+w, +after}} M.Redo{}:
      Empty.absurd(F.True_(like(M.step(M.Sheet{M.Version{things, used}, past, Nil{}}, M.Redo{}), M.step(M.Sheet{M.Version{others, numbers}, before, w <> after}, M.Redo{}))), F.never(F.second(all_alike(past, before), all_alike(Nil{}, w <> after), F.second(alike(M.Version{things, used}, M.Version{others, numbers}), Bool.and(all_alike(past, before), all_alike(Nil{}, w <> after)), h))))
    case M.Sheet{M.Version{+things, +used}, +past, Con{+v, +future}} M.Sheet{M.Version{+others, +numbers}, +before, Nil{}} M.Redo{}:
      Empty.absurd(F.True_(like(M.step(M.Sheet{M.Version{things, used}, past, v <> future}, M.Redo{}), M.step(M.Sheet{M.Version{others, numbers}, before, Nil{}}, M.Redo{}))), F.never(F.second(all_alike(past, before), all_alike(v <> future, Nil{}), F.second(alike(M.Version{things, used}, M.Version{others, numbers}), Bool.and(all_alike(past, before), all_alike(v <> future, Nil{})), h))))
    case M.Sheet{M.Version{+things, +used}, +past, Con{M.Version{+new, +u}, +future}} M.Sheet{M.Version{+others, +numbers}, +before, Con{M.Version{+newer, +v}, +after}} M.Redo{}:
      +now = alike(M.Version{things, used}, M.Version{others, numbers})
      +one = alike(M.Version{new, u}, M.Version{newer, v})
      +pasts = all_alike(past, before)
      +futures = all_alike(future, after)
      +rest = F.second(now, Bool.and(pasts, Bool.and(one, futures)), h)
      +here = {F.first(now, Bool.and(pasts, Bool.and(one, futures)), h) : F.True_(now)}
      +t = M.same_things(things, others)
      +x = within(used, numbers)
      +y = within(numbers, used)
      F.three(alike(M.Version{new, List.append(&2, M.Number, used, u)}, M.Version{newer, List.append(&2, M.Number, numbers, v)}), Bool.and(now, pasts), futures,
        back_alike(new, u, newer, v, F.first(one, futures, F.second(pasts, Bool.and(one, futures), rest)), used, numbers,
          F.first(x, y, F.second(t, Bool.and(x, y), here)), F.second(x, y, F.second(t, Bool.and(x, y), here))),
        F.both(now, pasts, here, F.first(pasts, Bool.and(one, futures), rest)), F.second(one, futures, F.second(pasts, Bool.and(one, futures), rest)))
    case M.Sheet{+now, +past, +future} M.Sheet{+other, +before, +after} M.Reopen{}:
      F.three(alike(now, other), True{}, True{}, F.first(alike(now, other), Bool.and(all_alike(past, before), all_alike(future, after)), h), {==}, {==})

# THE SAME ANSWERS

def always_like(history: List<&2, M.Step>) -> F.True_(like(run(history), M.run(history))):
  match history:
    case Nil{}:
      {==}
    case Con{+latest, +before}:
      tidied_like(M.step(run(before), latest), M.run(latest <> before), step_like(run(before), M.run(before), latest, always_like(before)))

def low(numbers: List<&2, M.Number>, +used: List<&2, M.Number>, +kind: Nat, +h: F.True_(within(numbers, used))) -> F.True_(N.up_to(numbers, kind, M.highest(used, kind))):
  match numbers:
    case Nil{}:
      {==}
    case Con{M.Number{+k, +n}, +rest}:
      F.both(Bool.or(Bool.not(Nat.is_eq(k, kind)), Nat.is_le(n, M.highest(used, kind))), N.up_to(rest, kind, M.highest(used, kind)),
        F.suppose(Nat.is_eq(k, kind), Nat.is_le(n, M.highest(used, kind)), e => N.reached_low(used, kind, n, M.highest(used, kind), N.highest_is(used, kind),
          {%F.eq_true(k, kind, e) : F.True_(M.reached(used, _, n)); F.first(M.reached(used, k, n), within(rest, used), h) : F.True_(M.reached(used, kind, n))})),
        low(rest, used, kind, F.second(M.reached(used, k, n), within(rest, used), h)))

def like_answers(a: M.Sheet, b: M.Sheet, +kind: Nat, +h: F.True_(like(a, b))) -> {M.on(a) == M.on(b) : List<&2, M.Thing>} & {M.next(a, kind) == M.next(b, kind) : Nat}:
  match a b:
    case M.Sheet{M.Version{+things, +used}, +past, +future} M.Sheet{M.Version{+others, +numbers}, +before, +after}:
      +t = M.same_things(things, others)
      +x = within(used, numbers)
      +y = within(numbers, used)
      +here = {F.first(Bool.and(t, Bool.and(x, y)), Bool.and(all_alike(past, before), all_alike(future, after)), h) : F.True_(Bool.and(t, Bool.and(x, y)))}
      (T.same_true(things, others, F.first(t, Bool.and(x, y), here)),
        Equal.cong(Nat, Nat, n => 1n+n, M.highest(used, kind), M.highest(numbers, kind), F.le_both(M.highest(used, kind), M.highest(numbers, kind),
          W.highest_low(used, kind, M.highest(numbers, kind), low(used, numbers, kind, F.first(x, y, F.second(t, Bool.and(x, y), here)))),
          W.highest_low(numbers, kind, M.highest(used, kind), low(numbers, used, kind, F.second(x, y, F.second(t, Bool.and(x, y), here)))))))

# After every history, the quicker run has the same things on the map, and the same next free number
# of each kind.
def same_answers(+history: List<&2, M.Step>, +kind: Nat) ->
    {M.on(run(history)) == M.on(M.run(history)) : List<&2, M.Thing>} & {M.next(run(history), kind) == M.next(M.run(history), kind) : Nat}:
  like_answers(run(history), M.run(history), kind, always_like(history))
