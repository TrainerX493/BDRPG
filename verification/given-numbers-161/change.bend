import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./things.bend as T

# LAW 1, ONE CHANGE

# What is true all the way through a change, for each thing and number:
def came(things: List<&2, M.Thing>, old: List<&2, M.Thing>, before: List<&2, M.Number>, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  Bool.or(Bool.not(L.there(things, kind, number, which)), Bool.or(L.there(old, kind, number, which), Bool.not(M.reached(before, kind, number))))

def stays(before: List<&2, M.Number>, used: List<&2, M.Number>, +kind: Nat, +number: Nat) -> Bool:
  Bool.or(Bool.not(M.reached(before, kind, number)), M.reached(used, kind, number))

# every number on the map was given out, at most one thing has it, a thing that wasn't there before
# has a number that wasn't given out before, and no number that was given out is forgotten.
def holds(map: Maybe<&2, M.Version>, old: List<&2, M.Thing>, +before: List<&2, M.Number>, +kind: Nat, +number: Nat, +which: Nat) -> Bool:
  match map:
    case None{}:
      True{}
    case Some{M.Version{+things, +used}}:
      Bool.and(T.covered(things, used), Bool.and(T.once(things, kind, number), Bool.and(came(things, old, before, kind, number, which), stays(before, used, kind, number))))

def only_if_holds(ok: Bool, map: M.Version, -old: List<&2, M.Thing>, -before: List<&2, M.Number>, -kind: Nat, -number: Nat, -which: Nat,
    then: F.True_(ok) -> F.True_(holds(Some{map}, old, before, kind, number, which))) -> F.True_(holds(M.only_if(ok, map), old, before, kind, number, which)):
  match ok:
    case True{}:
      then({==})
    case False{}:
      {==}

def came_fewer(+more: List<&2, M.Thing>, +fewer: List<&2, M.Thing>, +kind: Nat, +number: Nat, +which: Nat, +rest: Bool,
    then: F.True_(L.there(fewer, kind, number, which)) -> F.True_(L.there(more, kind, number, which)), +h: F.If(L.there(more, kind, number, which), rest)) ->
    F.If(L.there(fewer, kind, number, which), rest):
  F.suppose(L.there(fewer, kind, number, which), rest, e => F.use(L.there(more, kind, number, which), rest, h, then(e)))

def not_given(+before: List<&2, M.Number>, +k: Nat, +n: Nat, +kind: Nat, +number: Nat, +it: F.True_(M.is_it(k, n, kind, number)),
    h: F.True_(Bool.not(M.reached(before, k, n)))) -> F.True_(Bool.not(M.reached(before, kind, number))):
  F.fewer_not(M.reached(before, kind, number), M.reached(before, k, n), h, e => T.carry_back(k, n, kind, number, it, before, e))

def not_there(+things: List<&2, M.Thing>, +k: Nat, +n: Nat, +kind: Nat, +number: Nat, +it: F.True_(M.is_it(k, n, kind, number)),
    h: F.True_(Bool.not(M.has(things, k, n)))) -> F.True_(Bool.not(M.has(things, kind, number))):
  F.fewer_not(M.has(things, kind, number), M.has(things, k, n), h, e => T.carry_has(k, n, kind, number, it, things, e))

def one_holds(edit: M.Edit, map: M.Version, +claims: List<&2, M.Number>, +old: List<&2, M.Thing>, +before: List<&2, M.Number>, +kind: Nat, +number: Nat, +which: Nat,
    +h: F.True_(holds(Some{map}, old, before, kind, number, which))) -> F.True_(holds(M.one(edit, map, claims, before), old, before, kind, number, which)):
  match edit map:
    case M.Add{+k, +n, +w, +s} M.Version{+things, +used}:
      +a = T.covered(things, used)
      +b = T.once(things, kind, number)
      +c = came(things, old, before, kind, number, which)
      +d = stays(before, used, kind, number)
      +more = {M.Number{k, n} <> used : List<&2, M.Number>}
      +free = Bool.not(M.has(things, k, n))
      +high = Bool.not(M.reached(before, k, n))
      +alone = Bool.not(M.claimed(claims, k, n))
      +goal = Bool.or(L.there(old, kind, number, which), Bool.not(M.reached(before, kind, number)))
      only_if_holds(Bool.and(free, Bool.and(high, alone)), M.Version{T.with(things, M.Thing{k, n, w, s}), more}, old, before, kind, number, which,
        +ok => F.four(T.covered(T.with(things, M.Thing{k, n, w, s}), more), T.once(T.with(things, M.Thing{k, n, w, s}), kind, number),
          came(T.with(things, M.Thing{k, n, w, s}), old, before, kind, number, which), stays(before, more, kind, number),
          T.new_covered(things, k, n, w, s, more, T.covered_more(things, [M.Number{k, n}], used, F.first(a, Bool.and(b, Bool.and(c, d)), h)), T.reached_itself(used, k, n)),
          T.new_once(things, k, n, w, s, kind, number, F.first(b, Bool.and(c, d), F.second(a, Bool.and(b, Bool.and(c, d)), h)),
            F.suppose(M.is_it(k, n, kind, number), Bool.not(M.has(things, kind, number)),
              it => not_there(things, k, n, kind, number, it, F.first(free, Bool.and(high, alone), ok)))),
          F.suppose(L.there(T.with(things, M.Thing{k, n, w, s}), kind, number, which), goal,
            e => T.new_there(things, k, n, w, s, kind, number, which, goal, e,
              x => F.use(L.there(things, kind, number, which), goal, F.first(c, d, F.second(b, Bool.and(c, d), F.second(a, Bool.and(b, Bool.and(c, d)), h))), x),
              it => F.right(L.there(old, kind, number, which), Bool.not(M.reached(before, kind, number)),
                not_given(before, k, n, kind, number, it, F.first(high, alone, F.second(free, Bool.and(high, alone), ok)))))),
          F.suppose(M.reached(before, kind, number), M.reached(more, kind, number),
            e => T.reached_more([M.Number{k, n}], used, kind, number,
              F.use(M.reached(before, kind, number), M.reached(used, kind, number), F.second(c, d, F.second(b, Bool.and(c, d), F.second(a, Bool.and(b, Bool.and(c, d)), h))), e)))))
    case M.Set{+k, +n, +s} M.Version{+things, +used}:
      only_if_holds(M.has(things, k, n), M.Version{M.set(things, k, n, s), used}, old, before, kind, number, which,
        _ =>
          %T.set_covered(things, k, n, s, used) : F.True_(Bool.and(_, Bool.and(T.once(M.set(things, k, n, s), kind, number),
            Bool.and(came(M.set(things, k, n, s), old, before, kind, number, which), stays(before, used, kind, number)))))
          %T.set_once(things, k, n, s, kind, number) : F.True_(Bool.and(T.covered(things, used), Bool.and(_,
            Bool.and(came(M.set(things, k, n, s), old, before, kind, number, which), stays(before, used, kind, number)))))
          %T.set_there(things, k, n, s, kind, number, which) : F.True_(Bool.and(T.covered(things, used), Bool.and(T.once(things, kind, number),
            Bool.and(Bool.or(Bool.not(_), Bool.or(L.there(old, kind, number, which), Bool.not(M.reached(before, kind, number)))), stays(before, used, kind, number)))))
          h)
    case M.Remove{+k, +n} M.Version{+things, +used}:
      +a = T.covered(things, used)
      +b = T.once(things, kind, number)
      +c = came(things, old, before, kind, number, which)
      +d = stays(before, used, kind, number)
      only_if_holds(M.has(things, k, n), M.Version{M.without(things, k, n), used}, old, before, kind, number, which,
        _ => F.four(T.covered(M.without(things, k, n), used), T.once(M.without(things, k, n), kind, number),
          came(M.without(things, k, n), old, before, kind, number, which), d,
          T.left_covered(things, k, n, used, F.first(a, Bool.and(b, Bool.and(c, d)), h)),
          T.left_once(things, k, n, kind, number, F.first(b, Bool.and(c, d), F.second(a, Bool.and(b, Bool.and(c, d)), h))),
          came_fewer(things, M.without(things, k, n), kind, number, which, Bool.or(L.there(old, kind, number, which), Bool.not(M.reached(before, kind, number))),
            e => T.left_there(things, k, n, kind, number, which, e), F.first(c, d, F.second(b, Bool.and(c, d), F.second(a, Bool.and(b, Bool.and(c, d)), h)))),
          F.second(c, d, F.second(b, Bool.and(c, d), F.second(a, Bool.and(b, Bool.and(c, d)), h)))))

def all_hold(edits: List<&2, M.Edit>, map: Maybe<&2, M.Version>, +claims: List<&2, M.Number>, +old: List<&2, M.Thing>, +before: List<&2, M.Number>,
    +kind: Nat, +number: Nat, +which: Nat, h: F.True_(holds(map, old, before, kind, number, which))) ->
    F.True_(holds(M.all_of(edits, map, claims, before), old, before, kind, number, which)):
  match edits map:
    case Nil{} None{}:
      {==}
    case Con{_, _} None{}:
      {==}
    case Nil{} Some{_}:
      h
    case Con{+edit, rest} Some{+map}:
      all_hold(rest, M.one(edit, map, claims, before), M.claim(edit, claims), old, before, kind, number, which,
        one_holds(edit, map, claims, old, before, kind, number, which, h))

# If every number on the map was given out and no two things share one, so it is
# after any change. Then a thing that wasn't there before has a number that wasn't given out before.
def change_holds(edits: List<&2, M.Edit>, +things: List<&2, M.Thing>, +used: List<&2, M.Number>, +kind: Nat, +number: Nat, +which: Nat,
    all: F.True_(T.covered(things, used)), single: F.True_(T.once(things, kind, number))) ->
    F.True_(holds(M.change(edits, M.Version{things, used}), things, used, kind, number, which)):
  all_hold(edits, Some{M.Version{things, used}}, Nil{}, things, used, kind, number, which,
    F.four(T.covered(things, used), T.once(things, kind, number), came(things, things, used, kind, number, which), stays(used, used, kind, number), all, single,
      F.suppose(L.there(things, kind, number, which), Bool.or(L.there(things, kind, number, which), Bool.not(M.reached(used, kind, number))),
        e => F.left(L.there(things, kind, number, which), Bool.not(M.reached(used, kind, number)), e)),
      F.itself(M.reached(used, kind, number))))
