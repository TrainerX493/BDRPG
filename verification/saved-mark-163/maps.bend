import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F

# Two lists of maps, side by side: the project, and the copy of it from the last save. A map is
# M.Sheet{n, c, u}: its name, its content and its used numbers.

# WHAT DIFFERS

# Whether this is a map that the copy doesn't have like this. Its name doesn't count.
def differs(map: M.Sheet, was: M.Sheet) -> Bool:
  match map:
    case M.Gone{}:
      False{}
    case M.Sheet{n, c, u}:
      Bool.not(M.same(M.Sheet{n, c, u}, was))

def differs.at(maps: List<&2, M.Sheet>, copy: List<&2, M.Sheet>, +i: Nat) -> Bool:
  differs(M.sheet(maps, i), M.sheet(copy, i))

def differs_refl(map: M.Sheet) -> {differs(map, map) == False{} : Bool}:
  match map:
    case M.Gone{}:
      {==}
    case M.Sheet{n, +c, +u}:
      Equal.cong(Bool, Bool, x => Bool.not(x), M.same(M.Sheet{n, c, u}, M.Sheet{n, c, u}), True{},
        F.both(Nat.is_eq(c, c), Nat.is_eq(u, u), F.eq_refl(c), F.eq_refl(u)))

# Two maps with the same name, or two empty places.
def named(map: M.Sheet, was: M.Sheet) -> Bool:
  match map was:
    case M.Sheet{n, _, _} M.Sheet{m, _, _}:
      Nat.is_eq(n, m)
    case M.Gone{} M.Gone{}:
      True{}
    case _ _:
      False{}

# The same names in the same places.
def same_names(maps: List<&2, M.Sheet>, copy: List<&2, M.Sheet>) -> Bool:
  match maps copy:
    case Nil{} Nil{}:
      True{}
    case Con{map, maps} Con{was, copy}:
      Bool.and(named(map, was), same_names(maps, copy))
    case _ _:
      False{}

def named_refl(map: M.Sheet) -> F.True_(named(map, map)):
  match map:
    case M.Sheet{+n, _, _}:
      F.eq_refl(n)
    case M.Gone{}:
      {==}

def same_names_refl(maps: List<&2, M.Sheet>) -> F.True_(same_names(maps, maps)):
  match maps:
    case Nil{}:
      {==}
    case Con{+map, +rest}:
      F.both(named(map, map), same_names(rest, rest), named_refl(map), same_names_refl(rest))

# IF NOTHING DIFFERS, THEY ARE EQUAL

# The first place where they differ.
def place.if(here: Bool, rest: Nat) -> Nat:
  match here:
    case True{}:
      0n
    case False{}:
      1n+rest

def place(maps: List<&2, M.Sheet>, copy: List<&2, M.Sheet>) -> Nat:
  match maps copy:
    case Con{map, maps} Con{was, copy}:
      place.if(differs(map, was), place(maps, copy))
    case _ _:
      0n

def equal_sheets(n: Nat, c: Nat, u: Nat, -m: Nat, -d: Nat, -v: Nat, a: {n == m : Nat}, b: {c == d : Nat}, e: {u == v : Nat}) ->
    {M.Sheet{n, c, u} == M.Sheet{m, d, v} : M.Sheet}:
  %a : {M.Sheet{n, c, u} == M.Sheet{_, d, v} : M.Sheet}
  %b : {M.Sheet{n, c, u} == M.Sheet{n, _, v} : M.Sheet}
  %e : {M.Sheet{n, c, u} == M.Sheet{n, c, _} : M.Sheet}
  {==}

def equal_maps(map: M.Sheet, was: M.Sheet, names: F.True_(named(map, was)), no: {differs(map, was) == False{} : Bool}) -> {map == was : M.Sheet}:
  match map was:
    case M.Gone{} M.Gone{}:
      {==}
    case M.Sheet{+n, +c, +u} M.Sheet{+m, +d, +v}:
      +both = F.not_not(Bool.and(Nat.is_eq(c, d), Nat.is_eq(u, v)), no)
      equal_sheets(n, c, u, m, d, v, F.eq_true(n, m, names), F.eq_true(c, d, F.first(Nat.is_eq(c, d), Nat.is_eq(u, v), both)),
        F.eq_true(u, v, F.second(Nat.is_eq(c, d), Nat.is_eq(u, v), both)))
    case M.Gone{} M.Sheet{m, d, v}:
      Empty.absurd({M.Gone{} == M.Sheet{m, d, v} : M.Sheet}, F.never(names))
    case M.Sheet{n, c, u} M.Gone{}:
      Empty.absurd({M.Sheet{n, c, u} == M.Gone{} : M.Sheet}, F.never(names))

# Nothing differs at the first place where they would. So the first maps don't differ,
def first_same(b: Bool, +map: M.Sheet, +was: M.Sheet, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +q: {differs(map, was) == b : Bool},
    no: {differs.at(map <> maps, was <> copy, place.if(b, place(maps, copy))) == False{} : Bool}) -> {differs(map, was) == False{} : Bool}:
  match b:
    case True{}:
      no
    case False{}:
      q

# and nothing differs at the first place of the others.
def rest_same(b: Bool, +map: M.Sheet, +was: M.Sheet, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +q: {differs(map, was) == b : Bool},
    no: {differs.at(map <> maps, was <> copy, place.if(b, place(maps, copy))) == False{} : Bool}) ->
    {differs.at(maps, copy, place(maps, copy)) == False{} : Bool}:
  match b:
    case True{}:
      Empty.absurd({differs.at(maps, copy, place(maps, copy)) == False{} : Bool}, F.clash(differs(map, was), no, q))
    case False{}:
      no

def equal_lists(-map: M.Sheet, -was: M.Sheet, -maps: List<&2, M.Sheet>, -copy: List<&2, M.Sheet>, a: {map == was : M.Sheet}, b: {maps == copy : List<&2, M.Sheet>}) ->
    {map <> maps == was <> copy : List<&2, M.Sheet>}:
  %a : {map <> maps == _ <> copy : List<&2, M.Sheet>}
  %b : {map <> maps == map <> _ : List<&2, M.Sheet>}
  {==}

def all_equal(maps: List<&2, M.Sheet>, copy: List<&2, M.Sheet>, +names: F.True_(same_names(maps, copy)),
    +no: {differs.at(maps, copy, place(maps, copy)) == False{} : Bool}) -> {maps == copy : List<&2, M.Sheet>}:
  match maps copy:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{was, copy}:
      Empty.absurd({Nil{} == was <> copy : List<&2, M.Sheet>}, F.never(names))
    case Con{map, maps} Nil{}:
      Empty.absurd({map <> maps == Nil{} : List<&2, M.Sheet>}, F.never(names))
    case Con{+map, +maps} Con{+was, +copy}:
      +a = named(map, was)
      +b = same_names(maps, copy)
      equal_lists(map, was, maps, copy, equal_maps(map, was, F.first(a, b, names), first_same(differs(map, was), map, was, maps, copy, {==}, no)),
        all_equal(maps, copy, F.second(a, b, names), rest_same(differs(map, was), map, was, maps, copy, {==}, no)))

# CHANGING ONE MAP

# This map is there now.
def Is(-maps: List<&2, M.Sheet>, -m: Nat, -now: M.Sheet) -> Data:
  {M.sheet(maps, m) == now : M.Sheet}

def is_map(map: M.Sheet) -> Type:
  match map:
    case M.Sheet{_, _, _}:
      Unit
    case M.Gone{}:
      Empty

def not_gone(-n: Nat, -c: Nat, -u: Nat, e: {M.Gone{} == M.Sheet{n, c, u} : M.Sheet}) -> Empty:
  %Equal.sym(M.Sheet, M.Gone{}, M.Sheet{n, c, u}, e) : is_map(_)
  Unit{}

def set(maps: List<&2, M.Sheet>, m: Nat, new: M.Sheet) -> List<&2, M.Sheet>:
  List.set(&2, M.Sheet, maps, m, new)

# The new map is there, and every other one is as before.
def after_set(maps: List<&2, M.Sheet>, m: Nat, i: Nat, -new: M.Sheet, -n: Nat, -c: Nat, -u: Nat, there: Is(maps, m, M.Sheet{n, c, u})) ->
    {M.sheet(set(maps, m, new), i) == Bool.pick(M.Sheet, Nat.is_eq(m, i), new, M.sheet(maps, i)) : M.Sheet}:
  match maps m i:
    case Nil{} 0n i:
      Empty.absurd({M.sheet(set(Nil{}, 0n, new), i) == Bool.pick(M.Sheet, Nat.is_eq(0n, i), new, M.sheet(Nil{}, i)) : M.Sheet}, not_gone(n, c, u, there))
    case Nil{} 1n+m i:
      Empty.absurd({M.sheet(set(Nil{}, 1n+m, new), i) == Bool.pick(M.Sheet, Nat.is_eq(1n+m, i), new, M.sheet(Nil{}, i)) : M.Sheet}, not_gone(n, c, u, there))
    case Con{_, _} 0n 0n:
      {==}
    case Con{_, _} 0n 1n+_:
      {==}
    case Con{_, _} 1n+_ 0n:
      {==}
    case Con{_, rest} 1n+m 1n+i:
      after_set(rest, m, i, new, n, c, u, there)

def now_there(+maps: List<&2, M.Sheet>, +m: Nat, -new: M.Sheet, -n: Nat, -c: Nat, -u: Nat, there: Is(maps, m, M.Sheet{n, c, u})) -> Is(set(maps, m, new), m, new):
  Equal.trans(M.Sheet, M.sheet(set(maps, m, new), m), Bool.pick(M.Sheet, Nat.is_eq(m, m), new, M.sheet(maps, m)), new,
    after_set(maps, m, m, new, n, c, u, there),
    Equal.cong(Bool, M.Sheet, x => Bool.pick(M.Sheet, x, new, M.sheet(maps, m)), Nat.is_eq(m, m), True{}, F.eq_refl(m)))

def set_self(maps: List<&2, M.Sheet>, m: Nat) -> {set(maps, m, M.sheet(maps, m)) == maps : List<&2, M.Sheet>}:
  match maps m:
    case Nil{} _:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{+map, +rest} 1n+(+m):
      Equal.cong(List<&2, M.Sheet>, List<&2, M.Sheet>, x => map <> x, set(rest, m, M.sheet(rest, m)), rest, set_self(rest, m))

def same_to(+maps: List<&2, M.Sheet>, +m: Nat, -now: M.Sheet, there: Is(maps, m, now)) -> {maps == set(maps, m, now) : List<&2, M.Sheet>}:
  %there : {maps == set(maps, m, _) : List<&2, M.Sheet>}
  Equal.sym(List<&2, M.Sheet>, set(maps, m, M.sheet(maps, m)), maps, set_self(maps, m))

# The word `with` of the laws says the same as putting the map there.
def with_is_set(maps: List<&2, M.Sheet>, m: Nat, +what: M.Act) -> {set(maps, m, L.after(what, M.sheet(maps, m))) == L.with(maps, m, what) : List<&2, M.Sheet>}:
  match maps m:
    case Nil{} _:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{+map, +rest} 1n+(+m):
      Equal.cong(List<&2, M.Sheet>, List<&2, M.Sheet>, x => map <> x, set(rest, m, L.after(what, M.sheet(rest, m))), L.with(rest, m, what), with_is_set(rest, m, what))

# The same name with something else on the map.
def named_still(was: M.Sheet, -n: Nat, -c: Nat, -u: Nat, -d: Nat, -v: Nat) -> {named(M.Sheet{n, d, v}, was) == named(M.Sheet{n, c, u}, was) : Bool}:
  match was:
    case M.Sheet{_, _, _}:
      {==}
    case M.Gone{}:
      {==}

def names_still(maps: List<&2, M.Sheet>, copy: List<&2, M.Sheet>, m: Nat, -n: Nat, -c: Nat, -u: Nat, -d: Nat, -v: Nat, there: Is(maps, m, M.Sheet{n, c, u})) ->
    {same_names(set(maps, m, M.Sheet{n, d, v}), copy) == same_names(maps, copy) : Bool}:
  match maps copy m:
    case Nil{} _ _:
      {==}
    case Con{_, _} Nil{} 0n:
      {==}
    case Con{_, _} Nil{} 1n+_:
      {==}
    case Con{+map, +maps} Con{+was, +copy} 0n:
      %Equal.sym(M.Sheet, map, M.Sheet{n, c, u}, there) :
        {Bool.and(named(M.Sheet{n, d, v}, was), same_names(maps, copy)) == Bool.and(named(_, was), same_names(maps, copy)) : Bool}
      Equal.cong(Bool, Bool, x => Bool.and(x, same_names(maps, copy)), named(M.Sheet{n, d, v}, was), named(M.Sheet{n, c, u}, was), named_still(was, n, c, u, d, v))
    case Con{+map, +maps} Con{+was, +copy} 1n+m:
      Equal.cong(Bool, Bool, x => Bool.and(named(map, was), x), same_names(set(maps, m, M.Sheet{n, d, v}), copy), same_names(maps, copy),
        names_still(maps, copy, m, n, c, u, d, v, there))
