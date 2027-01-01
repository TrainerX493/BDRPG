import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./maps.bend as P

# Once a map was added or deleted, the project isn't as it was saved, whatever happens after it: a
# map of the copy is gone, or there are more places than in the copy. Only a save ends that. So the
# second law needs no exception for a map that was added or deleted.

def is_there(map: M.Sheet) -> Bool:
  match map:
    case M.Sheet{_, _, _}:
      True{}
    case M.Gone{}:
      False{}

def lost(map: M.Sheet, was: M.Sheet) -> Bool:
  match map:
    case M.Sheet{_, _, _}:
      False{}
    case M.Gone{}:
      is_there(was)

def gone_or_new(maps: List<&2, M.Sheet>, copy: List<&2, M.Sheet>) -> Bool:
  match maps copy:
    case Nil{} _:
      False{}
    case Con{_, _} Nil{}:
      True{}
    case Con{map, maps} Con{was, copy}:
      Bool.or(lost(map, was), gone_or_new(maps, copy))

def lost_refl(map: M.Sheet) -> {lost(map, map) == False{} : Bool}:
  match map:
    case M.Sheet{_, _, _}:
      {==}
    case M.Gone{}:
      {==}

# It isn't so while the project is as it was saved.
def not_if_equal(maps: List<&2, M.Sheet>) -> {gone_or_new(maps, maps) == False{} : Bool}:
  match maps:
    case Nil{}:
      {==}
    case Con{+map, +rest}:
      F.neither(lost(map, map), gone_or_new(rest, rest), lost_refl(map), not_if_equal(rest))

# DELETING A MAP, AND ADDING ONE

def named_there(was: M.Sheet, -n: Nat, -c: Nat, -u: Nat, h: F.True_(P.named(M.Sheet{n, c, u}, was))) -> F.True_(is_there(was)):
  match was:
    case M.Sheet{_, _, _}:
      {==}
    case M.Gone{}:
      Empty.absurd(F.True_(is_there(M.Gone{})), F.never(h))

def after_delete(maps: List<&2, M.Sheet>, m: Nat, copy: List<&2, M.Sheet>, -n: Nat, -c: Nat, -u: Nat, there: P.Is(maps, m, M.Sheet{n, c, u}),
    +names: F.True_(P.same_names(maps, copy))) -> F.True_(gone_or_new(P.set(maps, m, M.Gone{}), copy)):
  match maps m copy:
    case Nil{} 0n copy:
      Empty.absurd(F.True_(gone_or_new(P.set(Nil{}, 0n, M.Gone{}), copy)), P.not_gone(n, c, u, there))
    case Nil{} 1n+m copy:
      Empty.absurd(F.True_(gone_or_new(P.set(Nil{}, 1n+m, M.Gone{}), copy)), P.not_gone(n, c, u, there))
    case Con{_, _} 0n Nil{}:
      {==}
    case Con{_, _} 1n+_ Nil{}:
      {==}
    case Con{+map, +rest} 0n Con{+was, +copy}:
      F.left(is_there(was), gone_or_new(rest, copy), named_there(was, n, c, u, (%there : F.True_(P.named(_, was))
        F.first(P.named(map, was), P.same_names(rest, copy), names))))
    case Con{+map, +rest} 1n+m Con{+was, +copy}:
      F.right(lost(map, was), gone_or_new(P.set(rest, m, M.Gone{}), copy),
        after_delete(rest, m, copy, n, c, u, there, F.second(P.named(map, was), P.same_names(rest, copy), names)))

def add(maps: List<&2, M.Sheet>, new: M.Sheet) -> List<&2, M.Sheet>:
  List.append(&2, M.Sheet, maps, [new])

def after_add(maps: List<&2, M.Sheet>, copy: List<&2, M.Sheet>, +new: M.Sheet, +names: F.True_(P.same_names(maps, copy))) ->
    F.True_(gone_or_new(add(maps, new), copy)):
  match maps copy:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{was, copy}:
      Empty.absurd(F.True_(gone_or_new(add(Nil{}, new), was <> copy)), F.never(names))
    case Con{_, _} Nil{}:
      {==}
    case Con{+map, +rest} Con{+was, +copy}:
      F.right(lost(map, was), gone_or_new(add(rest, new), copy), after_add(rest, copy, new, F.second(P.named(map, was), P.same_names(rest, copy), names)))

# IT STAYS SO

# After a change, a new name or Delete, on a map that is there.
def still_set(maps: List<&2, M.Sheet>, m: Nat, copy: List<&2, M.Sheet>, +new: M.Sheet, -n: Nat, -c: Nat, -u: Nat, there: P.Is(maps, m, M.Sheet{n, c, u}),
    h: F.True_(gone_or_new(maps, copy))) -> F.True_(gone_or_new(P.set(maps, m, new), copy)):
  match maps m copy:
    case Nil{} m copy:
      Empty.absurd(F.True_(gone_or_new(P.set(Nil{}, m, new), copy)), F.never(h))
    case Con{_, _} 0n Nil{}:
      {==}
    case Con{_, _} 1n+_ Nil{}:
      {==}
    case Con{+map, +rest} 0n Con{+was, +copy}:
      F.right(lost(new, was), gone_or_new(rest, copy), (%there : F.True_(Bool.or(lost(_, was), gone_or_new(rest, copy)))
        h))
    case Con{+map, +rest} 1n+m Con{+was, +copy}:
      F.in_right(lost(map, was), gone_or_new(rest, copy), gone_or_new(P.set(rest, m, new), copy), h, x => still_set(rest, m, copy, new, n, c, u, there, x))

def still_add(maps: List<&2, M.Sheet>, copy: List<&2, M.Sheet>, +new: M.Sheet, h: F.True_(gone_or_new(maps, copy))) -> F.True_(gone_or_new(add(maps, new), copy)):
  match maps copy:
    case Nil{} copy:
      Empty.absurd(F.True_(gone_or_new(add(Nil{}, new), copy)), F.never(h))
    case Con{_, _} Nil{}:
      {==}
    case Con{+map, +rest} Con{+was, +copy}:
      F.in_right(lost(map, was), gone_or_new(rest, copy), gone_or_new(add(rest, new), copy), h, x => still_add(rest, copy, new, x))
